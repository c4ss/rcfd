//! F-1839 (ADR 1895): a start patch (`initial.patches`) that a solver ignores says so (A1 to A3), and a steady gas that runs away
//! from rest at the first iteration says what to do (B1, B2).

use rcfd_api::case::Case;
use rcfd_api::rules::{check_case, RuleDiagnostic};
use rcfd_api::sim::Simulation;
use rcfd_api::value_range::{Given, Largest, ValueWatch, FACTOR};

const GAS: &str = "[fluid]\ndensity = \"ideal_gas\"\n[energy]\nenabled = true\n[initial]\nvelocity = [1.0, 0.0, 0.0]\npressure = 1e5\ntemperature = 300.0\n";
const STEADY: &str = "[solver]\nalgorithm = \"simplec\"\n";

/// A duct with a start of its own in its right half: 16 of 32 cells.
fn duct(physics: &str, outlet: &str, inlet: &str) -> String {
    format!(
        r#"[mesh]
generator = "box_2d"
nx = 8
ny = 4
lx = 0.8
ly = 0.1
{physics}
[boundaries.xmin]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
temperature = "fixed"
temperature_value = 300.0
{inlet}
[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"
pressure_value = {outlet}
[boundaries.ymin]
velocity = "symmetry"
[boundaries.ymax]
velocity = "symmetry"
[registers.half]
type = "box"
box_min = [0.4, -1.0, -1.0]
box_max = [1.0, 1.0, 1.0]
"#
    )
}

fn patch(name: &str, variable: &str, value: &str) -> String {
    format!("[initial.patches.{name}]\nregister = \"half\"\nvariable = \"{variable}\"\nvalue = [{value}]\n")
}

fn case(text: &str) -> Case {
    Case::parse_toml(text).unwrap_or_else(|d| panic!("{d:?}\n{text}"))
}

fn said(c: &Case) -> Vec<RuleDiagnostic> {
    check_case(c, None).into_iter().filter(|d| d.id == "SV338").collect()
}

/// Each solver with the variables it knows.
fn solvers() -> Vec<(&'static str, String, Vec<&'static str>)> {
    let flow = vec!["velocity", "pressure", "temperature"];
    let pimple = "[solver]\nalgorithm = \"pimple\"\ndt = 1e-5\nend_time = 1e-4\n";
    let constant =
        "[physics]\nnu = 1e-3\n[energy]\nenabled = true\n[initial]\nvelocity = [1.0, 0.0, 0.0]\ntemperature = 300.0\n";
    let sst = "[turbulence]\nmodel = \"k_omega_sst\"\nk_initial = 0.01\nomega_initial = 100.0\n";
    let inlet = "turbulence_spec = \"values\"\nk_value = 0.01\nomega_value = 100.0";
    let low = GAS
        .replace("\"ideal_gas\"\n", "\"ideal_gas\"\nmode = \"low_mach\"\n")
        .replace("pressure = 1e5\n", "");
    vec![
        ("constant density", duct(&format!("{constant}{STEADY}"), "0.0", ""), flow.clone()),
        ("gas", duct(&format!("{GAS}{STEADY}"), "1e5", ""), flow.clone()),
        ("gas, low Mach", duct(&format!("{low}{STEADY}"), "0.0", ""), flow.clone()),
        ("gas in time", duct(&format!("{GAS}{pimple}"), "1e5", ""), flow.clone()),
        (
            "gas with SST",
            // the model needs a wall
            duct(&format!("{GAS}{sst}{STEADY}"), "1e5", inlet)
                .replace("[boundaries.ymin]\nvelocity = \"symmetry\"", "[boundaries.ymin]\nvelocity = \"fixed\""),
            vec!["velocity", "pressure", "temperature", "k", "omega"],
        ),
        (
            "density-based",
            "[mesh]\ngenerator = \"box_2d\"\nnx = 8\nny = 4\nlx = 0.8\nly = 0.1\n[solver]\nalgorithm = \"compressible\"\nend_time = 1e-5\n\
             [compressible.initial.left]\ndensity = 1.2\npressure = 1e5\n\
             [registers.half]\ntype = \"box\"\nbox_min = [0.4, -1.0, -1.0]\nbox_max = [1.0, 1.0, 1.0]\n"
                .into(),
            flow,
        ),
    ]
}

/// The field that the variable of a patch sets, and a value for it.
fn field_of(variable: &str) -> (&str, &str) {
    match variable {
        "velocity" => ("ux", "5.0, 0.0, 0.0"),
        "pressure" => ("p", "101000.0"),
        "temperature" => ("T", "400.0"),
        "k" => ("k", "0.5"),
        _ => ("omega", "7000.0"),
    }
}

/// A1, A3: a patch acts on the start, or SV338 names it.
#[test]
fn a1_a_patch_acts_or_says_that_it_does_not() {
    for (solver, text, variables) in solvers() {
        let plain = case(&text);
        assert!(said(&plain).is_empty(), "{solver} without a patch");
        let before = Simulation::new(&plain).unwrap_or_else(|e| panic!("{solver}: {e:?}"));
        for v in variables {
            let (field, value) = field_of(v);
            let c = case(&format!("{text}{}", patch("right", v, value)));
            let sim = Simulation::new(&c).unwrap_or_else(|e| panic!("{solver}, {v}: {e:?}"));
            let (a, b) = (before.field(field).unwrap(), sim.field(field).unwrap());
            let changed = a.iter().zip(&b).filter(|(a, b)| a.to_bits() != b.to_bits()).count();
            let warned = said(&c).len();
            println!(
                "A1 {solver}, {v}: {changed} of {} cells changed, {warned} warnings",
                a.len()
            );
            assert!(
                matches!((changed, warned), (16, 0) | (0, 1)),
                "{solver}, {v}: {changed} cells changed and {warned} warnings"
            );
        }
    }
}

/// A2.
#[test]
fn a2_the_warning_names_the_patch_and_the_field() {
    let all = solvers();
    let text = |i: usize| {
        let patches = [
            patch("hot", "temperature", "400.0"),
            patch("high", "pressure", "2e5"),
            patch("low", "pressure", "9e4"),
        ];
        said(&case(&format!("{}{}", all[i].1, patches.concat())))
    };
    // a gas takes all three
    assert!(text(1).is_empty(), "{:?}", text(1));
    let density_based = text(5);
    assert_eq!(density_based.len(), 3, "{density_based:?}");
    let paths: Vec<&str> = density_based.iter().map(|d| d.path.as_str()).collect();
    assert!(paths.contains(&"initial.patches.high.variable"), "{paths:?}");
    assert!(density_based.iter().all(|d| d.message.contains("compressible.initial")));
}

/// D4: the pressure patch of a gas acts on its cells alone, the density follows it, and a pressure of 0 is refused.
#[test]
fn c1_the_pressure_patch_of_a_gas_acts() {
    let gas = &solvers()[1].1;
    let sim = Simulation::new(&case(&format!("{gas}{}", patch("high", "pressure", "2e5"))))
        .unwrap_or_else(|e| panic!("{e:?}"));
    let (p, rho) = (sim.field("p_abs").unwrap(), sim.field("rho").unwrap());
    let centres = sim.geom.mesh.cell_centres();
    for (c, x) in centres.iter().enumerate() {
        let want = if x[0] > 0.4 { 2e5 } else { 1e5 };
        assert_eq!(p[c], want, "cell {c}");
        assert!(
            (rho[c] / (want / (287.058 * 300.0)) - 1.0).abs() < 1e-12,
            "cell {c}: {}",
            rho[c]
        );
    }
    let refused = Simulation::new(&case(&format!("{gas}{}", patch("none", "pressure", "0.0"))));
    assert!(refused.is_err_and(|e| e[0].message.contains("above 0 Pa")));
}

/// The nozzle of ADR 1870, amendment 3, with the start `speed`.
fn nozzle(speed: &str) -> Simulation {
    let text = format!(
        r#"[mesh]
generator = "nozzle_2d"
nx = 120
ny = 24
lx = 0.06
ly = 0.010
throat_height = 0.003
exit_height = 0.008
[fluid]
density = "ideal_gas"
pressure_upwind = "flux"
convective_diagonal = "kept"
[energy]
enabled = true
[initial]
velocity = [{speed}, 0.0, 0.0]
pressure = 268000.0
temperature = 293.0
[solver]
algorithm = "simplec"
convection = "linear_upwind"
linear_upwind_limiter = "barth_jespersen"
simplec_boundary_compensation = true
[boundaries.xmin]
inlet = "stagnation"
total_pressure_value = 268000.0
temperature_value = 293.0
velocity = "zero_gradient"
[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"
pressure_value = 101325.0
temperature = "zero_gradient"
[boundaries.ymin]
velocity = "symmetry"
[boundaries.ymax]
velocity = "fixed"
"#
    );
    Simulation::new(&case(&text)).unwrap_or_else(|e| panic!("{e:?}"))
}

/// B1.
#[test]
fn b1_a_gas_that_runs_away_from_rest_says_what_to_do() {
    let mut sim = nozzle("0.0");
    sim.step();
    let out = sim
        .value_watch()
        .now()
        .expect("from rest the first iteration is out of range")
        .clone();
    println!("B1 {}", out.message());
    assert_eq!((out.quantity, out.step), ("speed", 1));
    let text = out.message();
    for part in ["started at rest", "1.0132e5", "2.6800e5", "initial.velocity"] {
        assert!(text.contains(part), "{part}: {text}");
    }
    let mut sim = nozzle("100.0");
    sim.step();
    assert!(sim.value_watch().now().is_none(), "{:?}", sim.value_watch().now());
}

/// B2.
#[test]
fn b2_without_one_of_the_conditions_the_text_is_the_old_one() {
    let rest = Given {
        pressure: [1e5, 2e5],
        temperature: [300.0, 300.0],
        density: [1.2, 2.4],
        gas: Some([287.0, 1004.5]),
        density_solved: true,
        size: 1.0,
        at_rest: true,
        ..Given::default()
    };
    let text = |g: &Given, step: usize, hot: bool| {
        let [speed, temperature, _] = g.references();
        let far = |x: f64, on: bool| (if on { 2.0 * FACTOR * x } else { 1.0 }, 3);
        let v = Largest {
            speed: far(speed, !hot),
            temperature: Some(far(temperature, hot)),
            ..Largest::default()
        };
        let mut w = ValueWatch::default();
        w.given = Some(g.clone());
        assert!(w.observe(&v, step, |_| [0.0; 3]));
        w.now().unwrap().message()
    };
    let end = "the numbers of this run are then not a solution";
    assert!(!text(&rest, 1, false).ends_with(end), "all conditions hold");
    let moving = Given {
        at_rest: false,
        ..rest.clone()
    };
    let level = Given {
        pressure: [1e5, 1e5],
        ..rest.clone()
    };
    for (what, t) in [
        ("a later iteration", text(&rest, 2, false)),
        ("a temperature", text(&rest, 1, true)),
        ("a start with flow", text(&moving, 1, false)),
        ("one pressure", text(&level, 1, false)),
    ] {
        assert!(t.ends_with(end), "{what}: {t}");
    }
}
