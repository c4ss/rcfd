//! F-1696, ADR 1781: `temperature_inflow_only` in a case. The rows O6 and O7 and their limits are those of the registration.

mod gas_duct;

use gas_duct::{Duct, Setting, FIXED};
use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;

#[test]
fn o6_o9_the_duct_with_flow_both_ways_keeps_its_mass() {
    cycle("O6", 900.0);
    cycle("O9", 600.0);
}

/// One cycle of the duct with gas of `start` K that goes out, while gas of 300 K comes in.
fn cycle(name: &str, start: f64) {
    let duct = Duct::new(name);
    let mut sim = Setting::trial(start, &format!("{FIXED}\ntemperature_inflow_only = true")).start(&duct);
    let mut said = Vec::new();
    for _ in 0..400 {
        sim.run(1);
        assert_eq!(sim.failure(), None);
        said.extend(sim.take_runtime_warnings());
    }
    said.retain(|w| w["kind"].as_str().is_some_and(|k| k.starts_with("gas_")));
    let last = |name: &str| sim.monitors.last(name).unwrap_or_else(|| panic!("no monitor {name}"));
    let open = sim.status_json()["gas_balance"]["open_steps"].clone();
    let (mass, energy) = (last("mass_error"), last("energy_error"));
    let field = sim.field("T").unwrap();
    assert!(
        field.iter().all(|t| t.is_finite()),
        "{name}: a temperature is no number"
    );
    let mesh = &sim.geom.mesh;
    let at_open = mesh.patch("open").unwrap().faces().map(|f| field[mesh.owner()[f]]);
    let t = at_open.fold(0.0, f64::max);
    println!("{name}: mass {mass:.2e}, energy {energy:.2e}, {t:.1} K at the opening, {said:?}");
    assert!(
        mass <= 1e-6 && energy <= 1e-5,
        "{name}: mass {mass:e}, energy {energy:e}"
    );
    assert_eq!(open, 0, "{name}: steps that used up their inner iterations");
    assert!(said.is_empty(), "{name}: {said:?}");
    assert!(t < 330.0, "{name}: {t} K at the opening");
}

#[test]
fn o7_the_key_is_refused_where_it_means_nothing() {
    let refused = |fluid: &str, open: &str| {
        let text = format!(
            "[mesh]\ngenerator = \"box_2d\"\n[fluid]\n{fluid}\n[energy]\nenabled = true\n[solver]\nalgorithm = \"simplec\"\n\
             [boundaries.xmin]\n{open}\ntemperature_inflow_only = true\n"
        );
        let made = Case::parse_toml(&text).and_then(|case| Simulation::new(&case).map(|_| ()));
        let all = made.err().unwrap_or_default();
        all.iter().any(|d| d.path == "boundaries.xmin.temperature_inflow_only")
    };
    let gas = "density = \"ideal_gas\"";
    let free = "velocity = \"zero_gradient\"\npressure = \"fixed\"\npressure_value = 1e5\n";
    let fixed = "temperature = \"fixed\"\ntemperature_value = 300.0";
    assert!(!refused(gas, &format!("{free}{fixed}")), "O7: refused where it belongs");
    assert!(refused("", &format!("{free}{fixed}")), "O7: constant density");
    assert!(refused(gas, free), "O7: no fixed temperature");
    assert!(refused(gas, fixed), "O7: fixed velocity");
    let inlet = "inlet = \"stagnation\"\ntotal_pressure_value = 1.1e5\n";
    assert!(refused(gas, &format!("{free}{inlet}{fixed}")), "O7: an inlet");
}
