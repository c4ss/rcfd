//! F-1841 (ADR 1897): a gas with one temperature everywhere. The default says why its run ends unconverged (E1), `balance` lets it
//! converge (E2), also turbulent (E3), and ends a heated gas as before (E4a, E4c, E5c). Limits as registered; E4c and E5c
//! take the place of E4b and E5, which were missed (amendment 3).

use rcfd_api::case::Case;
use rcfd_api::runctl::{self, RunOptions};
use rcfd_api::sim::Simulation;
use std::sync::Mutex;

const BALANCE: &str = "residual_norm = \"balance\"\n";
const LOW_MACH: &str = "mode = \"low_mach\"\ngas_constant = 1.0\nreference_pressure = 3.0\nviscosity = 0.015\n";

/// The channel of the ADR with walls at the temperature `wall`; the gas enters with 2 and has the density 1.5.
fn channel(fluid: &str, outlet: f64, wall: f64, model: &str, iterations: usize, target: f64) -> String {
    let inlet = if model.is_empty() {
        ""
    } else {
        "turbulence_spec = \"intensity_viscosity_ratio\"\nturbulence_intensity = 0.04\nturbulence_viscosity_ratio = 10.0\n"
    };
    let warm = |t: f64| format!("temperature = \"fixed\"\ntemperature_value = {t:?}\n");
    format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 40\nny = 16\nlx = 4.0\nly = 1.0\n[energy]\nenabled = true\n\
         [fluid]\ndensity = \"ideal_gas\"\ngamma = 1.4\n{fluid}{model}\
         [initial]\nvelocity = [1.0, 0.0, 0.0]\ntemperature = 2.0\n\
         [boundaries.xmin]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n{inlet}{enters}\
         [boundaries.xmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\npressure_value = {outlet:?}\n\
         [boundaries.ymin]\nvelocity = \"fixed\"\n{wall}[boundaries.ymax]\nvelocity = \"fixed\"\n{wall}\
         [solver]\nalgorithm = \"simplec\"\nconvection = \"linear_upwind\"\nalpha_u = 0.8\nmax_iterations = {iterations}\n\
         tolerance_u = {target:e}\ntolerance_p = {target:e}\n",
        enters = warm(2.0),
        wall = warm(wall),
    )
}

struct Ran {
    sim: Simulation,
    reason: String,
}

fn run(text: &str) -> Ran {
    let case = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:#?}"));
    let sim = Mutex::new(Simulation::new(&case).unwrap_or_else(|e| panic!("{e:#?}")));
    let out = runctl::drive(&sim, &RunOptions::default(), &|| false, &mut |_| {});
    let sim = sim.into_inner().unwrap();
    println!("   {} after {}: {}", out.state, out.iterations, out.reason);
    println!("   last res_T {:?}", res_t(&sim).last());
    Ran {
        sim,
        reason: out.reason,
    }
}

fn res_t(sim: &Simulation) -> Vec<f64> {
    sim.monitors.get("res_T").unwrap().y.clone()
}

/// The largest difference of the velocities over the largest speed.
fn apart(a: &Simulation, b: &Simulation) -> f64 {
    let (a, b) = (&a.velocity().values, &b.velocity().values);
    let most = a.iter().flatten().fold(0.0_f64, |m, x| m.max(x.abs()));
    let pairs = a.iter().flatten().zip(b.iter().flatten());
    pairs.fold(0.0_f64, |m, (x, y)| m.max((x - y).abs())) / most
}

/// E1 and E2, or E3 with a turbulence model.
fn one_temperature(row: &str, text: &str, limit: f64) {
    let without = run(text);
    let notices = without.sim.time_notices();
    let keys: Vec<&str> = notices.iter().map(|n| n.key).collect();
    println!("{row} default: {keys:?} {:?}", notices.first().map(|n| &n.message));
    let with = run(&format!("{text}{BALANCE}"));
    let d = apart(&without.sim, &with.sim);
    println!("{row} balance: apart by {d:.2e}, limit {limit:e}");
    assert!(!without.sim.is_converged());
    assert!(*res_t(&without.sim).last().unwrap() > 0.01);
    assert_eq!(keys, ["even_temperature"]);
    let said = &notices[0].message;
    assert!(
        said.contains("res_T") && said.contains("solver.residual_norm = \"balance\""),
        "{said}"
    );
    assert!(with.sim.is_converged(), "{}", with.reason);
    assert!(with.sim.time_notices().is_empty());
    assert!(d <= limit, "{d}");
}

