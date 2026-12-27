//! F-1477 (ADR 1609): a vent of high loss coefficient under steady `simplec`. Its lagged law can drive neighbouring rows of cells
//! apart; the warning SV318 names K (M1, M2), says the truth (M5) and names a way out that works (A). M4: K = 1 and 2.5 settle.

use rcfd_api::case::Case;
use rcfd_api::rules::{check_case, setup_diagnostics, RuleDiagnostic, Severity, SimFacts};
use rcfd_api::sim::Simulation;

const KEY: &str = "simplec_boundary_compensation = true\n";

/// The channel of ADR 1587: 6 m x 1 m, 60 x 12 cells, driven by 0.1 kg/s ("u") or by a total pressure of 2 Pa ("p").
fn channel(wall: &str, inlet: &str, k: f64, solver: &str) -> Case {
    let (nu, wall) = if wall == "wall" {
        (0.01, "fixed")
    } else {
        (0.001, "symmetry")
    };
    let inlet = if inlet == "u" {
        "bc_kind = \"mass_flow\"\nmass_flow_value = 0.1"
    } else {
        "bc_kind = \"total_pressure_inlet\"\nbc_pressure = 2.0"
    };
    let algorithm = if solver.contains("algorithm") {
        ""
    } else {
        "algorithm = \"simplec\"\n"
    };
    let text = format!(
        r#"
[mesh]
generator = "channel_2d"
nx = 60
ny = 12
lx = 6.0
ly = 1.0
depth = 0.1
[physics]
nu = {nu}
rho = 1.0
[boundaries.inlet]
{inlet}
[boundaries.outlet]
bc_kind = "vent"
bc_pressure = 0.0
loss_coefficient = {k:?}
[boundaries.walls]
velocity = "{wall}"
[solver]
convection = "upwind"
h_operator = "from_solution"
momentum_rel_tol = 1e-8
pressure_rel_tol = 1e-8
pressure_max_iter = 1000
max_iterations = 100000
tolerance_u = 1e-14
tolerance_p = 1e-14
{algorithm}{solver}"#
    );
    Case::parse_toml(&text).unwrap_or_else(|e| panic!("{e:?}"))
}

/// The state after `steps` iterations and its last change over its largest velocity; infinite once a value is not finite.
fn run(case: &Case, steps: usize) -> (Simulation, f64) {
    let mut s = Simulation::new(case).unwrap_or_else(|e| panic!("{e:?}"));
    let mut change = f64::INFINITY;
    for _ in 0..steps {
        let old = s.velocity().values.clone();
        s.step();
        let (mut size, mut moved, mut finite) = (0.0_f64, 0.0_f64, s.failure().is_none());
        for (a, b) in s.velocity().values.iter().zip(&old) {
            for c in 0..3 {
                finite &= a[c].is_finite();
                size = size.max(a[c].abs());
                moved = moved.max((a[c] - b[c]).abs());
            }
        }
        if !finite {
            return (s, f64::INFINITY);
        }
        change = moved / size;
    }
    (s, change)
}

/// The largest relative distance of a field from `want` in the last column of cells.
fn off(s: &Simulation, field: &str, want: f64) -> f64 {
    let x = s.geom.mesh.cell_centres();
    let v = s.field(field).unwrap();
    let last = (0..x.len()).filter(|&i| x[i][0] > 5.9);
    last.map(|i| (v[i] / want - 1.0).abs()).fold(0.0, f64::max)
}

fn found(case: &Case) -> Vec<RuleDiagnostic> {
    let mut d = check_case(case, None);
    d.retain(|d| d.id == "SV318");
    d
}

#[test]
fn m1_one_message_names_the_loss_coefficient() {
    for key in ["", KEY] {
        let case = channel("sym", "u", 10.0, key);
        let d = found(&case);
        assert_eq!(d.len(), 1, "{d:?}");
        println!("M1: {}", d[0].message);
        assert_eq!(d[0].severity, Severity::Warning);
        assert_eq!(d[0].path, "boundaries.outlet.loss_coefficient");
        for word in ["'outlet'", "K = 10,", "K = 3.333", "at most 0.45 h / U"] {
            assert!(d[0].message.contains(word), "{word}: {}", d[0].message);
        }
        // the list that a run shows
        let s = Simulation::new(&case).unwrap();
        let q = rcfd_mesh::quality::check_mesh(&s.geom.mesh);
        let shown = setup_diagnostics(&case, &SimFacts::of(&s), &s.geom.mesh, &q);
        assert_eq!(shown.iter().filter(|d| d.id == "SV318").count(), 1);
    }
}

#[test]
fn m2_other_vents_and_other_solvers_are_silent() {
    let physical = "pseudo_mode = \"physical\"\npseudo_dt = 0.04\n";
    let rows = [
        (0.0, "", 0),
        (1.0, "", 0),
        (2.5, "", 0),
        (3.3, "", 0),
        (3.4, "", 1),
        (4.2, "alpha_u = 0.7\n", 0),
        (4.4, "alpha_u = 0.7\n", 1),
        (10.0, "algorithm = \"simple\"\n", 0),
        (10.0, "algorithm = \"pimple\"\n", 0),
        (10.0, physical, 0),
    ];
    for (k, solver, want) in rows {
        assert_eq!(found(&channel("sym", "u", k, solver)).len(), want, "K = {k}, {solver}");
    }
    // the coefficient left on a patch that is no longer a vent
    let mut case = channel("sym", "u", 10.0, "");
    case.set("boundaries.outlet.bc_kind", "pressure_outlet".into()).unwrap();
    assert!(found(&case).is_empty());
}

#[test]
fn m4_weak_vents_settle_with_the_key() {
    for k in [1.0, 2.5] {
        let case = channel("sym", "p", k, KEY);
        assert!(found(&case).is_empty());
        let (s, change) = run(&case, 1000);
        let e = off(&s, "ux", (4.0 / (1.0 + k)).sqrt());
        println!("M4 K = {k}: change {change:.2e} (limit 1e-9), velocity off by {e:.2e} (limit 1e-6)");
        assert!(change <= 1e-9 && e <= 1e-6);
    }
}

#[test]
fn m5_a_strong_vent_does_not_settle() {
    let (_, change) = run(&channel("sym", "u", 10.0, KEY), 1000);
    println!("M5: change {change:.2e} (above 1e-9)");
    assert!(
        change > 1e-9,
        "K = 10 settles now: the warning SV318 and ADR 1609 need another look"
    );
}

#[test]
fn a_the_way_out_of_the_message_works() {
    let solver = format!("{KEY}pseudo_mode = \"physical\"\npseudo_dt = 0.04\n");
    let mut bad = Vec::new();
    for (wall, inlet) in [("wall", "u"), ("wall", "p"), ("sym", "u"), ("sym", "p")] {
        let (s, change) = run(&channel(wall, inlet, 10.0, &solver), 5000);
        let mut e = 0.0;
        if wall == "sym" {
            let (u, p) = if inlet == "u" {
                (1.0, 5.0)
            } else {
                ((4.0_f64 / 11.0).sqrt(), 20.0 / 11.0)
            };
            e = off(&s, "ux", u).max(off(&s, "p", p));
        }
        println!("A {wall} {inlet}: change {change:.2e} (limit 1e-9), off by {e:.2e} (limit 1e-6)");
        if !(change <= 1e-9 && e <= 1e-6) {
            bad.push(format!("{wall} {inlet}"));
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}
