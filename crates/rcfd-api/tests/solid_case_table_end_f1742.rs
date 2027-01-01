//! F-1742 (ADR 1798), from case files: U1 and U2 a bar between fixed ends whose temperature is the last or the first entry of
//! the table of its stiffness, a quarter of a ring of 20-node cells; U3 what stays refused. The planted fault (no tolerance)
//! gives U4: some of these are refused.

mod curved_ring;

use curved_ring::{rings, Ring};
use rcfd_api::solid_case::{run_solid_case_any, CaseRun, SolidOutcome};
use rcfd_fem::recover::IntegrationPointField;
use std::path::Path;

const ALPHA: f64 = 2.0e-5;
const REFERENCE: f64 = 400.0;

/// The largest difference of the axial stress from `-E alpha dT` over it, or the refusal.
fn off(name: &str, uniform: f64, table: [f64; 3], young: f64) -> Result<f64, String> {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1742").join(name);
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("case.toml");
    let text = format!(
        "[mesh]\nsource = \"file\"\nfile = \"m.msh\"\nelement_order = \"file\"\n\
         [materials.metal]\nyoungs_modulus = 7e10\npoisson_ratio = 0.3\nexpansion = {ALPHA:?}\n\
         [constraints.low]\nset = \"bar_low\"\ncomponents = [\"z\"]\n[constraints.high]\nset = \"bar_high\"\n\
         components = [\"z\"]\n[constraints.y]\nset = \"bar_y0\"\ncomponents = [\"y\"]\n[constraints.x]\nset = \"bar_x0\"\n\
         components = [\"x\"]\n\
         [temperature]\nreference = {REFERENCE:?}\nuniform = {uniform:?}\n\
         [temperature.materials.metal]\ntemperatures = {table:?}\nyoungs_modulus = [7.5e10, 7e10, 5e10]\n"
    );
    std::fs::write(&file, &text).unwrap();
    let bar = Ring {
        name: "bar",
        radii: [0.05, 0.06],
        high: 0.02,
        cells: [1, 3, 2],
    };
    std::fs::write(dir.join("m.msh"), rings(&[bar], false)).unwrap();
    let r = match run_solid_case_any(&file, None) {
        Ok(CaseRun::Solid(r)) => r,
        Ok(_) => panic!("not a plain run"),
        Err(e) => return Err(format!("{e:?}")),
    };
    let SolidOutcome::Static { result, .. } = &r.outcome else {
        panic!("not static")
    };
    let stress = -young * ALPHA * (uniform - REFERENCE);
    let field = IntegrationPointField::from_result(&r.setup.model, result).unwrap();
    Ok(field
        .stress()
        .iter()
        .fold(0.0f64, |m, s| m.max((s[2] / stress - 1.0).abs())))
}

/// Runs 20 cases, `at` giving the table and the temperature of the part.
fn all(tag: &str, young: f64, at: impl Fn(f64) -> ([f64; 3], f64)) {
    let (mut refused, mut worst) = (Vec::new(), 0.0f64);
    for k in 0..20 {
        let (table, uniform) = at(f64::from(k) * 7.31);
        match off(&format!("{tag}{k}"), uniform, table, young) {
            Ok(x) => worst = worst.max(x),
            Err(e) => refused.push(e),
        }
    }
    println!(
        "{tag}: {} of 20 refused, worst {worst:.3e} (limit 1e-10)",
        refused.len()
    );
    assert!(refused.is_empty() && worst <= 1e-10, "{refused:?}");
}

/// U1.
#[test]
fn u1_as_hot_as_the_last_entry() {
    all("last", 5e10, |d| ([293.15, 400.0, 473.15 + d], 473.15 + d));
}

/// U2.
#[test]
fn u2_as_cold_as_the_first_entry() {
    all("first", 7.5e10, |d| ([173.15 + d, 400.0, 573.15], 173.15 + d));
}

/// U3.
#[test]
fn u3_a_little_outside_is_refused() {
    for (name, uniform) in [("hotter", 573.151), ("colder", 293.149)] {
        let e = off(name, uniform, [293.15, 400.0, 573.15], 5e10).expect_err("refused");
        println!("{name}: {e}");
        assert!(
            e.contains("path: \"temperature\"") && e.contains("outside the table [293.15"),
            "{e}"
        );
    }
}
