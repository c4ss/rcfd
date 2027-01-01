//! F-1780 (ADR 1836), the case file: G6, `friction_passes` is refused where nothing has friction; the default written out has
//! the bits of a case without the key; `"loose"` reaches the solve.

use rcfd_api::solid_case::{run_solid_case_any, CaseRun, SolidRun};
use rcfd_fem::contact::condense::take_work;
use std::path::Path;

fn attempt(name: &str, friction: &str, solver: &str) -> Result<Box<SolidRun>, String> {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1780").join(name);
    std::fs::create_dir_all(&dir).unwrap();
    let text = format!(
        "[bodies.block]\nlengths = [2.0, 2.0, 1.0]\ndivisions = [4, 4, 2]\n\
         [bodies.floor]\norigin = [-1.0, -1.0, -1.0]\nlengths = [4.0, 4.0, 1.0]\ndivisions = [5, 5, 1]\n\
         [materials.all]\nelement_set = \"all\"\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\n\
         [constraints.floor]\nset = \"floor.zmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\
         [constraints.move]\nset = \"block.zmax\"\ncomponents = [\"x\"]\nvalue = 3.0e-6\n\
         [constraints.side]\nset = \"block.zmax\"\ncomponents = [\"y\"]\n\
         [loads.press]\nkind = \"pressure\"\nset = \"block.zmax\"\npressure = 1.0e6\n\
         [contacts.seat]\nsurfaces = [\"block.zmin\", \"floor.zmax\"]\n{friction}\n\
         [contact_solver]\nsteps = 3\nstages = [[\"press\"], [\"press\", \"move\"]]\n{solver}\n"
    );
    let file = dir.join("case.toml");
    std::fs::write(&file, text).unwrap();
    match run_solid_case_any(&file, None) {
        Ok(CaseRun::Solid(r)) => Ok(r),
        Ok(_) => panic!("not a plain run"),
        Err(d) => Err(format!("{d:?}")),
    }
}

#[test]
fn g6_the_key_needs_friction_and_its_default_changes_nothing() {
    let refused = attempt("none", "", "friction_passes = \"loose\"")
        .err()
        .expect("refused");
    println!("G6 {refused}");
    assert!(refused.contains("contact_solver.friction_passes"), "G6: {refused}");

    let run = |name: &str, solver: &str| {
        take_work();
        let r = attempt(name, "friction = 0.3", solver).unwrap();
        (r, take_work().sparse_factors)
    };
    let (without, a) = run("without", "");
    let (tight, b) = run("tight", "friction_passes = \"tight\"");
    let (loose, c) = run("loose", "friction_passes = \"loose\"");
    println!("G6 factorisations: no key {a}, tight {b}, loose {c}");
    assert_eq!(a, b);
    assert_eq!(without.report["contacts"], tight.report["contacts"]);
    assert!(c < b, "G6: loose {c}, tight {b}");
    let force = |r: &SolidRun| r.report["contacts"]["seat"]["normal_force"].as_f64().unwrap();
    assert!((force(&loose) / force(&tight) - 1.0).abs() <= 1e-6);
}
