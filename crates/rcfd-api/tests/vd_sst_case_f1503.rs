//! F-1503 (ADR 1646, amendment 4): k-omega SST in the variable-density solver from a case file. Rows K1 (the case against the
//! same case at constant density), K2 (heat through the walls and `fluid.prandtl_turbulent`), K3 and K4 (the inlets whose speed is a
//! result) and R (what is refused, at its key and with its words). Limits as registered; every test prints its numbers
//! before its assertion.

use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::features::FeatureRegistry;
use rcfd_api::sim::Simulation;

const T_IN: f64 = 2.0;
/// Heat capacity of the gas with R = 1 and gamma = 1.4.
const CP: f64 = 3.5;

/// A channel 20 long and 1 high, Reynolds number 25000. The gas has `rho = 1.5` and `mu/rho = 4e-5`, the `physics.nu` of the
/// case at constant density.
fn channel(physics: &str, walls: &str, iterations: usize) -> String {
    format!(
        r#"
[mesh]
generator = "box_2d"
nx = 60
ny = 40
lx = 20.0
ly = 1.0
{physics}
[initial]
velocity = [1.0, 0.0, 0.0]
temperature = {T_IN}
[turbulence]
model = "k_omega_sst"
relax = 0.6
[boundaries.xmin]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
turbulence_spec = "intensity_viscosity_ratio"
turbulence_intensity = 0.04
turbulence_viscosity_ratio = 10.0
temperature = "fixed"
temperature_value = {T_IN}
[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"
pressure_value = 0.0
[boundaries.ymin]
velocity = "fixed"
{walls}
[boundaries.ymax]
velocity = "fixed"
{walls}
[solver]
algorithm = "simplec"
convection = "linear_upwind"
alpha_u = 0.8
max_iterations = {iterations}
tolerance_u = 1e-14
tolerance_p = 1e-14
"#
    )
}

fn gas(extra: &str) -> String {
    format!(
        "[energy]\nenabled = true\n[fluid]\ndensity = \"ideal_gas\"\nmode = \"low_mach\"\ngas_constant = 1.0\ngamma = 1.4\n\
         viscosity = 6e-5\nreference_pressure = 3.0\n{extra}"
    )
}

fn run(text: &str) -> Simulation {
    let case = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}"));
    let mut sim = Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}"));
    while !sim.is_done() {
        sim.step();
    }
    assert_eq!(sim.failure(), None);
    sim
}

fn apart(a: &[f64], b: &[f64]) -> f64 {
    assert!(a.iter().chain(b).all(|x| x.is_finite()));
    let most = b.iter().fold(0.0, |m: f64, x| m.max(x.abs()));
    a.iter().zip(b).map(|(x, y)| (x - y).abs()).fold(0.0, f64::max) / most
}

fn report(sim: &Simulation, name: &str) -> f64 {
    let (_, value) = sim.report_values().into_iter().find(|(n, _)| n == name).unwrap();
    value.unwrap().value
}

/// K1.
#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: two channels, run in release")]
fn k1_the_case_equals_the_case_at_constant_density() {
    let constant = channel("[physics]\nnu = 4e-5\nrho = 1.5", "", 2000)
        .replace(&format!("temperature = \"fixed\"\ntemperature_value = {T_IN}\n"), "")
        // the form of the gas (amendment 10)
        .replace("relax = 0.6", "relax = 0.6\nwall_omega_production = \"bounded\"");
    let old = run(&constant);
    let new = run(&channel(&gas(""), "", 2000));
    println!("K1 {:?}; {:?}", old.last(), new.last());
    let off = ["ux", "k", "omega", "nut", "y_plus", "wall_distance"]
        .map(|n| (n, apart(&new.field(n).unwrap(), &old.field(n).unwrap())));
    println!("K1 {off:?}, limit 1e-8");
    assert!(off.iter().all(|o| o.1 <= 1e-8), "{off:?}");
}

