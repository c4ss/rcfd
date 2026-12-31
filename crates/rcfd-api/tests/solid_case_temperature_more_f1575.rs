//! F-1575 (ADR 1669, addendum 1): what the first run of the checks left out. X1: the analyses and tables that the first
//! refusal test does not name, and a shell; S2: a flux and a film given in the case file.

use rcfd_api::solid_case::{run_solid_case_any, CaseRun, SolidCase};
use rcfd_fem::conduction::{Boundary, Conduction, Conductivity};
use rcfd_fem::thermal::temperature_field;
use rcfd_fem::{ElementKind, SolidMesh};
use std::path::Path;

const BODY: &str = "[materials.m]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\nexpansion = 1.2e-5\n\n\
    [constraints.root]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n";
const UNIFORM: &str = "[temperature]\nreference = 300.0\nuniform = 400.0\n\n";

#[test]
fn x1_the_other_analyses_refuse_a_temperature_at_its_key() {
    let tables = [
        "[prestressed_modal]\n",
        "[rotating]\n",
        "[cyclic_modal]\n",
        "[harmonic]\n",
        "[direct_harmonic]\n",
        "[time_stepping]\n",
        "[random_vibration]\n",
        "[radiated_sound]\n",
        "[superelements.a]\nfile = \"a.toml\"\nset = \"xmax\"\n",
        "[shell_sections.a]\nelement_set = \"all\"\n",
    ];
    let mut cases: Vec<(&str, &str, &str)> = tables.iter().map(|t| (*t, "", *t)).collect();
    cases.push(("mesh.excluded_sets", "excluded_sets = [\"a\"]\n", ""));
    let mut missed = Vec::new();
    for (name, in_mesh, table) in cases {
        let mesh = format!("[mesh]\nelement = \"hex8\"\nlengths = [1.0, 0.1, 0.1]\ndivisions = [2, 1, 1]\n{in_mesh}\n");
        let text = format!("{mesh}{BODY}{UNIFORM}{table}");
        let said = SolidCase::parse_toml_in(&text, Path::new("."))
            .err()
            .unwrap_or_default();
        let ok = said.iter().any(|d| d.path == "temperature" && d.line.is_some());
        println!("X1 {name:?}: {said:?}");
        if !ok {
            missed.push((name, said));
        }
    }
    assert!(missed.is_empty(), "{missed:?}");
}

#[test]
fn x1_a_shell_is_refused() {
    let mut mesh = SolidMesh::new(vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]]).unwrap();
    mesh.add_block(ElementKind::Shell4, vec![0, 1, 2, 3]).unwrap();
    mesh.add_element_set("plate", vec![0]).unwrap();
    let heat = Conduction {
        conductivity: vec![("plate".into(), Conductivity::constant(1.0).unwrap())],
        boundaries: Vec::new(),
        contacts: Vec::new(),
    };
    let said = heat.solve(&mesh).map_or_else(|e| e.to_string(), |_| "accepted".into());
    println!("X1 shell: {said}");
    assert!(said.contains("solid elements"), "{said}");
}

#[test]
fn s2_a_flux_and_a_film_given_in_the_file() {
    let (q, h, gas, k, length) = (4.0e4, 400.0, 320.0, 25.0, 0.1);
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1575_flux");
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("case.toml");
    let text = format!(
        "[mesh]\nelement = \"hex8\"\nlengths = [0.1, 0.04, 0.03]\ndivisions = [5, 2, 2]\n\n{BODY}\
         [temperature]\nreference = 300.0\n\n[temperature.materials.m]\nconductivity = [{k:?}]\n\n\
         [temperature.boundaries.hot]\nsurface = \"xmin\"\nflux = {q:?}\n\n\
         [temperature.boundaries.gas]\nsurface = \"xmax\"\nfilm_coefficient = {h:?}\ngas_temperature = {gas:?}\n"
    );
    std::fs::write(&file, text).unwrap();
    let r = match run_solid_case_any(&file, None) {
        Ok(CaseRun::Solid(r)) => r,
        Ok(_) => panic!("not a plain run"),
        Err(d) => panic!("{d:?}"),
    };
    let model = &r.setup.model;
    let found = temperature_field(model).unwrap().unwrap().0;
    let direct = Conduction {
        conductivity: vec![("all".into(), Conductivity::constant(k).unwrap())],
        boundaries: vec![
            ("xmin".into(), Boundary::Flux(q)),
            (
                "xmax".into(),
                Boundary::Film {
                    coefficient: h,
                    gas_temperature: gas,
                },
            ),
        ],
        contacts: Vec::new(),
    };
    let direct = direct.solve(model.mesh()).unwrap().temperature;
    let span = q / h + q * length / k;
    let far = model.mesh().nodes().iter().zip(found).fold(0.0f64, |m, (p, t)| {
        m.max((t - (gas + q / h + q * (length - p[0]) / k)).abs() / span)
    });
    let furthest = direct
        .iter()
        .zip(found)
        .fold(0.0f64, |m, (a, b)| m.max((a - b).abs() / span));
    println!("S2 in the file: {far:.3e} of the span; from the library {furthest:.3e} (limit <= 1e-9)");
    assert!(far <= 1e-9 && furthest <= 1e-9, "{far:e} {furthest:e}");
}
