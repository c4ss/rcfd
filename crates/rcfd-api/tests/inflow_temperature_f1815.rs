//! F-1815 (ADR 1871): SV333 names an inflow that no temperature is given for, and nothing else.

use rcfd_api::case::Case;
use rcfd_api::rules::Severity;
use rcfd_api::sim::Simulation;

const COLD: &str = "temperature = \"fixed\"\ntemperature_value = 300.0";

/// A channel with walls of 350 K that starts at 300 K, with `inlet` in the table of the patch where the flow comes in.
fn channel(inlet: &str) -> String {
    format!(
        r#"
[mesh]
generator = "channel_2d"
nx = 20
ny = 8
lx = 2.0
ly = 1.0
[physics]
nu = 0.05
rho = 1.0
cp = 1.0
conductivity = 0.05
[energy]
enabled = true
buoyancy = false
[initial]
temperature = 300.0
[boundaries.inlet]
{inlet}
[boundaries.outlet]
velocity = "zero_gradient"
pressure = "fixed"
[boundaries.walls]
velocity = "fixed"
temperature = "fixed"
temperature_value = 350.0
[solver]
algorithm = "simplec"
convection = "upwind"
max_iterations = 600
tolerance_u = 1e-7
[reports.comes_in]
type = "area_average"
patch = "inlet"
field = "T"
"#
    )
}

fn moving(speed: f64) -> String {
    format!("velocity = \"fixed\"\nvelocity_value = [{speed:?}, 0.0, 0.0]\n")
}

fn build(text: &str) -> Simulation {
    let case = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

/// The paths of the SV333 of a case; each must be a warning that names its key.
fn named(text: &str) -> Vec<String> {
    let found = build(text).setup_slips().into_iter().filter(|d| d.id == "SV333");
    found
        .map(|d| {
            assert!(d.severity == Severity::Warning && d.message.contains(&d.path), "{d}");
            d.path
        })
        .collect()
}

const INLET: [&str; 1] = ["boundaries.inlet.temperature"];

fn in_time(text: &str) -> String {
    text.replace("\"simplec\"", "\"pimple\"\ndt = 0.01\nend_time = 0.1")
}

/// A box with a gas of variable density, flow along x.
fn gas(inlet: &str) -> String {
    format!(
        r#"
[mesh]
generator = "box_2d"
nx = 10
ny = 4
lx = 1.0
ly = 0.1
[fluid]
density = "ideal_gas"
gas_constant = 287.0
[energy]
enabled = true
[initial]
velocity = [10.0, 0.0, 0.0]
temperature = 300.0
pressure = 100000.0
[boundaries.xmin]
{inlet}
[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"
pressure_value = 100000.0
[boundaries.ymin]
velocity = "symmetry"
[boundaries.ymax]
velocity = "symmetry"
[solver]
algorithm = "simplec"
max_iterations = 5
"#
    )
}

#[test]
fn w1_an_inflow_without_a_temperature_is_named() {
    let text = channel(&moving(0.5));
    assert_eq!(named(&text), INLET);
    assert_eq!(named(&in_time(&text)), INLET);
    assert_eq!(named(&gas(&moving(10.0))), ["boundaries.xmin.temperature"]);
}

#[test]
fn w2_the_other_kinds_of_inflow_are_named() {
    for inlet in [
        "bc_kind = \"mass_flow\"\nmass_flow_value = 0.5".to_string(),
        "bc_kind = \"total_pressure_inlet\"\nbc_pressure = 0.5".to_string(),
        moving(0.5).replace("\"fixed\"", "\"freestream\"\npressure = \"freestream\""),
    ] {
        assert_eq!(named(&channel(&inlet)), INLET, "{inlet}");
    }
}

#[test]
fn w3_silent_where_a_temperature_is_given_or_nothing_comes_in() {
    let given = moving(0.5) + COLD;
    let flux = moving(0.5) + "temperature = \"heat_flux\"\nheat_flux_value = 1.0";
    for text in [
        channel(&given),
        in_time(&channel(&given)),
        channel(&flux),
        channel(&moving(-0.5)),
        gas(&(moving(10.0) + COLD)),
        // the walls' temperature belongs to the energy equation
        channel(&moving(0.5)).replace("enabled = true", "enabled = false"),
        channel("bc_kind = \"mass_flow\"\nmass_flow_value = -0.5"),
    ] {
        assert!(named(&text).is_empty(), "{text}");
    }
}

#[test]
fn w4_silent_at_a_sliding_lid_and_a_periodic_side() {
    let (head, tail) = (
        "[mesh]\ngenerator = \"box_2d\"\nnx = 8\nny = 8\n",
        "[physics]\nnu = 0.05\nconductivity = 0.05\n[energy]\nenabled = true\n[solver]\nalgorithm = \"simplec\"\n\
         [boundaries.ymin]\nvelocity = \"fixed\"\ntemperature = \"fixed\"\n\
         [boundaries.ymax]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n",
    );
    let sides = "[boundaries.xmin]\nvelocity = \"fixed\"\n[boundaries.xmax]\nvelocity = \"fixed\"\n";
    assert!(named(&format!("{head}{tail}{sides}")).is_empty());
    assert!(named(&format!("{head}periodic_x = true\n{tail}")).is_empty());
}

/// Why it matters: with nothing to hold it, the fluid comes in warmed by the walls downstream.
#[test]
fn w5_the_incoming_fluid_takes_the_temperature_of_the_channel() {
    let comes_in = |inlet: &str| {
        let mut sim = build(&channel(inlet));
        while !sim.step().done {}
        let all = sim.report_values();
        let value = all.into_iter().find(|(n, _)| n == "comes_in").unwrap().1.unwrap().value;
        println!("inlet {inlet:?}: {value} K");
        value
    };
    let (given, free) = (comes_in(&(moving(0.5) + COLD)), comes_in(&moving(0.5)));
    assert!((given - 300.0).abs() < 1e-9, "{given}");
    assert!((free - given).abs() > 5.0, "{free}");
}
