//! F-973 (ADR 0870): a check that tells the two Newton tolerances of the solid case file's `[nonlinear]` apart. The case file
//! `solid_cases_si/nonlinear_tolerances.toml` (FB1 of ADR 0867 with `residual_tolerance = 1e-2`, `energy_tolerance = 1.0`)
//! against the same library calls with the tolerances as read (NT0, NT1) and swapped (NT2); the mutation MU2 of ADR 0867
//! (the two read from each other's key) must make it fail. Every row is printed with its number; the test fails at its end
//! if a row missed.

use rcfd_api::solid_case::{run_nonlinear, NonlinearRun, SolidCase};
use rcfd_fem::builders::hex_box;
use rcfd_fem::material::HyperelasticEnergy;
use rcfd_fem::nonlinear::{solve, NewtonOptions, NonlinearResult};
use rcfd_fem::solve::DirectFactor;
use rcfd_fem::{Constraint, Load, Material, SolidMesh, SolidModel};
use serde_json::Value;
use std::path::{Path, PathBuf};

struct Checks(Vec<String>);

impl Checks {
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value.is_finite() && value <= limit;
        println!(
            "{name}: {value:.4e} (limit <= {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value:e} > {limit:e}"));
        }
    }
    fn holds(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {detail} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{name}: {detail}"));
        }
    }
}

fn base_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("solid_cases_si")
}

const RESIDUAL: f64 = 1e-2;
const ENERGY: f64 = 1.0;

fn select(mesh: &SolidMesh, lo: [f64; 3], hi: [f64; 3]) -> Vec<usize> {
    mesh.nodes()
        .iter()
        .enumerate()
        .filter(|(_, p)| (0..3).all(|c| p[c] >= lo[c] && p[c] <= hi[c]))
        .map(|(i, _)| i)
        .collect()
}

/// The library model of the case file (ADR 0867 D4, FB1): the same mesh, node sets by the same boxes, the constraints and
/// the load in ascending order of their names.
fn library_model() -> SolidModel {
    let mut mesh = hex_box([0.0; 3], [2.0, 0.1, 0.1], [20, 2, 2]).unwrap();
    let n0 = select(&mesh, [-1e-9, -1e-9, 0.049999999], [1e-9, 1e-9, 0.050000001]);
    let n1 = select(
        &mesh,
        [-1e-9, 0.099999999, 0.049999999],
        [1e-9, 0.100000001, 0.050000001],
    );
    mesh.add_node_set("root_n0", n0).unwrap();
    mesh.add_node_set("root_n1", n1).unwrap();
    let mut m = SolidModel::new(mesh);
    let nh = Material::hyperelastic(HyperelasticEnergy::neo_hookean(1.0e6, 3.0e6).unwrap(), 1100.0).unwrap();
    m.add_material("all", nh).unwrap();
    for (set, comps) in [("root_n0", vec![1, 2]), ("root_n1", vec![2]), ("xmin", vec![0])] {
        for c in comps {
            m.add_constraint(Constraint::displacement(set, c, 0.0)).unwrap();
        }
    }
    m.add_load(Load::traction("xmax", [0.0, 0.0, -100.0])).unwrap();
    m
}

fn options(residual: f64, energy: f64) -> NewtonOptions {
    let mut o = NewtonOptions::new(4).factor(DirectFactor::Envelope);
    o.residual_tolerance = residual;
    o.energy_tolerance = energy;
    o
}

fn rel_diff(a: &[f64], b: &[f64]) -> (f64, usize) {
    let scale = b.iter().fold(0.0f64, |m, x| m.max(x.abs()));
    let mut worst = 0.0f64;
    let mut bits = 0;
    for (x, y) in a.iter().zip(b) {
        worst = worst.max((x - y).abs());
        if x.to_bits() != y.to_bits() {
            bits += 1;
        }
    }
    bits += a.len().abs_diff(b.len());
    (if scale > 0.0 { worst / scale } else { worst }, bits)
}

fn f64s(v: &Value) -> Vec<f64> {
    v.as_array()
        .map(|a| a.iter().map(|x| x.as_f64().unwrap_or(f64::NAN)).collect())
        .unwrap_or_default()
}

fn iterations(r: &NonlinearResult) -> Vec<usize> {
    r.steps.iter().map(|s| s.energies.len()).collect()
}

