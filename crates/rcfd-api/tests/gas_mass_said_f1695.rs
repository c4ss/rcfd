//! F-1695, ADR 1780: a gas run says when it does not keep its mass. The rows M1 to M6 and M8 and their limits are those of the
//! registration and its amendments.

mod gas_duct;

use gas_duct::{Duct, Setting, DT, FIXED, FREE, IDEAL, REAL};
use rcfd_api::sim::Simulation;

/// What a run of 100 steps, or of all if there are fewer, says: its last errors, the balance made here from the reports, and its warnings.
struct Told {
    mass: f64,
    energy: Option<f64>,
    by_hand: f64,
    kinds: Vec<String>,
    texts: String,
    status: serde_json::Value,
    sim: Simulation,
}

fn run(name: &str, s: &Setting) -> Told {
    let duct = Duct::new(&name.replace(' ', "_"));
    let mut sim = s.start(&duct);
    let report = |sim: &Simulation, name: &str| -> f64 {
        let (_, v) = sim.report_values().into_iter().find(|(n, _)| n == name).unwrap();
        v.unwrap().value
    };
    let start = report(&sim, "mass");
    let (mut out, mut came, mut worst, mut warned) = (0.0, 0.0, 0.0_f64, Vec::new());
    // the mass before and at the start of the step, and the change that the weights of the time scheme give
    let (mut older, mut old, mut changed) = (start, start, 0.0);
    for n in 1..=s.steps.min(100) {
        sim.run(1);
        assert_eq!(sim.failure(), None, "{name}: step {n}");
        for w in ["out_open", "out_piston"].map(|r| DT * report(&sim, r)) {
            out += w;
            came -= w.min(0.0);
        }
        let now = report(&sim, "mass");
        changed += match (s.scheme, n) {
            ("bdf2", 2..) => 1.5 * (now - old) - 0.5 * (old - older),
            _ => now - old,
        };
        (older, old) = (old, now);
        worst = worst.max(((changed + out) / (start + came)).abs());
        warned.extend(sim.take_runtime_warnings());
    }
    warned.retain(|w| w["kind"].as_str().is_some_and(|k| k.starts_with("gas_")));
    let told = Told {
        mass: sim.monitors.last("mass_error").expect("no monitor mass_error"),
        energy: sim.monitors.last("energy_error"),
        by_hand: worst,
        kinds: warned.iter().map(|w| w["kind"].as_str().unwrap().to_string()).collect(),
        texts: warned.iter().map(|w| format!("{}\n", w["message"])).collect(),
        status: sim.status_json()["gas_balance"].clone(),
        sim,
    };
    println!(
        "{name}: mass_error {:.3e}, by hand {:.3e}, energy_error {:?}, {}\n{}",
        told.mass, told.by_hand, told.energy, told.status, told.texts
    );
    told
}

impl Told {
    fn count(&self, kind: &str) -> usize {
        self.kinds.iter().filter(|k| *k == kind).count()
    }
}

#[test]
fn m1_m2_the_loss_of_the_trial_is_measured_and_said() {
    let mut told = run(
        "M1",
        &Setting {
            steps: 60,
            ..Setting::trial(600.0, FIXED)
        },
    );
    assert!((told.mass - told.by_hand).abs() <= 1e-10, "M1");
    assert_eq!(told.count("gas_not_kept"), 1, "M2");
    for part in ["zero_gradient", "'open'", "limit 1e-4"] {
        assert!(told.texts.contains(part), "M2: no {part} in {}", told.texts);
    }
    assert!(told.status["sound"] == false, "M2");
    while !told.sim.is_done() {
        told.sim.run(50);
    }
    let reason = told.sim.stop_reason().unwrap_or_default().to_string();
    println!("M2 {reason}");
    assert!(
        reason.contains("not sound") && reason.contains("zero_gradient"),
        "M2: {reason}"
    );
    assert!(told.sim.html_report().contains("Mass or energy not kept"), "M2");
    panic!("numbers only");
}

#[test]
fn m3_m8_a_sound_run_is_not_blamed() {
    for (name, start, open, limit) in [("M3", 300.0, FIXED, 1e-5), ("M8", 900.0, FREE, 1e-6)] {
        let told = run(name, &Setting::trial(start, open));
        assert!((told.mass - told.by_hand).abs() <= 1e-10, "{name}");
        assert!(told.mass <= limit && told.energy.unwrap() <= 1e-5, "{name}");
        assert!(told.kinds.is_empty() && told.status["sound"] == true, "{name}");
    }
    panic!("numbers only");
}

#[test]
fn m4_the_energy_of_a_closed_box_with_a_moving_wall_and_warm_walls() {
    warm_box("M4", "convection = \"upwind\"\n");
    panic!("numbers only");
}

#[test]
fn m9_the_slant_of_the_cells_at_warm_walls_is_in_the_balance() {
    warm_box("M9", "convection = \"linear_upwind\"\n");
    panic!("numbers only");
}

fn warm_box(name: &str, convection: &str) {
    let warm = "velocity = \"fixed\"\ntemperature = \"fixed\"\ntemperature_value = 400.0\n";
    let s = Setting {
        open: warm.into(),
        piston: warm,
        convection,
        ..Setting::trial(300.0, FIXED)
    };
    let told = run(name, &s);
    assert!(told.energy.unwrap() <= 1e-5 && told.mass <= 1e-5, "{name}");
    assert!(told.kinds.is_empty(), "{name}");
}

#[test]
fn m5_bdf2_a_real_gas_and_low_mach() {
    let low = format!("{IDEAL}mode = \"low_mach\"\n");
    let real = IDEAL.replace("ideal_gas", "real_gas") + REAL;
    // cold gas comes in slowly at one end and drives the hot gas out at the other
    let inflow =
        "velocity = \"fixed\"\nvelocity_value = [-1.0, 0.0, 0.0]\ntemperature = \"fixed\"\ntemperature_value = 300.0\n";
    for (name, fluid, scheme) in [
        ("M5 bdf2", IDEAL, "bdf2"),
        ("M5 low_mach", low.as_str(), "euler"),
        ("M5 real_gas", real.as_str(), "euler"),
    ] {
        let s = Setting {
            piston: inflow,
            fluid,
            scheme,
            more: "",
            ..Setting::trial(600.0, FREE)
        };
        let told = run(name, &s);
        assert!(told.mass <= 1e-6, "{name}: {:.3e}", told.mass);
        assert!((told.mass - told.by_hand).abs() <= 1e-10, "{name}");
        assert_eq!(told.energy, None, "{name}");
    }
    panic!("numbers only");
}

#[test]
fn m6_many_open_steps_are_said_once() {
    let fluid = IDEAL.replace("= 100", "= 2");
    let s = Setting {
        fluid: &fluid,
        ..Setting::trial(900.0, FIXED)
    };
    assert_eq!(run("M6", &s).count("gas_steps_open"), 1, "M6");
    panic!("numbers only");
}