/// K2.
#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: three channels, run in release")]
fn k2_the_heat_of_the_walls_is_in_the_gas() {
    let walls = "temperature = \"fixed\"\ntemperature_value = 3.0";
    let hot = |extra: &str| {
        let mut text = channel(&gas(extra), walls, 3000);
        for side in ["xmin", "xmax", "ymin", "ymax"] {
            text += &format!("[reports.{side}]\ntype = \"heat_flow\"\npatch = \"{side}\"\n");
        }
        let sim = run(&text);
        let g = &sim.geom;
        let t = sim.boundary_field("T").unwrap();
        let carried: f64 = (g.n_internal..g.mesh.n_faces())
            .map(|f| CP * sim.flux()[f] * t[f - g.n_internal])
            .sum();
        let heat = -(report(&sim, "ymin") + report(&sim, "ymax"));
        let ends = report(&sim, "xmin") + report(&sim, "xmax");
        (heat, ((heat - carried - ends) / heat).abs())
    };
    let (heat, off) = hot("");
    println!("K2 wall heat {heat:.6e}, balance off by {off:.2e}, limit 1e-8");
    let given = hot("prandtl_turbulent = 0.9").0;
    let less = hot("prandtl_turbulent = 1.8").0;
    println!("K2 wall heat with 0.9 given {given:.6e}, with 1.8 {less:.6e}, limit 0.95 of it");
    assert!(heat > 0.0 && off <= 1e-8, "{off}");
    assert_eq!(given.to_bits(), heat.to_bits());
    assert!(less < 0.95 * heat, "the key does nothing: {less} of {heat}");
}

