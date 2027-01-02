//! The small cases of F-1843 (ADR 1899), for the tests of `rcfd-api` and `rcfd-cli`.
#![allow(dead_code)]

pub const SST: &str = "[turbulence]\nmodel = \"k_omega_sst\"\nrelax = 0.6\nk_initial = 0.01\nomega_initial = 10.0\n";
pub const HOT: &str = "temperature = \"fixed\"\ntemperature_value = 3.0\n";
pub const SPEED: &str = "velocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n";
/// The outlet and the inlet carry 1.5 kg/m3 at 1 m/s.
pub const FLOW: &str = "inlet = \"mass_flow\"\nmass_flow_value = 1.5\n";

/// `simple` with the pressure relaxation of 1 leaves the numbers within 15 iterations in the channel.
fn alpha_p(algorithm: &str) -> f64 {
    if algorithm == "simple" {
        0.3
    } else {
        1.0
    }
}

/// One channel of a gas with R = 1; the parts that the rows change.
pub struct Channel {
    pub algorithm: &'static str,
    pub turbulence: &'static str,
    pub walls: &'static str,
    pub inlet: &'static str,
    /// Lines of `[fluid]`, `[energy]` and `[solver]`.
    pub extra: [&'static str; 3],
    pub cells: [usize; 2],
}

pub const CHANNEL: Channel = Channel {
    algorithm: "simplec",
    turbulence: SST,
    walls: HOT,
    inlet: SPEED,
    extra: ["", "", ""],
    cells: [24, 12],
};

impl Channel {
    pub fn text(&self) -> String {
        let (
            Channel {
                algorithm,
                turbulence,
                walls,
                inlet,
                ..
            },
            [nx, ny],
        ) = (self, self.cells);
        let [fluid, energy, solver] = self.extra;
        let alpha_p = alpha_p(algorithm);
        // laminar at a Reynolds number of 250, turbulent at 25000
        let mu = if turbulence.is_empty() { 6e-3 } else { 6e-5 };
        let spec = if turbulence.is_empty() {
            ""
        } else {
            "turbulence_spec = \"values\"\nk_value = 0.0024\nomega_value = 6.0\n"
        };
        format!(
            r#"
[mesh]
generator = "box_2d"
nx = {nx}
ny = {ny}
lx = 4.0
ly = 1.0
[fluid]
density = "ideal_gas"
mode = "low_mach"
gas_constant = 1.0
gamma = 1.4
viscosity = {mu:?}
reference_pressure = 3.0
{fluid}
[energy]
enabled = true
{energy}
[initial]
velocity = [1.0, 0.0, 0.0]
temperature = 2.0
{turbulence}
[boundaries.xmin]
{inlet}{spec}temperature = "fixed"
temperature_value = 2.0
[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"
pressure_value = 0.0
[boundaries.ymin]
velocity = "fixed"
{walls}
[boundaries.ymax]
velocity = "fixed"
[reports.heat]
type = "heat_flow"
patch = "ymin"
[reports.out]
type = "mass_flow"
patch = "xmax"
[solver]
algorithm = "{algorithm}"
alpha_p = {alpha_p:?}
convection = "linear_upwind"
alpha_u = 0.8
max_iterations = 100000
tolerance_u = 1e-14
tolerance_p = 1e-14
{solver}
"#
        )
    }
}

/// A closed box of the gas with one warm and one cold wall and gravity.
pub fn closed_box(algorithm: &str, cells: usize) -> String {
    let alpha_p = alpha_p(algorithm);
    format!(
        r#"
[mesh]
generator = "box_2d"
nx = {cells}
ny = {cells}
lx = 1.0
ly = 1.0
[physics]
gravity = [0.0, -1.0, 0.0]
[fluid]
density = "ideal_gas"
mode = "low_mach"
gas_constant = 1.0
gamma = 1.4
viscosity = 2e-3
reference_pressure = 3.0
[energy]
enabled = true
[initial]
temperature = 2.0
[boundaries.xmin]
velocity = "fixed"
temperature = "fixed"
temperature_value = 2.6
[boundaries.xmax]
velocity = "fixed"
temperature = "fixed"
temperature_value = 1.8
[boundaries.ymin]
velocity = "fixed"
[boundaries.ymax]
velocity = "fixed"
[reports.heat]
type = "heat_flow"
patch = "xmin"
[solver]
algorithm = "{algorithm}"
alpha_p = {alpha_p:?}
convection = "linear_upwind"
max_iterations = 100000
tolerance_u = 1e-14
tolerance_p = 1e-14
"#
    )
}

/// The inlet of the channel below: total values, or a speed.
pub const TOTAL: &str = "inlet = \"stagnation\"\ntotal_pressure_value = 1.08e5\ntemperature_value = 306.0\n";
pub const FAST: &str = "velocity = \"fixed\"\nvelocity_value = [100.0, 0.0, 0.0]\ntemperature_value = 300.0\n";

/// A channel of air at a Mach number of 0.3 in `compressible` mode, one wall heated.
pub fn compressible(algorithm: &str, sst: bool, inlet: &str) -> String {
    let alpha_p = alpha_p(algorithm);
    let (mu, model, spec) = if sst {
        (
            1e-4,
            "[turbulence]\nmodel = \"k_omega_sst\"\nrelax = 0.6\nk_initial = 24.0\nomega_initial = 2400.0\n",
            "turbulence_spec = \"values\"\nk_value = 24.0\nomega_value = 2400.0\n",
        )
    } else {
        (6e-3, "", "")
    };
    format!(
        r#"
[mesh]
generator = "box_2d"
nx = 24
ny = 12
lx = 0.4
ly = 0.1
[fluid]
density = "ideal_gas"
mode = "compressible"
gas_constant = 287.0
gamma = 1.4
viscosity = {mu:?}
reference_pressure = 1e5
[energy]
enabled = true
[initial]
velocity = [100.0, 0.0, 0.0]
temperature = 300.0
{model}
[boundaries.xmin]
{inlet}{spec}temperature = "fixed"
[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"
pressure_value = 1e5
[boundaries.ymin]
velocity = "fixed"
temperature = "fixed"
temperature_value = 400.0
[boundaries.ymax]
velocity = "fixed"
[reports.heat]
type = "heat_flow"
patch = "ymin"
[reports.out]
type = "mass_flow"
patch = "xmax"
[solver]
algorithm = "{algorithm}"
alpha_p = {alpha_p:?}
alpha_u = 0.7
convection = "linear_upwind"
max_iterations = 100000
tolerance_u = 1e-14
tolerance_p = 1e-14
"#
    )
}

/// The cases of rows B1, B2, B3 and B6.
pub fn held() -> Vec<(String, String)> {
    let mut out = Vec::new();
    for algorithm in ["simple", "simplec"] {
        for turbulence in ["", SST] {
            for walls in ["", HOT] {
                let model = if turbulence.is_empty() { "laminar" } else { "sst" };
                let wall = if walls.is_empty() { "adiabatic" } else { "heated" };
                let case = Channel {
                    algorithm,
                    turbulence,
                    walls,
                    ..CHANNEL
                };
                out.push((format!("B1 {algorithm}, {model}, {wall}"), case.text()));
            }
        }
        out.push((format!("B2 {algorithm}"), closed_box(algorithm, 16)));
    }
    let more = |name: &str, c: Channel| (format!("B3 {name}"), c.text());
    out.push(more(
        "relaxed density",
        Channel {
            extra: ["relax_density = 0.6", "", ""],
            ..CHANNEL
        },
    ));
    let limited = "linear_upwind_limiter = \"barth_jespersen\"";
    out.push(more(
        "limited",
        Channel {
            extra: ["", "", limited],
            ..CHANNEL
        },
    ));
    out.push(more("mass flow", Channel { inlet: FLOW, ..CHANNEL }));
    let heat = "heat_source = 0.5\nviscous_heating = true";
    out.push(more(
        "heat source and friction",
        Channel {
            extra: ["", heat, ""],
            ..CHANNEL
        },
    ));
    for (name, algorithm, sst, inlet) in [
        ("simple, laminar, total", "simple", false, TOTAL),
        ("simple, sst, total", "simple", true, TOTAL),
        ("simplec, laminar, total", "simplec", false, TOTAL),
        ("simplec, sst, total", "simplec", true, TOTAL),
        ("simplec, sst, speed", "simplec", true, FAST),
    ] {
        out.push((format!("B6 {name}"), compressible(algorithm, sst, inlet)));
    }
    out
}