/// NT1: the comparison of ADR 0867 (`compare`), displacements, reactions, increments and the report's increments.
fn compare(c: &mut Checks, file: &NonlinearRun, lib: &NonlinearResult) {
    let (du, bu) = rel_diff(
        file.result.result.displacement_values(),
        lib.result.displacement_values(),
    );
    c.at_most("NT1 displacement", du, 1e-12);
    println!(
        "NT1 displacement components whose bits differ: {bu} of {}",
        lib.result.displacement_values().len()
    );
    let empty: &[f64] = &[];
    let (dr, br) = rel_diff(
        file.result.result.reactions().unwrap_or(empty),
        lib.result.reactions().unwrap_or(empty),
    );
    c.at_most("NT1 reactions", dr, 1e-12);
    println!("NT1 reaction components whose bits differ: {br}");
    let fs = &file.result.steps;
    let same_steps = fs.len() == lib.steps.len()
        && fs.iter().zip(&lib.steps).all(|(a, b)| {
            a.step == b.step
                && a.halvings == b.halvings
                && a.load_factor.to_bits() == b.load_factor.to_bits()
                && rel_diff(&a.residuals, &b.residuals).1 == 0
                && rel_diff(&a.energies, &b.energies).1 == 0
        });
    c.holds(
        "NT1 increments",
        same_steps,
        &format!(
            "iterations per increment: file {:?}, library {:?}",
            iterations(&file.result),
            iterations(lib)
        ),
    );
    let rep = file.report["increments"].as_array().cloned().unwrap_or_default();
    let same_report = rep.len() == lib.steps.len()
        && rep.iter().zip(&lib.steps).all(|(r, s)| {
            r["step"].as_u64() == Some(s.step as u64)
                && r["halvings"].as_u64() == Some(s.halvings as u64)
                && r["iterations"].as_u64() == Some(s.energies.len() as u64)
                && r["load_factor"].as_f64().map(f64::to_bits) == Some(s.load_factor.to_bits())
                && rel_diff(&f64s(&r["residuals"]), &s.residuals).1 == 0
                && rel_diff(&f64s(&r["energies"]), &s.energies).1 == 0
        });
    c.holds(
        "NT1 report increments",
        same_report,
        "equal to the LoadStep records",
    );
    let full = lib.steps.last().is_some_and(|s| s.load_factor == 1.0);
    c.holds("NT1 full load", full, "the last increment at load factor 1");
}

#[test]
fn nt_tolerances_told_apart() {
    let mut c = Checks(Vec::new());
    let text = std::fs::read_to_string(base_dir().join("nonlinear_tolerances.toml")).unwrap();
    // NT0: the file is accepted, and the report echoes the two tolerances as read.
    let file = SolidCase::parse_toml_in(&text, &base_dir())
        .and_then(|case| case.build())
        .and_then(run_nonlinear);
    let file = match file {
        Ok(f) => f,
        Err(d) => {
            c.holds("NT0", false, &format!("{d:?}"));
            panic!("missed: {:#?}", c.0);
        }
    };
    let solver = &file.report["solver"];
    let echoed = solver["residual_tolerance"].as_f64().map(f64::to_bits) == Some(RESIDUAL.to_bits())
        && solver["energy_tolerance"].as_f64().map(f64::to_bits) == Some(ENERGY.to_bits());
    c.holds(
        "NT0",
        echoed,
        &format!(
            "accepted; the report's residual_tolerance {}, energy_tolerance {}",
            solver["residual_tolerance"], solver["energy_tolerance"]
        ),
    );
    let model = library_model();
    // NT1: the library with the tolerances as read.
    match solve(&model, &[], &[], &options(RESIDUAL, ENERGY)) {
        Ok(lib) => compare(&mut c, &file, &lib),
        Err(e) => c.holds("NT1", false, &e.to_string()),
    }
    // NT2: the library with the two swapped; the count of iterations and the displacement bits differ from the file's.
    match solve(&model, &[], &[], &options(ENERGY, RESIDUAL)) {
        Ok(swapped) => {
            let (nf, ns) = (
                iterations(&file.result).iter().sum::<usize>(),
                iterations(&swapped).iter().sum::<usize>(),
            );
            c.holds(
                "NT2 iterations",
                nf != ns,
                &format!(
                    "file {nf} {:?}, library swapped {ns} {:?}",
                    iterations(&file.result),
                    iterations(&swapped)
                ),
            );
            let (_, bits) = rel_diff(
                file.result.result.displacement_values(),
                swapped.result.displacement_values(),
            );
            let ok = bits > 0;
            c.holds(
                "NT2 displacement components whose bits differ",
                ok,
                &format!(
                    "{bits} of {} (limit > 0)",
                    swapped.result.displacement_values().len()
                ),
            );
        }
        Err(e) => c.holds("NT2", false, &e.to_string()),
    }
    assert!(c.0.is_empty(), "missed: {:#?}", c.0);
}
