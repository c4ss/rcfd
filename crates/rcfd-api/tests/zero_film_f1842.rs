//! F-1842 (ADR 1898): a film coefficient of 0 in `[temperature]` of a solid case is an insulated surface, and a refused value
//! is named at its boundary, its key and its line.

use rcfd_api::solid_case::{run_solid_case_any, CaseRun, SolidCase};
use rcfd_fem::builders::hex_box;
use rcfd_fem::conduction::{Boundary, Conduction, Conductivity};
use rcfd_fem::SolidMesh;
use std::path::Path;

fn bar() -> SolidMesh {
    hex_box([0.0; 3], [0.1, 0.04, 0.03], [5, 2, 2]).unwrap()
}

fn film(coefficient: f64, gas_temperature: f64) -> Boundary {
    Boundary::Film {
        coefficient,
        gas_temperature,
    }
}

fn heat(boundaries: &[(&str, Boundary)]) -> Conduction {
    Conduction {
        conductivity: vec![("all".into(), Conductivity::constant(25.0).unwrap())],
        boundaries: boundaries.iter().map(|(s, b)| (s.to_string(), *b)).collect(),
        contacts: Vec::new(),
    }
}

fn bits(v: &[f64]) -> Vec<u64> {
    v.iter().map(|x| x.to_bits()).collect()
}

const BODY: &str = "[mesh]\nelement = \"hex8\"\nlengths = [0.1, 0.04, 0.03]\ndivisions = [5, 2, 2]\n\n\
    [materials.m]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\nexpansion = 1.2e-5\n\n\
    [constraints.root]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n";
const HEAT: &str = "[temperature]\nreference = 300.0\n\n[temperature.materials.m]\nconductivity = [25.0]\n\n\
    [temperature.boundaries.hot]\nsurface = \"xmin\"\ntemperature = 600.0\n\n\
    [temperature.boundaries.gas]\nsurface = \"xmax\"\nfilm_coefficient = 400.0\ngas_temperature = 320.0\n";
const SIDE: &str =
    "\n[temperature.boundaries.side]\nsurface = \"ymax\"\nfilm_coefficient = 0\ngas_temperature = 900.0\n";

#[test]
fn z1_a_film_of_zero_is_no_boundary() {
    let ends = [("xmin", Boundary::Temperature(600.0)), ("xmax", film(400.0, 320.0))];
    let without = heat(&ends).solve(&bar()).unwrap();
    let with = heat(&[ends[0], ends[1], ("ymax", film(0.0, 900.0))])
        .solve(&bar())
        .unwrap();
    assert_eq!(bits(&with.temperature), bits(&without.temperature));
    assert_eq!(bits(&with.heat[..2]), bits(&without.heat));
    assert_eq!(with.heat[2], 0.0);

    let run = |name: &str, text: String| {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("f1842_{name}"));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("case.toml");
        std::fs::write(&file, text).unwrap();
        match run_solid_case_any(&file, None) {
            Ok(CaseRun::Solid(r)) => r.report,
            Ok(_) => panic!("{name}: another kind of run"),
            Err(d) => panic!("{name}: {d:?}"),
        }
    };
    let without = run("without", format!("{BODY}{HEAT}"));
    let with = run("with", format!("{BODY}{HEAT}{SIDE}"));
    let heats = &with["temperature"]["heat"]["boundaries"];
    println!("Z1: {heats}");
    assert_eq!(heats["side"], 0.0);
    for key in ["displacement", "stress", "reactions"] {
        assert!(!with[key].is_null(), "{key}");
        assert_eq!(with[key], without[key], "{key}");
    }
    for key in ["min", "max"] {
        assert_eq!(with["temperature"][key], without["temperature"][key], "{key}");
    }
}

#[test]
fn z2_a_film_of_zero_fixes_no_level() {
    let only = heat(&[("xmin", Boundary::Flux(1.0)), ("xmax", film(0.0, 320.0))]);
    let said = only.solve(&bar()).map_or_else(|e| e.to_string(), |_| "accepted".into());
    println!("Z2: {said}");
    assert!(said.contains("level is free") && said.contains("film of 0"), "{said}");
}

#[test]
fn z3_z4_a_refusal_names_the_boundary_and_its_line() {
    let whole = format!("{BODY}{HEAT}");
    let uniform = format!("{BODY}[temperature]\nreference = 300.0\nuniform = 400.0\n");
    let gas = "temperature.boundaries.gas";
    let hot = "temperature.boundaries.hot";
    let rows = [
        (&whole, "film_coefficient = 400.0", "film_coefficient = -5", gas),
        (&whole, "film_coefficient = 400.0", "film_coefficient = inf", gas),
        (&whole, "gas_temperature = 320.0", "gas_temperature = inf", gas),
        (&whole, "temperature = 600.0", "flux = inf", hot),
        (&whole, "temperature = 600.0", "temperature = inf", hot),
        (&uniform, "uniform = 400.0", "uniform = inf", "temperature"),
        (&uniform, "reference = 300.0", "reference = inf", "temperature"),
    ];
    for (text, old, new, table) in rows {
        assert_eq!(text.matches(old).count(), 1, "{old}");
        let text = text.replace(old, new);
        let line = 1 + text.lines().position(|l| l == new).unwrap();
        let key = format!("{table}.{}", new.split(' ').next().unwrap());
        let said = SolidCase::parse_toml_in(&text, Path::new("."))
            .err()
            .unwrap_or_default();
        println!("Z3 {new}: {said:?}");
        assert_eq!(said.len(), 1, "{new}: {said:?}");
        assert_eq!((said[0].path.as_str(), said[0].line), (key.as_str(), Some(line)));
        if new.ends_with("-5") {
            let m = &said[0].message;
            let words = ["-5", "'gas'", "above 0", "0 for an insulated surface"];
            assert!(words.iter().all(|w| m.contains(w)), "Z4: {m}");
        }
    }
}

#[test]
fn z5_two_temperatures_on_an_edge_name_both_surfaces() {
    let both = heat(&[
        ("xmin", Boundary::Temperature(600.0)),
        ("ymax", Boundary::Temperature(350.0)),
    ]);
    let said = both.solve(&bar()).unwrap_err().to_string();
    println!("Z5: {said}");
    let words = ["two given temperatures", "600", "'xmin'", "350", "'ymax'"];
    assert!(words.iter().all(|w| said.contains(w)), "{said}");
}
