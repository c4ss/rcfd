//! F-1570, ADR 1670 amendments 3 and 4: `solver.linear_upwind_gradient` from a case file. K7 it reaches the momentum of every
//! served algorithm, the turbulence model and the temperature; K8 its refusals and the set-up rule SV320. Every case text is a
//! `format!` template, so `rules_w19c` E2 does not evaluate it.

#[path = "../../rcfd-fv/tests/tetrahedra_box/mod.rs"]
mod tetrahedra_box;

use rcfd_api::case::Case;
use rcfd_api::rules::dynamic_setup_diagnostics;
use rcfd_api::sim::Simulation;
use serde_json::json;
use std::path::PathBuf;

/// The box of tetrahedra on disk, removed at the end of the test.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("rcfd_f1570_{name}_{}", std::process::id()));
        rcfd_io::openfoam::write_dir(&tetrahedra_box::tetrahedra(4), &dir).unwrap();
        Folder(dir)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const WIDE: &str = "linear_upwind_gradient = \"point_neighbours\"";

/// Flow from `xmin` to `xmax`, no slip on `ymin`, other sides symmetry; `walls` = false: free of any wall. With a turbulence model
/// the inlet gets its intensity and length.
fn case(f: &Folder, solver: &str, tables: &str, walls: bool) -> String {
    let speed = if walls { "[0.0, 0.0, 0.0]" } else { "[1.0, 0.0, 0.0]" };
    let inlet = if tables.contains("[turbulence]") {
        "turbulence_intensity = 0.05\nturbulence_length = 0.1\n"
    } else {
        ""
    };
    let sides: String = ["ymax", "zmin", "zmax"]
        .iter()
        .map(|s| format!("[boundaries.{s}]\nvelocity = \"symmetry\"\n"))
        .collect();
    format!(
        "[mesh]\nsource = \"file\"\nfile = {:?}\n[physics]\nnu = 0.01\n[initial]\nvelocity = [1.0, 0.0, 0.0]\n\
         [boundaries.xmin]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n{inlet}\
         [boundaries.xmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n\
         [boundaries.ymin]\nvelocity = \"fixed\"\nvelocity_value = {speed}\n{sides}\
         [solver]\nmax_iterations = 100\ndt = 0.02\nend_time = 1.0\n{solver}\n{tables}\n",
        f.0.to_string_lossy()
    )
}

