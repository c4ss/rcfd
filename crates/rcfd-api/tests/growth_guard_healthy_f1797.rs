//! F-1797 (ADR 1853, amendment 5): healthy runs that the guard of the carried quantities must leave alone, since it is on by default.
//! Rows B9 to B13: each run with the default and with `growth_guard = "off"` has the same bits, no warning and no early end. The
//! cases are made here, so `rules_w19c` E2 does not evaluate them.

mod pressed_box;

use pressed_box::{flow, steady, CALM};
use rcfd_api::case::Case;
use rcfd_api::runctl::{self, RunOptions};
use rcfd_api::sim::Simulation;
use std::path::PathBuf;
use std::sync::Mutex;

const IN_TIME: &str = "algorithm = \"pimple\"\ntime_scheme = \"euler\"\ndt = 0.01\nend_time = 3.0\n";

/// An own folder below the temporary one, removed at the end of the test.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("rcfd-f1797-healthy-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Runs `text` with the default and with the guard off; the values of `field` at the end.
fn left_alone(what: &str, text: &str, field: &str) -> Vec<f64> {
    let [a, b] = ["", "growth_guard = \"off\"\n"].map(|guard| {
        let case = Case::parse_toml(&text.replace("[solver]\n", &format!("[solver]\n{guard}")));
        let case = case.unwrap_or_else(|e| panic!("{what}: {e:?}"));
        let sim = Mutex::new(Simulation::new(&case).unwrap_or_else(|e| panic!("{what}: {e:?}")));
        let mut lowered = 0;
        let out = runctl::drive(&sim, &RunOptions::default(), &|| false, &mut |e| {
            lowered += usize::from(e["kind"] == "relaxation_lowered");
        });
        assert_eq!(lowered, 0, "{what}: the relaxation was lowered");
        assert_ne!(out.state, "diverged", "{what}: {}", out.reason);
        (sim.into_inner().unwrap().field(field).unwrap(), out.iterations)
    });
    let range = a.0.iter().fold([f64::INFINITY, f64::NEG_INFINITY], |[lo, hi], v| {
        [lo.min(*v), hi.max(*v)]
    });
    println!("{what}: {:.6e} to {:.6e} after {}", range[0], range[1], a.1);
    assert_eq!(a.1, b.1, "{what}");
    assert!(a.0.iter().zip(&b.0).all(|(x, y)| x.to_bits() == y.to_bits()), "{what}");
    a.0
}

fn largest(v: &[f64]) -> f64 {
    v.iter().copied().fold(f64::NEG_INFINITY, f64::max)
}

/// A source of `size` in a small spot; `late`: it sets in at the time 1.
fn spot(size: &str, late: bool) -> String {
    let at = "exp(0 - 200*((x/1 [m]-0.4)*(x/1 [m]-0.4)+(y/1 [m]-0.5)*(y/1 [m]-0.5)))";
    let on = if late { " * max(0, min(1, 1e3*(t/1 [s]-1)))" } else { "" };
    format!("{size} * {at}{on}")
}

/// The scalar case of [`flow`] with a start at `start`, `inlet` at the inlet and `walls` at bottom and top (`None`: no slope there).
fn scalar(dir: &Folder, solver: &str, lines: &str, start: f64, inlet: f64, walls: Option<f64>) -> String {
    let side = |name: &str, v: f64| format!("[scalars.warm.boundaries.{name}]\ntype = \"fixed\"\nvalue = {v:?}\n");
    let mut text = flow(&dir.0, &CALM, 1.0, solver, lines, "")
        .replace("initial = 1.0", &format!("initial = {start:?}"))
        .replace(&side("inlet", 1.0), &side("inlet", inlet));
    for name in ["bottom", "top"] {
        text = text.replace(&side(name, 0.0), &walls.map_or(String::new(), |v| side(name, v)));
    }
    text
}

#[test]
fn b9_a_strong_source_far_beyond_the_set_range() {
    let dir = Folder::new("b9");
    let lines = |late, more: &str| {
        format!(
            "diffusivity = 1e-3\n{more}source_expression = \"{} / 1 [s]\"\n",
            spot("1e7", late)
        )
    };
    for (what, solver, lines) in [
        ("B9 steady", steady(400, ""), lines(false, "")),
        ("B9 steady, relax 0.05", steady(400, ""), lines(false, "relax = 0.05\n")),
        ("B9 in time, setting in late", IN_TIME.into(), lines(true, "")),
    ] {
        let v = left_alone(what, &scalar(&dir, &solver, &lines, 0.0, 1.0, None), "warm");
        assert!(largest(&v) > 1e3, "{what}");
    }
}

#[test]
fn b10_an_even_start() {
    let dir = Folder::new("b10");
    for (what, solver, late) in [
        ("B10 steady", steady(400, ""), false),
        ("B10 in time, setting in late", IN_TIME.into(), true),
    ] {
        let lines = format!(
            "diffusivity = 1e-3\nsource_expression = \"{} / 1 [s]\"\n",
            spot("50", late)
        );
        let v = left_alone(what, &scalar(&dir, &solver, &lines, 300.0, 300.0, Some(300.0)), "warm");
        assert!(largest(&v) > 301.0, "{what}");
    }
}

