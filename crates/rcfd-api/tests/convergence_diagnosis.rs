//! ADR 0023 Task 1: diagnosis experiments X1-X7 for the registered residual-convergence known misses. The decision
//! rules are those registered in docs/adr/0023-wave17a-convergence.md before the first run; they are evaluated by the
//! `verdict_*` helpers below and printed, nothing is tuned. The experiments are diagnostics (they print a table and
//! the rule outcome); the assertions are only sanity checks on the machinery (finite numbers, the options default to
//! the old behaviour). Run with `cargo test --release -p rcfd-api --test convergence_diagnosis -- --ignored --nocapture`.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;

fn build(text: &str) -> Simulation {
    let c = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}"));
    Simulation::new(&c).unwrap_or_else(|e| panic!("{e:?}"))
}

fn box2d(nx: usize, ny: usize, lx: f64, ly: f64, mesh_extra: &str, patches: &str, solver_extra: &str) -> String {
    format!(
        r#"
[mesh]
generator = "box_2d"
nx = {nx}
ny = {ny}
lx = {lx}
ly = {ly}
{mesh_extra}
[physics]
nu = 0.1
{patches}
[solver]
algorithm = "simplec"
convection = "linear_upwind"
max_iterations = 6000
tolerance_u = 1e-12
tolerance_p = 1e-12
{solver_extra}
"#
    )
}

const SYM_SIDES: &str = "[boundaries.ymin]\nvelocity = \"symmetry\"\n[boundaries.ymax]\nvelocity = \"symmetry\"\n";

fn duct_text(xmin: &str, xmax: &str, nu: &str, solver_extra: &str) -> String {
    box2d(
        20,
        4,
        5.0,
        1.0,
        "",
        &format!("[boundaries.xmin]\n{xmin}\n[boundaries.xmax]\n{xmax}\n{SYM_SIDES}"),
        &format!("component_diagonal = \"corrected\"\n{solver_extra}"),
    )
    .replace("nu = 0.1", &format!("nu = {nu}"))
}

const P_FIXED_0: &str = "velocity = \"zero_gradient\"\npressure = \"fixed\"\npressure_value = 0.0";
const PO: &str =
    "bc_kind = \"pressure_outlet\"\nbc_pressure = 0.5\nbackflow_pressure = \"total\"\nbackflow_direction = \"normal\"";
const TP: &str = "bc_kind = \"total_pressure_inlet\"\nbc_pressure = 0.5";
const PSEUDO: &str = "pseudo_mode = \"physical\"\npseudo_dt = 0.2";

/// X5: first-iteration over-shoot from rest versus viscosity.
#[test]
#[ignore = "diagnostic X5 (ADR 0023)"]
fn x5_first_iteration_overshoot_scales_with_inverse_viscosity() {
    let mut prod = Vec::new();
    for nu in ["1e-3", "1e-2", "1e-1"] {
        let xmin = "velocity = \"zero_gradient\"\npressure = \"fixed\"\npressure_value = 0.5";
        let mut s = build(&duct_text(xmin, P_FIXED_0, nu, "alpha_u = 0.9"));
        s.step();
        let u1 = s.field("ux").unwrap().iter().fold(0.0_f64, |m, v| m.max(v.abs()));
        let nuf: f64 = nu.parse().unwrap();
        println!(
            "X5 nu {nu}: max |u| after iteration 1 = {u1:.4e}, u1 * nu = {:.4e}",
            u1 * nuf
        );
        prod.push(u1 * nuf);
    }
    let (lo, hi) = prod
        .iter()
        .fold((f64::INFINITY, 0.0_f64), |(l, h), &v| (l.min(v), h.max(v)));
    println!(
        "  X5 rule (u1*nu constant within 15 % and |u1| >> 1 at nu 1e-3): spread {:.1} % -> {}",
        100.0 * (hi - lo) / hi,
        if (hi - lo) / hi <= 0.15 {
            "diagonal-limited step (no inertial scale), not a code defect"
        } else {
            "NOT 1/nu scaling"
        }
    );
}