fn sim(text: &str) -> Simulation {
    let case = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

/// The largest change of `field` by the key after `steps` steps of the flow over a wall, against the size of the field.
fn change(f: &Folder, solver: &str, tables: &str, steps: usize, field: &str) -> f64 {
    let run = |key: &str| {
        let mut s = sim(&case(f, &format!("{solver}\n{key}"), tables, true));
        assert_eq!(s.geom.point_fit.is_some(), !key.is_empty());
        for _ in 0..steps {
            s.step();
            assert!(s.failure().is_none(), "{solver}: {:?}", s.failure());
        }
        s.field(field).unwrap()
    };
    let (a, b) = (run(""), run(WIDE));
    let size = a.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    let d = a.iter().zip(&b).fold(0.0f64, |m, (x, y)| m.max((x - y).abs()));
    println!("{solver:?} {field}: {:.2e}", d / size);
    d / size
}

#[test]
fn k7_the_key_reaches_every_served_equation() {
    let f = Folder::new("k7");
    for solver in [
        "algorithm = \"simplec\"",
        "algorithm = \"simple\"\nalpha_p = 0.3",
        "algorithm = \"simplec\"\nlinear_upwind_limiter = \"barth_jespersen\"",
        "algorithm = \"coupled\"",
        "algorithm = \"piso\"",
        "algorithm = \"pimple\"",
        "algorithm = \"piso\"\ntime_advance = \"fractional_step\"",
    ] {
        assert!(change(&f, solver, "", 5, "ux") > 1e-5, "{solver}");
    }
    // momentum with upwind: only the turbulence model takes the gradient; omega runs away here from the second step on, with the
    // old gradient too (F-1617)
    let model = |name: &str| format!("[turbulence]\nmodel = \"{name}\"\nconvection = \"linear_upwind\"");
    let upwind = "algorithm = \"simplec\"\nconvection = \"upwind\"";
    assert!(change(&f, upwind, &model("k_epsilon"), 5, "k") > 1e-6);
    assert!(change(&f, upwind, &model("k_omega_sst"), 1, "omega") > 1e-6);
    // an even flow: only the temperature has a slope
    let text = |key: &str| {
        let mut lines = case(
            &f,
            &format!("algorithm = \"simplec\"\n{key}"),
            "[energy]\nenabled = true",
            false,
        );
        for (patch, t) in [("xmin", 300.0), ("ymin", 400.0)] {
            let head = format!("[boundaries.{patch}]\n");
            lines = lines.replace(
                &head,
                &format!("{head}temperature = \"fixed\"\ntemperature_value = {t:?}\n"),
            );
        }
        lines
    };
    let run = |key: &str| {
        let mut s = sim(&text(key));
        for _ in 0..5 {
            s.step();
        }
        (s.field("T").unwrap(), s.field("ux").unwrap())
    };
    let ((t0, u0), (t1, u1)) = (run(""), run(WIDE));
    let far = |a: &[f64], b: &[f64]| a.iter().zip(b).fold(0.0f64, |m, (x, y)| m.max((x - y).abs()));
    assert!(far(&u0, &u1) < 1e-9, "the flow is even: {:e}", far(&u0, &u1));
    assert!(far(&t0, &t1) > 1e-3, "{:e}", far(&t0, &t1));
}

#[test]
fn k8_refusals() {
    let f = Folder::new("k8");
    for (solver, tables, why) in [
        (
            "algorithm = \"compressible\"",
            "",
            "is not available with solver.algorithm = \"compressible\"",
        ),
        (
            "algorithm = \"simplec\"\nconvection = \"upwind\"",
            "",
            "changes nothing without solver.convection or turbulence.convection = \"linear_upwind\"",
        ),
        (
            "algorithm = \"piso\"\nperiodic_scheme = \"internal\"",
            "",
            "is not available with solver.periodic_scheme = \"internal\"",
        ),
        (
            "algorithm = \"piso\"",
            "[multiphase]\nenabled = true",
            "is not available with VOF (multiphase.enabled)",
        ),
    ] {
        let text = case(&f, &format!("{solver}\n{WIDE}"), tables, true);
        let errors = Case::parse_toml(&text).map_or_else(
            |e| e,
            |c| Simulation::new(&c).map_or_else(|e| e, |_| panic!("not refused: {solver}")),
        );
        let expected = format!("point_neighbours {why} (ADR 1670)");
        let at_key = errors.iter().find(|d| d.path == "solver.linear_upwind_gradient");
        assert_eq!(
            at_key.map(|d| d.message.as_str()),
            Some(expected.as_str()),
            "{errors:?}"
        );
    }
}

#[test]
fn k8_the_warning_names_the_key() {
    let f = Folder::new("sv320");
    let found = |text: &str| {
        let d = dynamic_setup_diagnostics(&sim(text));
        d.into_iter().find(|d| d.id == "SV320").map(|d| d.to_json())
    };
    let simplec = "algorithm = \"simplec\"";
    let d = found(&case(&f, simplec, "", true)).expect("a mesh of tetrahedra");
    assert_eq!(d["severity"], "warning");
    assert_eq!(
        d["fix"],
        json!({"path": "solver.linear_upwind_gradient", "value": "point_neighbours"})
    );
    let message = d["message"].as_str().unwrap();
    assert!(message.starts_with("100 % of the cells are tetrahedra"), "{message}");
    assert!(found(&case(&f, &format!("{simplec}\n{WIDE}"), "", true)).is_none());
    assert!(found(&case(&f, &format!("{simplec}\nconvection = \"upwind\""), "", true)).is_none());
    let bricks = format!(
        "[mesh]\ngenerator = \"{}\"\nnx = 8\nny = 8\n[physics]\nnu = 0.01\n[boundaries.lid]\nvelocity = \"fixed\"\n\
         velocity_value = [1.0, 0.0, 0.0]\n[boundaries.walls]\nvelocity = \"fixed\"\n[solver]\n{simplec}\n",
        "cavity_2d"
    );
    assert!(found(&bricks).is_none());
}

/// ADR 1670 amendment 5: SV320 ends with what the limiter still does, and what leaving it out can cost.
#[test]
fn sv320_says_what_the_limiter_costs() {
    let f = Folder::new("sv320_limiter");
    let diagnostics = dynamic_setup_diagnostics(&sim(&case(&f, "algorithm = \"simplec\"", "", true)));
    let d = diagnostics.into_iter().find(|d| d.id == "SV320").unwrap().to_json();
    let message = d["message"].as_str().unwrap();
    assert!(
        message.ends_with(
            "With solver.linear_upwind_limiter = \"barth_jespersen\" the residuals can still stop near 1e-4; \"none\" lets them \
             fall further, but the speed can overshoot at corners, so check its largest value"
        ),
        "{message}"
    );
}
