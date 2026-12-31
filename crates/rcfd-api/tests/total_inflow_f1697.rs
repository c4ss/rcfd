//! F-1697, ADR 1782: `backflow_pressure = "total"` at an opening of a gas. The rows I3 to I6, I8 and I9 and their limits are
//! those of the registration and of amendment 1.

mod gas_duct;

use gas_duct::{bent_port, Duct, Setting, FREE};
use rcfd_api::case::Case;
use rcfd_api::rules::{check_case, Severity};
use rcfd_api::sim::Simulation;

const LIMITED: &str = "convection = \"linear_upwind\"\nlinear_upwind_limiter = \"barth_jespersen\"\n";
const TOTAL: &str = "backflow_pressure = \"total\"\n";

/// 600 steps of the bent port: spread of the inflow over the last 100 steps, and the steps that used up their inner iterations.
fn port(backflow: &str) -> (f64, usize) {
    let dir = Duct::of(&format!("port_{}", backflow.len()), &bent_port([12, 9], 4, 0.004));
    let text = format!(
        "[mesh]\nsource = \"file\"\nfile = {:?}\n[fluid]\ndensity = \"ideal_gas\"\ngas_constant = 287.0\nviscosity = 2e-4\nprandtl = 0.71\n\
         reference_pressure = 1e5\ninner_iterations = 100\ninner_tolerance = 1e-6\n[energy]\nenabled = true\n\
         [initial]\ntemperature = 300.0\npressure = 1e5\n\
         [boundaries.inlet]\ninlet = \"stagnation\"\ntotal_pressure_value = 100500.0\ntemperature_value = 300.0\n\
         [boundaries.open]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\npressure_value = 1e5\n{backflow}\
         [boundaries.side]\nvelocity = \"fixed\"\n\
         [solver]\nalgorithm = \"pimple\"\ntime_scheme = \"euler\"\ndt = 4e-5\nend_time = 0.024\nalpha_u = 0.9\nalpha_p = 1.0\n{LIMITED}\
         [reports.flow]\ntype = \"mass_flow\"\npatch = \"inlet\"\n",
        dir.0.to_string_lossy()
    );
    let case = Case::parse_toml(&text).unwrap_or_else(|e| panic!("{e:?}"));
    let mut sim = Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}"));
    let (mut lo, mut hi, mut open) = (f64::MAX, f64::MIN, 0);
    for n in 1..=600 {
        sim.run(1);
        assert_eq!(sim.failure(), None, "step {n}");
        open += usize::from(sim.monitors.last("inner_iterations").unwrap() >= 100.0);
        if n > 500 {
            let flow = sim.report_values()[0].1.as_ref().unwrap().value;
            assert!(flow.is_finite(), "step {n}: no number for the flow");
            (lo, hi) = (lo.min(flow), hi.max(flow));
        }
    }
    println!("port {backflow:?}: flow {lo:.4e} to {hi:.4e} kg/s, {open} open steps");
    ((hi - lo) / hi.abs().max(lo.abs()), open)
}

#[test]
fn i3_i4_the_flow_through_a_bent_port_settles() {
    let (spread, open) = port(TOTAL);
    println!("I3 spread {spread:.2e} (2e-2), I4 {open} (30)");
    assert!(spread <= 0.02, "I3: {spread:.2e}");
    assert!(open <= 30, "I4: {open}");
}

#[test]
fn i3c_with_a_static_pressure_it_does_not() {
    let (spread, _) = port("");
    println!("I3c spread {spread:.2e} (at least 1e-1)");
    assert!(spread >= 0.1, "I3c: {spread:.2e}");
}

#[test]
fn i5_the_duct_with_flow_both_ways_keeps_mass_and_energy() {
    let duct = Duct::new("i5");
    let mut s = Setting::trial(300.0, &format!("{FREE}\n{TOTAL}"));
    s.convection = LIMITED;
    let mut sim = s.start(&duct);
    for n in 1..=400 {
        sim.run(1);
        assert_eq!(sim.failure(), None, "I5: step {n}");
    }
    let [mass, energy] = ["mass_error", "energy_error"].map(|m| sim.monitors.last(m).unwrap());
    println!("I5: mass {mass:.2e}, energy {energy:.2e} (1e-6)");
    assert!(mass <= 1e-6 && energy <= 1e-6, "I5: mass {mass:e}, energy {energy:e}");
}