/// A short duct with walls, fed by `inlet`.
fn duct(mode: &str, inlet: &str, outlet: f64, solver: &str) -> String {
    format!(
        r#"
[mesh]
generator = "box_2d"
nx = 20
ny = 10
lx = 0.5
ly = 0.1
[fluid]
density = "ideal_gas"
mode = "{mode}"
[energy]
enabled = true
[initial]
velocity = [20.0, 0.0, 0.0]
temperature = 300.0
[turbulence]
model = "k_omega_sst"
k_initial = 1.0
omega_initial = 1000.0
[boundaries.xmin]
{inlet}
turbulence_spec = "values"
k_value = 1.5
omega_value = 2000.0
[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"
pressure_value = {outlet}
[boundaries.ymin]
velocity = "fixed"
[boundaries.ymax]
velocity = "fixed"
[solver]
{solver}
[reports.y]
type = "y_plus"
patch = "ymin"
[reports.m]
type = "mass_flow"
patch = "xmin"
"#
    )
}

/// K3.
#[test]
fn k3_inlets_whose_speed_is_a_result() {
    let stagnation = "inlet = \"stagnation\"\ntotal_pressure_value = 101825.0\ntemperature_value = 300.0";
    let flow = "inlet = \"mass_flow\"\nmass_flow_value = 0.05\ntemperature = \"fixed\"\ntemperature_value = 300.0";
    let steady = "algorithm = \"simplec\"\nmax_iterations = 60";
    let time = "algorithm = \"pimple\"\ntime_scheme = \"bdf2\"\ndt = 1e-4\nend_time = 2e-3";
    for (name, text) in [
        (
            "stagnation, steady",
            duct("compressible", stagnation, 101_325.0, steady),
        ),
        ("stagnation, in time", duct("compressible", stagnation, 101_325.0, time)),
        ("mass flow, steady", duct("low_mach", flow, 0.0, steady)),
        ("mass flow, in time", duct("low_mach", flow, 0.0, time)),
    ] {
        let sim = run(&text);
        let g = &sim.geom;
        let inlet: Vec<usize> = g
            .mesh
            .patch("xmin")
            .unwrap()
            .faces()
            .map(|f| f - g.n_internal)
            .collect();
        let (k, w) = (sim.boundary_field("k").unwrap(), sim.boundary_field("omega").unwrap());
        let ends = |n: &str| {
            let v = sim.field(n).unwrap();
            assert!(v.iter().all(|x| x.is_finite()), "{name}: {n}");
            (
                v.iter().copied().fold(f64::MAX, f64::min),
                v.iter().copied().fold(0.0, f64::max),
            )
        };
        let (m, y) = (report(&sim, "m"), report(&sim, "y"));
        println!(
            "K3 {name}: k {:?}, omega {:?}, nut {:?}, y+ {y:.1}, mass flow {m:.4}",
            ends("k"),
            ends("omega"),
            ends("nut")
        );
        assert!(inlet.iter().all(|&i| k[i] == 1.5 && w[i] == 2000.0), "{name}");
        assert!(
            ends("k").0 > 0.0 && ends("omega").0 > 0.0 && ends("nut").1 > 0.0,
            "{name}"
        );
        assert!(y > 0.0 && m < 0.0, "{name}: y+ {y}, mass flow {m}");
        assert!(sim.monitors.get("res_nut").is_some(), "{name}");
        assert_eq!(sim.field_unit("omega"), Some("1/s"), "{name}");
        assert_eq!(
            sim.turbulence_model().map(|m| m.0).as_deref(),
            Some("k_omega_sst"),
            "{name}"
        );
    }
}

/// K4: a steady run with the mass flow given equals the one with its speed given, laminar and turbulent.
#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: four ducts, run in release")]
fn k4_a_mass_flow_inlet_in_a_steady_run_equals_its_speed() {
    // the box is one cell deep; its depth is that of the inlet area over the height
    let speed = |sim: &Simulation| {
        let g = &sim.geom;
        let faces = g.mesh.patch("xmin").unwrap().faces();
        let area: f64 = faces.map(|f| g.mesh.face_area_vectors()[f][0].abs()).sum();
        0.05 / (area * 101_325.0 / (287.058 * 300.0))
    };
    let steady = "algorithm = \"simplec\"\nmax_iterations = 1000\ntolerance_u = 1e-14\ntolerance_p = 1e-14";
    let fixed = "temperature = \"fixed\"\ntemperature_value = 300.0";
    let given = format!("inlet = \"mass_flow\"\nmass_flow_value = 0.05\n{fixed}");
    let mut worst = 0.0_f64;
    for turbulent in [false, true] {
        let text = |inlet: &str| {
            let t = duct("low_mach", inlet, 0.0, steady);
            if turbulent {
                t
            } else {
                laminar(&t)
            }
        };
        let flow = run(&text(&given));
        let u = speed(&flow);
        let same = run(&text(&format!(
            "velocity = \"fixed\"\nvelocity_value = [{u:?}, 0.0, 0.0]\n{fixed}"
        )));
        let off = apart(&flow.field("ux").unwrap(), &same.field("ux").unwrap());
        println!(
            "K4 turbulent {turbulent}: speed {u:.4}, ux off by {off:.2e}, limit 1e-8; {:?}",
            flow.last()
        );
        worst = worst.max(off);
    }
    assert!(worst <= 1e-8, "{worst}");
}

/// A case of [`duct`] without its turbulence.
fn laminar(text: &str) -> String {
    let mut text = text.replace("[reports.y]\ntype = \"y_plus\"\npatch = \"ymin\"\n", "");
    let (a, b) = (
        text.find("[turbulence]").unwrap(),
        text.find("[boundaries.xmin]").unwrap(),
    );
    text.replace_range(a..b, "");
    text.replace(
        "turbulence_spec = \"values\"\nk_value = 1.5\nomega_value = 2000.0\n",
        "",
    )
}

fn said(text: &str) -> Vec<Diagnostic> {
    match Case::parse_toml(text) {
        Err(e) => e,
        Ok(c) => c.semantic_errors(),
    }
}

/// R.
#[test]
fn r_what_is_refused_says_so() {
    let flow = "inlet = \"mass_flow\"\nmass_flow_value = 0.05\ntemperature = \"fixed\"\ntemperature_value = 300.0";
    let base = duct(
        "compressible",
        flow,
        101_325.0,
        "algorithm = \"pimple\"\ndt = 1e-4\nend_time = 1e-3",
    );
    assert!(said(&base).is_empty(), "{:?}", said(&base));
    let registry = FeatureRegistry::builtin();
    let fires = |text: &str| {
        let tree = rcfd_core::settings::SettingsTree::from_json(
            rcfd_api::schema::case_schema(),
            &toml::from_str(text).unwrap(),
        );
        registry.violations(&tree.unwrap().to_json(), None).len()
    };
    assert_eq!(fires(&base), 0, "the registry refuses the case");

    let model = "model = \"k_omega_sst\"\n";
    let with = |line: &str| (model.to_string(), format!("{model}{line}\n"));
    let end = |table: &str| ("[reports.y]".to_string(), format!("{table}\n[reports.y]"));
    let mut rows: Vec<((String, String), &str, String)> = Vec::new();
    for other in ["k_epsilon", "spalart_allmaras", "k_omega_wilcox", "smagorinsky", "rsm"] {
        rows.push((
            (model.into(), format!("model = \"{other}\"\n")),
            "turbulence.model",
            format!("turbulence.model = \"{other}\" is not supported with fluid.density = \"ideal_gas\": use \"k_omega_sst\" or \"laminar\""),
        ));
    }
    rows.push((
        (
            "density = \"ideal_gas\"".into(),
            "density = \"real_gas\"\nspecies = \"N2\"".into(),
        ),
        "turbulence.model",
        "a turbulence model is not supported with fluid.density = \"real_gas\"".into(),
    ));
    for (key, value) in [("sst_variant", "bsl"), ("wall_omega", "low_re")] {
        rows.push((
            with(&format!("{key} = \"{value}\"")),
            Box::leak(format!("turbulence.{key}").into_boxed_str()),
            format!("turbulence.{key} = \"{value}\" is not supported with fluid.density = \"ideal_gas\""),
        ));
    }
    let bdf2 = |more: &str| {
        (
            "algorithm = \"pimple\"".to_string(),
            format!("algorithm = \"pimple\"\ntime_scheme = \"{more}\""),
        )
    };
    rows.extend([
        (
            with("roughness_height = 1e-4"),
            "turbulence.roughness_height",
            "turbulence.roughness_height is not supported with fluid.density = \"ideal_gas\"".to_string(),
        ),
        (
            with("time_fallback = \"euler\""),
            "turbulence.time_fallback",
            "turbulence.time_fallback = \"euler\" is not supported with fluid.density = \"ideal_gas\"".into(),
        ),
        (
            bdf2("bdf2_bounded"),
            "solver.time_scheme",
            "solver.time_scheme = \"bdf2_bounded\" with a turbulence model is not supported with fluid.density = \"ideal_gas\"".into(),
        ),
        (
            end("[regions.part]\nturbulence = \"laminar\""),
            "regions.part.turbulence",
            "a laminar region is not supported with fluid.density = \"ideal_gas\"".into(),
        ),
        (
            ("turbulence_spec = \"values\"".into(), "turbulence_length = 0.01".into()),
            "boundaries.xmin.turbulence_spec",
            "the speed of a stagnation or mass_flow inlet is a result, so a turbulence model needs turbulence_spec = \"values\" here".into(),
        ),
        (
            ("k_value = 1.5".into(), "k_value = 1.5\nturbulence = \"inlet\"".into()),
            "boundaries.xmin.turbulence",
            "turbulence roles do not apply to the variable-density solver".into(),
        ),
        (
            (model.into(), "model = \"laminar\"\n".into()),
            "fluid.prandtl_turbulent",
            "the turbulent Prandtl number needs turbulence.model = \"k_omega_sst\" with fluid.density = \"ideal_gas\"".into(),
        ),
        (
            end("[dynamic_mesh]\nenabled = true\ndeformation = \"smoothing\"\nmoving_patches = [\"ymax\"]\nfixed_patches = [\"ymin\"]"),
            "turbulence.model",
            "a turbulence model is not available with fluid.density other than \"constant\" on a moving mesh (ADR 1646)".into(),
        ),
    ]);
    let mut missed = 0;
    for ((from, to), key, words) in &rows {
        let mut text = base.clone();
        if *key == "fluid.prandtl_turbulent" {
            text = text.replace(
                "density = \"ideal_gas\"",
                "density = \"ideal_gas\"\nprandtl_turbulent = 0.8",
            );
            assert!(said(&text).is_empty(), "{:?}", said(&text));
        }
        assert!(text.contains(from.as_str()), "{from}");
        let e = said(&text.replacen(from.as_str(), to, 1));
        let hit = e.iter().any(|d| d.path == *key && d.message == *words);
        println!("R {key}: {}", if hit { "as written" } else { "MISSED" });
        if !hit {
            println!("  wanted {words:?}\n  got {e:?}");
            missed += 1;
        }
    }
    let ke = base.replace(model, "model = \"k_epsilon\"\n");
    assert!(fires(&ke) > 0, "the registry lets k_epsilon through");
    // at constant density the refusal of ADR 1646 stays: no turbulent heat flux there
    let constant = channel("[energy]\nenabled = true", "", 10);
    let e = said(&constant);
    let kept = e
        .iter()
        .any(|d| d.path == "turbulence.model" && d.message.contains("together with the energy equation"));
    println!(
        "R constant density with energy: {}",
        if kept { "refused" } else { "MISSED" }
    );
    assert!(missed == 0 && kept, "{missed} of {} rows", rows.len());
}

/// Without a model the solver has none of the new fields.
#[test]
fn a_laminar_gas_has_no_turbulence_fields() {
    let inlet =
        "velocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\ntemperature = \"fixed\"\ntemperature_value = 300.0";
    let text = laminar(&duct(
        "low_mach",
        inlet,
        0.0,
        "algorithm = \"simplec\"\nmax_iterations = 3",
    ));
    let sim = run(&text);
    for n in ["k", "omega", "nut", "y_plus"] {
        assert!(sim.field(n).is_err(), "{n}");
    }
    assert!(sim.monitors.get("res_nut").is_none() && sim.turbulence_model().is_none());
}