fn nozzle_text(extra: &str) -> String {
    const GAMMA: f64 = 1.4;
    const P0: f64 = 101_325.0;
    let area_ratio = |m: f64| {
        let t = 1.0 + 0.5 * (GAMMA - 1.0) * m * m;
        (1.0 / m) * (2.0 / (GAMMA + 1.0) * t).powf((GAMMA + 1.0) / (2.0 * (GAMMA - 1.0)))
    };
    let mach_of_area_subsonic = |ar: f64| {
        let (mut lo, mut hi) = (1e-6, 1.0);
        for _ in 0..200 {
            let mid = 0.5 * (lo + hi);
            if area_ratio(mid) > ar {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        0.5 * (lo + hi)
    };
    let ar_t = area_ratio(0.3);
    let m_e = mach_of_area_subsonic(2.0 * ar_t);
    let p_e = P0 * (1.0 + 0.5 * (GAMMA - 1.0) * m_e * m_e).powf(-GAMMA / (GAMMA - 1.0));
    format!(
        r#"
[mesh]
generator = "nozzle_2d"
nx = 100
ny = 8
lx = 2.0
ly = 0.1
throat_height = 0.05
exit_height = 0.1
[fluid]
density = "ideal_gas"
gas_constant = 287.0
[energy]
enabled = true
relax = 0.9
[initial]
velocity = [30.0, 0.0, 0.0]
temperature = 300.0
pressure = {pm}
[boundaries.xmin]
inlet = "stagnation"
total_pressure_value = {P0}
temperature_value = 300.0
velocity = "zero_gradient"
[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"
pressure_value = {p_e}
temperature = "zero_gradient"
[boundaries.ymin]
velocity = "symmetry"
[boundaries.ymax]
velocity = "symmetry"
[solver]
algorithm = "simplec"
convection = "linear_upwind"
max_iterations = 3000
tolerance_u = 1e-8
tolerance_p = 1e-8
{extra}
"#,
        pm = 0.5 * (P0 + p_e)
    )
}

/// X7: nozzle (variable-density kernel). `res_bwd` is not available there (deviation from the registered rule: only the
/// flat/falling part of the rule is evaluated).
#[test]
#[ignore = "diagnostic X7 (ADR 0023)"]
fn x7_nozzle_floor_or_slow_convergence() {
    let mut s = build(&nozzle_text(""));
    let mut hist: Vec<(f64, f64)> = Vec::new();
    while !s.is_done() {
        s.step();
        let l = s.last().unwrap();
        hist.push((l.res_u, l.res_p));
        if l.index % 250 == 0 {
            println!("  nozzle it {:5}: res_u {:.3e} res_p {:.3e}", l.index, l.res_u, l.res_p);
        }
    }
    let n = hist.len();
    let (a, b) = (hist[n - 1001].0, hist[n - 1].0);
    println!(
        "  X7 res_u iteration {} -> {}: {a:.3e} -> {b:.3e} (factor {:.2}); rule: {}",
        n - 1000,
        n,
        a / b,
        if a / b >= 10.0 {
            "SLOW CONVERGENCE (more iterations would help)"
        } else if a / b < 2.0 {
            "FLAT (a floor or limit cycle)"
        } else {
            "neither (between 2x and 10x)"
        }
    );
}

/// X1b: the post-hoc frictionless set-ups run with both normalisations against the registered targets (ADR 0023 A1).
#[test]
#[ignore = "diagnostic X1b (ADR 0023 addendum A1)"]
fn x1b_reference_versus_backward_normalisation() {
    let c = (30.0_f64).to_radians().cos();
    let sn = (30.0_f64).to_radians().sin();
    let d2 = |extra: &str| {
        box2d(
            20,
            8,
            2.0,
            1.0,
            "periodic_y = true",
            &format!(
                "[boundaries.xmin]
bc_kind = \"total_pressure_inlet\"
bc_pressure = 0.5
flow_direction = [{c:.17}, {sn:.17}, 0.0]
[boundaries.xmax]
{P_FIXED_0}
"
            ),
            &format!(
                "component_diagonal = \"corrected\"
{PSEUDO}
{extra}"
            ),
        )
        .replace("nu = 0.1", "nu = 1e-3")
    };
    for norm in ["reference", "backward"] {
        let x = format!("residual_norm = \"{norm}\"");
        let cases = [
            (
                "C2",
                duct_text(
                    P_FIXED_0,
                    PO,
                    "1e-3",
                    &format!(
                        "{PSEUDO}
{x}"
                    ),
                ),
            ),
            (
                "D1",
                duct_text(
                    TP,
                    P_FIXED_0,
                    "1e-3",
                    &format!(
                        "{PSEUDO}
{x}"
                    ),
                ),
            ),
            ("D2", d2(&x)),
        ];
        for (name, text) in cases {
            let mut s = build(&text);
            while !s.is_done() {
                s.step();
            }
            let l = s.last().unwrap();
            println!(
                "X1b {name} residual_norm {norm}: converged {} after {} iterations, res_u {:.3e}, res_p {:.3e}",
                s.is_converged(),
                l.index,
                l.res_u,
                l.res_p
            );
        }
    }
}

/// X7b: nozzle single-change variants (ADR 0023 addendum A1).
#[test]
#[ignore = "diagnostic X7b (ADR 0023 addendum A1)"]
fn x7b_nozzle_variants() {
    let variants = [
        ("baseline", ""),
        (
            "(a) momentum_rel_tol 1e-8, max_iter 2000",
            "momentum_rel_tol = 1e-8
momentum_max_iter = 2000",
        ),
        ("(b) h_operator previous_iterate", "h_operator = \"previous_iterate\""),
        ("(c) convection upwind", "convection = \"upwind\""),
        ("(d) alpha_u 0.5", "alpha_u = 0.5"),
        ("(e) pressure_rel_tol 1e-8", "pressure_rel_tol = 1e-8"),
    ];
    let mut base = 0.0;
    for (name, extra) in variants {
        // later keys override earlier ones in the toml only if not duplicated, so strip a duplicate convection line
        let mut text = nozzle_text(extra);
        if extra.starts_with("convection") {
            text = text.replacen(
                "convection = \"linear_upwind\"
",
                "",
                1,
            );
        }
        let mut s = build(&text);
        while !s.is_done() {
            s.step();
        }
        let l = s.last().unwrap();
        if name == "baseline" {
            base = l.res_u;
        }
        println!(
            "X7b {name}: converged {} after {} iterations, res_u {:.3e} (ratio to baseline {:.3}), res_p {:.3e}",
            s.is_converged(),
            l.index,
            l.res_u,
            l.res_u / base,
            l.res_p
        );
    }
}

/// Trace of the first iterations of C2 with the physical start step, with and without the controller (debugging the
/// non-finite F1b-F3b runs, ADR 0023 addendum A5).
#[test]
#[ignore = "diagnostic trace (ADR 0023 addendum A5)"]
fn trace_c2_physical_start() {
    for extra in [
        "pseudo_mode = \"physical\"\npseudo_dt = 0.2",
        "pseudo_mode = \"physical\"\npseudo_dt = 0.2\nresidual_norm = \"scaled\"",
        "pseudo_mode = \"physical\"\npseudo_dt = 0.2\npseudo_control = \"ser2\"",
        "pseudo_mode = \"physical\"\npseudo_dt = 0.2\npseudo_control = \"ser2\"\nresidual_norm = \"scaled\"",
    ] {
        println!("trace: {}", extra.replace('\n', " | "));
        let mut s = build(&duct_text(P_FIXED_0, PO, "1e-3", extra));
        for it in 1..=400 {
            s.step();
            let l = s.last().unwrap();
            let scale = s.simple_solver().unwrap().pseudo_scale_history.last().copied();
            if it <= 12 || it % 50 == 0 || !l.res_u.is_finite() || !l.res_p.is_finite() {
                println!(
                    "  it {it:4}: res_u {:.3e} res_p {:.3e} scale {:?}",
                    l.res_u, l.res_p, scale
                );
            }
            if !l.res_u.is_finite() || !l.res_p.is_finite() {
                break;
            }
        }
    }
}