#[test]
fn i6_the_key_is_refused_where_it_means_nothing() {
    let refused = |fluid: &str, open: &str| {
        let text = format!(
            "[mesh]\ngenerator = \"box_2d\"\n[fluid]\n{fluid}\n[energy]\nenabled = true\n[solver]\nalgorithm = \"simplec\"\n\
             [boundaries.xmin]\n{open}\n{TOTAL}"
        );
        let made = Case::parse_toml(&text).and_then(|case| Simulation::new(&case).map(|_| ()));
        let all = made.err().unwrap_or_default();
        all.iter().any(|d| d.path == "boundaries.xmin.backflow_pressure")
    };
    let gas = "density = \"ideal_gas\"";
    let free = "velocity = \"zero_gradient\"\npressure = \"fixed\"\npressure_value = 1e5\n";
    assert!(!refused(gas, free), "I6: refused where it belongs");
    for (fluid, open, what) in [
        ("density = \"ideal_gas\"\nmode = \"low_mach\"", free, "low Mach"),
        (
            "density = \"real_gas\"\neos = \"peng_robinson\"\nspecies = \"N2\"",
            free,
            "a real gas",
        ),
        (gas, "velocity = \"zero_gradient\"\n", "no given pressure"),
        (gas, "", "a wall"),
        (
            gas,
            "inlet = \"stagnation\"\ntotal_pressure_value = 1.1e5\ntemperature_value = 300.0\n",
            "an inlet",
        ),
        (
            gas,
            &format!("{free}backflow_direction = \"zero_gradient\"\n"),
            "another direction",
        ),
    ] {
        assert!(refused(fluid, open), "I6: {what}");
    }
}

/// The hints of a gas run in time with these settings of the opening, as rule and value of the fix, and the ids of its warnings.
fn hints(edits: &[(&str, &str)]) -> (Vec<(String, String)>, Vec<String>) {
    let mut text = "[mesh]\ngenerator = \"box_2d\"\n[fluid]\ndensity = \"ideal_gas\"\n[energy]\nenabled = true\n\
                    [initial]\ntemperature = 900.0\npressure = 1e5\n[solver]\nalgorithm = \"pimple\"\n\
                    [boundaries.xmin]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\npressure_value = 1e5\n\
                    temperature = \"fixed\"\ntemperature_value = 300.0\n"
        .to_string();
    for (from, to) in edits {
        assert!(text.contains(from), "{from}");
        text = text.replace(from, to);
    }
    let all = check_case(&Case::parse_toml(&text).unwrap_or_else(|e| panic!("{e:?}")), None);
    let mine = |id: &str| id == "SV324" || id == "SV325";
    let mut found = Vec::new();
    for d in all.iter().filter(|d| mine(&d.id)) {
        assert_eq!(d.severity, Severity::Info, "{}", d.id);
        let fix = d.fix.as_ref().unwrap();
        assert_eq!(fix["path"], d.path.as_str());
        found.push((d.id.clone(), fix["value"].to_string()));
    }
    let warned = all.iter().filter(|d| d.severity == Severity::Warning);
    (found, warned.map(|d| d.id.clone()).collect())
}

#[test]
fn i8_i9_a_hint_before_the_run_and_no_new_warning() {
    let pair = |id: &str, value: &str| (id.to_string(), value.to_string());
    let (total, only) = (pair("SV324", "\"total\""), pair("SV325", "true"));
    let (both, warned) = hints(&[]);
    assert_eq!(both, [total.clone(), only.clone()]);
    assert!(!warned.iter().any(|id| id == "SV324" || id == "SV325"), "{warned:?}");
    let end = "temperature_value = 300.0\n";
    let with = |more: &str| hints(&[(end, &format!("{end}{more}"))]).0;
    assert_eq!(with(TOTAL), std::slice::from_ref(&only));
    assert_eq!(with("temperature_inflow_only = true\n"), std::slice::from_ref(&total));
    assert_eq!(hints(&[("temperature = 900.0", "temperature = 303.0")]).0, [total]);
    for (from, to) in [
        ("\"pimple\"", "\"simplec\""),
        ("\"ideal_gas\"\n", "\"ideal_gas\"\nmode = \"low_mach\"\n"),
        (
            "\"ideal_gas\"\n",
            "\"real_gas\"\neos = \"peng_robinson\"\nspecies = \"N2\"\n",
        ),
        ("\"zero_gradient\"\npressure", "\"fixed\"\npressure"),
        (
            "pressure = \"fixed\"\n",
            "inlet = \"stagnation\"\ntotal_pressure_value = 1.1e5\n",
        ),
    ] {
        assert_eq!(hints(&[(from, to)]).0, [], "{to}");
    }
}