#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: two channels, run in release")]
fn e1_e2_the_key_lets_a_gas_of_one_temperature_converge() {
    one_temperature("E1, E2", &channel(LOW_MACH, 0.0, 2.0, "", 600, 1e-8), 1e-6);
}

#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: two channels, run in release")]
fn e3_the_same_with_a_turbulence_model() {
    let fluid = LOW_MACH.replace("0.015", "6e-5");
    let sst = "[turbulence]\nmodel = \"k_omega_sst\"\nrelax = 0.6\n";
    one_temperature("E3", &channel(&fluid, 0.0, 2.0, sst, 1500, 1e-6), 1e-4);
}

/// The target of the heated rows.
const TARGET: f64 = 1e-8;

/// A heated gas takes the same iterations and gives the same bits with and without the key. A `res_T` may differ only by being 0 with the
/// key, and only where the default is below the target already (ADR 1897, amendment 3).
fn same(row: &str, text: &str) {
    let (a, b) = (run(text).sim, run(&format!("{text}{BALANCE}")).sim);
    let (ra, rb) = (res_t(&a), res_t(&b));
    println!("{row}: {} and {} iterations", a.iteration(), b.iteration());
    assert!(a.is_converged() && b.is_converged());
    assert_eq!(a.iteration(), b.iteration());
    assert_eq!(ra.len(), rb.len());
    let pairs = || ra.iter().zip(&rb).enumerate();
    let (zeros, highest) = pairs()
        .filter(|(_, (_, y))| **y == 0.0)
        .fold((0, 0.0_f64), |(n, m), (_, (x, _))| (n + 1, m.max(*x)));
    println!(
        "{row}: 0 with the key in {zeros} iterations, where the default is at most {highest:.2e}, target {TARGET:e}"
    );
    for (i, (x, y)) in pairs() {
        let taken_for_zero = *y == 0.0 && *x < TARGET;
        assert!(
            x.to_bits() == y.to_bits() || taken_for_zero,
            "{row} iteration {}: {x:e}, {y:e}",
            i + 1
        );
    }
    let bits = |sim: &Simulation, name: &str| -> Vec<u64> {
        let field = sim.field(name).unwrap();
        field.into_iter().map(f64::to_bits).collect()
    };
    for field in ["T", "ux", "uy"] {
        assert!(bits(&a, field) == bits(&b, field), "{row} {field}");
    }
}

#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: two channels, run in release")]
fn e4a_a_heating_of_one_millionth_stays_right() {
    let text = channel(LOW_MACH, 0.0, 2.000002, "", 600, 1e-8);
    let (a, b) = (run(&text).sim, run(&format!("{text}{BALANCE}")).sim);
    let (ta, tb) = (a.field("T").unwrap(), b.field("T").unwrap());
    let most = ta.iter().zip(&tb).fold(0.0_f64, |m, (x, y)| m.max((x - y).abs()));
    println!("E4a apart by {:.2e} of the heating, limit 1e-3", most / 2e-6);
    assert!(b.is_converged());
    assert!(most / 2e-6 <= 1e-3, "{most}");
}

#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: two channels, run in release")]
fn e4c_a_heating_of_one_hundredth_ends_as_before() {
    same("E4c", &channel(LOW_MACH, 0.0, 2.02, "", 600, TARGET));
}

#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: two channels, run in release")]
fn e5c_a_heated_compressible_gas_ends_as_before() {
    let fluid = "mode = \"compressible\"\ngas_constant = 100.0\nreference_pressure = 300.0\nviscosity = 0.015\n";
    same("E5c", &channel(fluid, 300.0, 4.0, "", 600, TARGET));
}
