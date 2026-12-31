//! F-1729 step 1, ADR 1786: a conductivity that follows the temperature. The rows K1 to K4 and K6 and their limits are those of the
//! registration.

use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::sim::Simulation;
use rcfd_reactor::toy;

const LAW: &str = "conductivity = 0.03\nconductivity_exponent = 0.7\nconductivity_t_ref = 300.0\n";

fn start(text: &str) -> Result<Simulation, Vec<Diagnostic>> {
    Simulation::new(&Case::parse_toml(text)?)
}

/// Steady heat flow through `n` cells of gas at rest between 300 and 900 K. The mesh is one cell of `0.1 / n` thick.
fn heat(n: usize, law: &str) -> f64 {
    let text = format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = {n}\nny = 2\nlx = 0.1\nly = 0.02\n\
         [fluid]\ndensity = \"ideal_gas\"\nmode = \"low_mach\"\nreference_pressure = 1e5\n{law}\
         [energy]\nenabled = true\nrelax = 1.0\n[initial]\ntemperature = 600.0\n\
         [solver]\nalgorithm = \"simplec\"\nmax_iterations = 400\ntolerance_u = 1e-14\ntolerance_p = 1e-14\n\
         [boundaries.xmin]\nvelocity = \"fixed\"\ntemperature = \"fixed\"\ntemperature_value = 300.0\n\
         [boundaries.xmax]\nvelocity = \"fixed\"\ntemperature = \"fixed\"\ntemperature_value = 900.0\n\
         [boundaries.ymin]\nvelocity = \"symmetry\"\n[boundaries.ymax]\nvelocity = \"symmetry\"\n\
         [reports.cold]\ntype = \"heat_flow\"\npatch = \"xmin\"\n[reports.hot]\ntype = \"heat_flow\"\npatch = \"xmax\"\n"
    );
    let mut sim = start(&text).unwrap_or_else(|e| panic!("{e:?}"));
    sim.run(400);
    let flow = |name: &str| {
        let all = sim.report_values();
        let found = all.iter().find(|r| r.0 == name).expect(name);
        found.1.as_ref().unwrap_or_else(|e| panic!("{e:?}")).value
    };
    let (cold, hot) = (flow("cold"), flow("hot"));
    assert!(
        (cold + hot).abs() <= 1e-7 * cold,
        "not steady: {cold} W out, {hot} W out"
    );
    cold
}

/// The heat with the law over that with a constant conductivity, which these cells have exactly, against the closed form.
fn error_of_the_heat(n: usize) -> f64 {
    let found = heat(n, LAW) / heat(n, "conductivity = 0.03\n");
    let exact = (900.0_f64.powf(1.7) - 300.0_f64.powf(1.7)) / (1.7 * 300.0_f64.powf(0.7) * 600.0);
    found / exact - 1.0
}

#[test]
fn k1_k2_the_heat_between_two_plates_is_the_closed_form_at_second_order() {
    let e = [10, 20, 40].map(|n| error_of_the_heat(n).abs());
    let order = [(e[0] / e[1]).log2(), (e[1] / e[2]).log2()];
    println!("K1 {:.2e} (1e-3), K2 orders {order:.3?} (1.8)", e[2]);
    assert!(e[2] <= 1e-3, "K1: {e:?}");
    assert!(order.iter().all(|&o| o >= 1.8), "K2: {order:?}");
    panic!("numbers only");
}

/// A closed box with walls of 300 K; `gas` are the keys of `[fluid]` and the tables after them.
fn box_with_cold_walls(gas: &str) -> String {
    let mut s = String::from(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 20\nny = 4\nlx = 0.1\nly = 0.02\n[solver]\nalgorithm = \"pimple\"\n\
         time_scheme = \"euler\"\ndt = 5e-5\nend_time = 1.0\nalpha_u = 0.7\nalpha_p = 1.0\nmomentum_rel_tol = 1e-8\n\
         pressure_rel_tol = 1e-8\npressure_max_iter = 20000\n[energy]\nenabled = true\nrelax = 1.0\n\
         [initial]\npressure = 1e5\ntemperature = 900.0\n",
    );
    for w in ["xmin", "xmax", "ymin", "ymax"] {
        s += &format!("[boundaries.{w}]\nvelocity = \"fixed\"\ntemperature = \"fixed\"\ntemperature_value = 300.0\n");
    }
    s + "[fluid]\ndensity = \"ideal_gas\"\ninner_iterations = 300\ninner_tolerance = 1e-10\n" + gas
}

fn after_20_steps(gas: &str) -> Simulation {
    let mut sim = start(&box_with_cold_walls(gas)).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(sim.run(20), 20);
    assert_eq!(sim.failure(), None);
    sim
}

#[test]
fn k3_with_the_exponent_0_no_bit_moves() {
    let given = after_20_steps("conductivity = 0.03\n");
    let zero = after_20_steps("conductivity = 0.03\nconductivity_exponent = 0.0\nconductivity_t_ref = 700.0\n");
    let law = after_20_steps(LAW);
    let bits = |sim: &Simulation, name: &str| -> Vec<u64> {
        let values = sim.field(name).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        values.iter().map(|x| x.to_bits()).collect()
    };
    for name in ["T", "p", "rho"] {
        assert_eq!(bits(&given, name), bits(&zero, name), "K3: {name}");
    }
    assert_ne!(bits(&given, "T"), bits(&law, "T"), "K3: the law changes nothing");
    panic!("numbers only");
}

fn two_gases() -> String {
    toy::thermo_text(&[
        ("HE", vec![("HE", 1.0)], 2.5, 0.0, 4.0),
        ("CO2", vec![("C", 1.0), ("O", 2.0)], 4.5, -47000.0, 4.0),
    ])
}

#[test]
fn k4_two_species_between_cold_walls_keep_their_energy() {
    let species = "[species.HE]\ndiffusivity = 2e-4\ninitial = 0.2\n[species.CO2]\nremainder = true\n";
    let sim = after_20_steps(&format!("{LAW}thermo_text = '''\n{}'''\n{species}", two_gases()));
    let energy = sim.monitors.last("energy_error").unwrap();
    println!("K4: energy {energy:.2e} (1e-6)");
    assert!(energy <= 1e-6, "K4: {energy:e}");
    panic!("numbers only");
}

#[test]
fn k6_the_law_is_refused_where_it_means_nothing() {
    let refused = |gas: &str| {
        let all = start(&format!(
            "[mesh]\ngenerator = \"box_2d\"\n[energy]\nenabled = true\n[fluid]\n{gas}"
        ))
        .err();
        all.unwrap_or_default()
            .iter()
            .any(|d| d.path == "fluid.conductivity_exponent")
    };
    let exponent = "conductivity_exponent = 0.7\n";
    assert!(
        refused(&format!("density = \"ideal_gas\"\n{exponent}")),
        "K6: no conductivity"
    );
    assert!(refused(LAW), "K6: constant density");
    let real = "density = \"real_gas\"\neos = \"peng_robinson\"\nspecies = \"N2\"\n";
    assert!(refused(&format!("{real}{LAW}")), "K6: a real gas");
    panic!("numbers only");
}