/// [`flow`] without its scalar, with a temperature that starts at 300: `sides` are lines for named sides, `energy` for `[energy]`.
fn heated(dir: &Folder, speed: f64, solver: &str, energy: &str, sides: &[(&str, &str)], more: &str) -> String {
    let text = flow(&dir.0, &CALM, speed, solver, "", "");
    let mut text = text[..text.find("[scalars.warm]").unwrap()]
        .replace("nu = 0.02\n", "nu = 0.02\nrho = 1.0\ncp = 1.0\nconductivity = 0.001\n")
        .replace("[initial]\n", "[initial]\ntemperature = 300.0\n");
    for (side, lines) in sides {
        let head = format!("[boundaries.{side}]\n");
        assert!(text.contains(&head));
        text = text.replace(&head, &format!("{head}{lines}"));
    }
    format!("{text}[energy]\nenabled = true\nbuoyancy = false\n{energy}{more}")
}

#[test]
fn b11_a_strong_heat_source_from_an_even_start() {
    let dir = Folder::new("b11");
    let even = "temperature = \"fixed\"\ntemperature_value = 300.0\n";
    let sides = ["inlet", "bottom", "top"].map(|s| (s, even));
    for (what, solver, energy, late) in [
        ("B11 steady", steady(400, ""), "", false),
        ("B11 steady, relax 0.05", steady(400, ""), "relax = 0.05\n", false),
        ("B11 in time, setting in late", IN_TIME.into(), "", true),
    ] {
        let source = format!(
            "[zone_sources.hot]\nvalue_expression = \"{}\"\n",
            spot("5e4 [W/m^3]", late)
        );
        let v = left_alone(what, &heated(&dir, 1.0, &solver, energy, &sides, &source), "T");
        assert!(largest(&v) > 2000.0, "{what}");
    }
}

/// No temperature is set anywhere; in the steady runs the heat leaves to the outside through the other wall.
#[test]
fn b11_a_heat_flux_alone() {
    let dir = Folder::new("b11flux");
    let flux = ("bottom", "temperature = \"heat_flux\"\nheat_flux_value = 50.0\n");
    let outside = (
        "top",
        "temperature = \"convection\"\nheat_transfer_coefficient = 5.0\nfree_stream_temperature = 300.0\n",
    );
    for (what, solver, energy, sides) in [
        ("B11 flux in time", IN_TIME.to_string(), "", &[flux][..]),
        ("B11 flux steady", steady(400, ""), "", &[flux, outside]),
        (
            "B11 flux steady, relax 0.05",
            steady(400, ""),
            "relax = 0.05\n",
            &[flux, outside],
        ),
    ] {
        let text = heated(&dir, 0.0, &solver, energy, sides, "").replace(
            "[boundaries.outlet]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n",
            "[boundaries.outlet]\nvelocity = \"fixed\"\n",
        );
        assert!(!text.contains("pressure = \"fixed\""));
        assert!(largest(&left_alone(what, &text, "T")) > 2000.0, "{what}");
    }
}

#[test]
fn b12_a_mass_fraction_that_enters() {
    let dir = Folder::new("b12");
    let species = "[species.A]\ndiffusivity = 1e-3\n[species.A.boundaries.inlet]\ntype = \"fixed\"\nvalue = 1.0\n\
                   [species.B]\nremainder = true\ninitial = 1.0\n";
    for (what, solver) in [("B12 steady", steady(400, "")), ("B12 in time", IN_TIME.into())] {
        let text = flow(&dir.0, &CALM, 1.0, &solver, "", "");
        let text = format!("{}{species}", &text[..text.find("[scalars.warm]").unwrap()]);
        assert!(largest(&left_alone(what, &text, "A")) > 0.5, "{what}");
    }
}

/// The guard does not look at a gas of variable density; the key changes nothing there.
#[test]
fn b13_fast_heating_of_a_gas_of_variable_density() {
    let side = |s: &str| format!("[boundaries.{s}]\nvelocity = \"fixed\"\n");
    let sides = ["xmax", "ymin", "ymax", "xmin"].map(side).concat();
    let text = format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 16\nny = 16\nlx = 0.1\nly = 0.1\n[fluid]\ndensity = \"ideal_gas\"\n\
         gas_constant = 287.0\ngamma = 1.4\nmode = \"low_mach\"\nreference_pressure = 101325.0\n[energy]\nenabled = true\n\
         relax = 1.0\nheat_source = 2e8\n[initial]\ntemperature = 300.0\npressure = 101325.0\n{sides}temperature = \"fixed\"\n\
         temperature_value = 300.0\n[solver]\nalgorithm = \"pimple\"\ntime_scheme = \"euler\"\ndt = 1e-4\nend_time = 1e-2\n"
    );
    assert!(largest(&left_alone("B13", &text, "T")) > 2000.0);
}
