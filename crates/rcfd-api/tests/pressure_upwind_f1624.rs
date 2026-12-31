//! F-1624, ADR 1705: with `fluid.pressure_upwind = "flux"` the mass of every cell closes in a converged run of the
//! variable-density solver. Checks S1 to S5, with the limits registered in the ADR before any code. The planted fault is the
//! mutation patch beside this file.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;

const INLET: f64 = 40.0;
const FLUX: &str = "pressure_upwind = \"flux\"";
const SIMPLEC: &str = "algorithm = \"simplec\"\nmax_iterations = 2000";
const SIMPLE: &str = "algorithm = \"simple\"\nalpha_u = 0.7\nalpha_p = 0.3\nmax_iterations = 2000";

/// Air of a high viscosity through a channel of 30 x 10 cells. `fluid` is a line of `[fluid]`.
fn channel(fluid: &str, solver: &str, scheme: &str) -> Simulation {
    let text = format!(
        r#"
[mesh]
generator = "box_2d"
nx = 30
ny = 10
lx = 0.3
ly = 0.1
[fluid]
density = "ideal_gas"
gas_constant = 287.0
viscosity = 0.02
{fluid}
[energy]
enabled = true
relax = 0.9
[initial]
velocity = [10.0, 0.0, 0.0]
temperature = 300.0
pressure = 101325.0
[boundaries.xmin]
velocity = "fixed"
velocity_value = [{INLET:.1}, 0.0, 0.0]
temperature = "fixed"
temperature_value = 300.0
[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"
pressure_value = 101325.0
[boundaries.ymin]
velocity = "fixed"
[boundaries.ymax]
velocity = "fixed"
[solver]
{solver}
convection = "{scheme}"
momentum_rel_tol = 1e-8
pressure_rel_tol = 1e-8
"#
    );
    let case = Case::parse_toml(&text).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}"))
}

/// Run to the end; the imbalance of the worst cell in the last iteration, and whether the run converged.
fn finish(sim: &mut Simulation) -> (f64, bool) {
    let mut last = f64::NAN;
    while !sim.is_done() {
        last = sim.step().continuity;
    }
    (last, sim.is_converged())
}

#[test]
fn s1_every_cell_closes_in_a_converged_run() {
    let mut missed = Vec::new();
    for (name, solver) in [("simplec", SIMPLEC), ("simple", SIMPLE)] {
        for scheme in ["upwind", "linear_upwind"] {
            let (worst, converged) = finish(&mut channel(FLUX, solver, scheme));
            println!("S1 {name} {scheme}: worst cell {worst:.2e} m/s (limit 1e-7), converged {converged}");
            if worst > 1e-7 || worst.is_nan() || !converged {
                missed.push((name, scheme));
            }
        }
    }
    assert!(missed.is_empty(), "S1 missed: {missed:?}");
}

#[test]
fn s2_s3_without_the_key_a_cell_stays_open_and_the_flow_is_nearly_the_same() {
    for (name, solver) in [("simplec", SIMPLEC), ("simple", SIMPLE)] {
        let mut before = channel("", solver, "linear_upwind");
        let mut after = channel(FLUX, solver, "linear_upwind");
        let (open, _) = finish(&mut before);
        finish(&mut after);
        let speeds = [&before, &after].map(|s| s.field("speed").unwrap());
        let moved = speeds[0]
            .iter()
            .zip(&speeds[1])
            .map(|(a, b)| (a - b).abs())
            .fold(0.0, f64::max)
            / INLET;
        println!("S2 {name}: worst cell {open:.2e} m/s (at least 1e-4); S3: speed moves by {moved:.2e} (limit 1e-2)");
        assert!(open >= 1e-4, "S2 {name}: {open:e}");
        assert!(moved <= 1e-2, "S3 {name}: {moved:e}");
    }
}

#[test]
fn s4_predicted_is_the_case_without_the_key() {
    let run = |fluid: &str| {
        let mut sim = channel(fluid, SIMPLEC, "linear_upwind");
        finish(&mut sim);
        ["ux", "uy", "p", "T", "rho"].map(|f| {
            let v = sim.field(f).unwrap();
            v.iter().map(|x| x.to_bits()).collect::<Vec<_>>()
        })
    };
    let (none, predicted, flux) = (run(""), run("pressure_upwind = \"predicted\""), run(FLUX));
    assert!(none == predicted, "S4: predicted changes a bit");
    assert!(none != flux, "S4: flux reaches nothing");
}

#[test]
fn s5_a_run_in_time_ends_at_its_end_time() {
    let time = "algorithm = \"pimple\"\ntime_scheme = \"euler\"\ndt = 1e-3\nend_time = 0.02";
    let mut sim = channel(FLUX, time, "linear_upwind");
    finish(&mut sim);
    println!("S5: {:?} at {}", sim.stop_reason(), sim.time());
    assert!((sim.time() - 0.02).abs() < 1e-12, "S5: stopped at {}", sim.time());
    for f in ["T", "rho", "speed"] {
        assert!(sim.field(f).unwrap().iter().all(|x| x.is_finite()), "S5: {f}");
    }
}
