//! F-1686 (ADR 1770): a run that ends on a squeezed moving mesh names the cell, the wall and the way out, and warns before.
//! M1 the guard of ADR 1662 keeps its message with the variable-density solver; M2, M3, M5 a flow that breaks down on a
//! squeezed mesh and on a sound one; M4 the one warning.

use rcfd_api::case::Case;
use rcfd_api::runctl::{self, RunOptions, RunOutcome};
use rcfd_api::sim::Simulation;
use serde_json::Value;
use std::sync::Mutex;

/// Runs the case; its end and its warnings of a squeezed cell.
fn run(text: &str) -> (RunOutcome, Vec<Value>) {
    let case = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}"));
    let sim = Mutex::new(Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}")));
    let mut warnings = Vec::new();
    let out = runctl::drive(&sim, &RunOptions::default(), &|| false, &mut |e| {
        if e["event"] == "warning" && e["kind"] == "squeezed_cell" {
            warnings.push(e.clone());
        }
    });
    println!("{} after {}: {}\n  {warnings:?}", out.state, out.iterations, out.reason);
    (out, warnings)
}

fn has(text: &str, parts: &[&str]) {
    for p in parts {
        assert!(text.contains(p), "'{p}' is not in: {text}");
    }
}

/// Gas in a closed box of length 0.1 whose ends go in, to `left` of the length at the end time.
fn gas(left: f64) -> String {
    let sides = ["ymin", "ymax", "zmin", "zmax"]
        .map(|n| format!("[boundaries.{n}]\nvelocity = \"symmetry\"\n"))
        .concat();
    let way = 0.05 * (1.0 - left);
    format!(
        r#"[mesh]
generator = "box_3d"
nx = 12
ny = 3
nz = 3
lx = 0.1
ly = 0.03
lz = 0.03
[fluid]
density = "ideal_gas"
gas_constant = 287.0
gamma = 1.4
mode = "compressible"
reference_pressure = 1e5
inner_iterations = 30
[energy]
enabled = true
[initial]
temperature = 300.0
pressure = 1e5
{sides}[boundaries.xmin]
velocity = "fixed"
[boundaries.xmax]
velocity = "fixed"
[solver]
algorithm = "pimple"
time_scheme = "euler"
dt = 1e-3
end_time = 0.02
[dynamic_mesh]
enabled = true
deformation = "smoothing"
[dynamic_mesh.wall_motions.left]
patches = ["xmin"]
displacement_expression_x = "{way:?} [m] * t / 0.02 [s]"
[dynamic_mesh.wall_motions.right]
patches = ["xmax"]
displacement_expression_x = "-{way:?} [m] * t / 0.02 [s]"
"#
    )
}

#[test]
fn m1_the_guard_keeps_its_message() {
    // 0.95 of the length per 19 steps: the mesh of step 20 would be at 0
    let (out, warnings) = run(&gas(0.0));
    assert_eq!(out.exit_code, 6);
    has(
        &out.reason,
        &[
            "dynamic_mesh: step 20,",
            "next to the moving wall 'x",
            "of its first size (the limit is 0.01)",
            "\"inverse_distance\" with dynamic_mesh.smoothing.exponent = 1.0, or \"inverse_volume\"",
        ],
    );
    assert!(!out.reason.contains("residuals are not finite"), "{}", out.reason);
    assert_eq!(warnings.len(), 1);
}

/// A box of liquid whose end `xmax` goes to `left` of the length in the first half of the run, and a scalar that overflows
/// at 0.8 of it. `single`: the motion in the form without a table.
fn liquid(left: f64, single: bool, smoothing: &str) -> String {
    let table = if single {
        "moving_patches = [\"xmax\"]"
    } else {
        "[dynamic_mesh.wall_motions.end]\npatches = [\"xmax\"]"
    };
    let way = 1.0 - left;
    format!(
        r#"[mesh]
generator = "box_2d"
nx = 10
ny = 6
lx = 1.0
ly = 0.6
[physics]
nu = 0.01
[scalars.s]
equation = "algebraic"
expression = "exp(1e4 * (t / 1 [s] - 0.75))"
[boundaries.xmin]
pressure = "fixed"
[boundaries.xmax]
velocity = "fixed"
[boundaries.ymin]
velocity = "symmetry"
[boundaries.ymax]
velocity = "symmetry"
[solver]
algorithm = "piso"
convection = "upwind"
dt = 0.05
end_time = 1.0
[dynamic_mesh]
enabled = true
deformation = "smoothing"
{table}
displacement_expression_x = "-{way:?} [m] * min(t / 0.5 [s], 1)"
{smoothing}"#
    )
}

#[test]
fn m2_a_breakdown_on_a_squeezed_mesh_names_the_cell() {
    for single in [false, true] {
        let (out, _) = run(&liquid(0.15, single, ""));
        assert_eq!((out.state, out.exit_code), ("diverged", 6));
        has(
            &out.reason,
            &[
                "scalar s is not finite",
                "the moving mesh is squeezed",
                "next to the moving wall 'xmax'",
                "is down to 1.500e-1 of its first size",
                "\"inverse_distance\" with dynamic_mesh.smoothing.exponent = 1.0, or \"inverse_volume\"",
            ],
        );
    }
}

#[test]
fn m3_a_breakdown_on_a_sound_mesh_does_not_speak_of_it() {
    let (out, warnings) = run(&liquid(1.0, false, ""));
    assert_eq!((out.state, out.exit_code), ("diverged", 6));
    has(&out.reason, &["scalar s is not finite"]);
    assert!(!out.reason.contains("mesh"), "{}", out.reason);
    assert!(warnings.is_empty());
}

#[test]
fn m4_one_warning_at_the_first_step_below_the_level() {
    for single in [false, true] {
        // 0.085 of the length per step: 0.235 after nine steps, 0.15 after ten
        let (_, warnings) = run(&liquid(0.15, single, ""));
        assert_eq!(warnings.len(), 1);
        let w = &warnings[0];
        assert!((w["time"].as_f64().unwrap() - 0.5).abs() < 1e-9, "{w}");
        assert!((w["ratio"].as_f64().unwrap() - 0.15).abs() < 1e-6, "{w}");
        assert_eq!(w["wall"], "xmax");
        has(
            w["message"].as_str().unwrap(),
            &["next to the moving wall 'xmax'", "said once"],
        );
        let (_, warnings) = run(&liquid(0.3, single, ""));
        assert!(warnings.is_empty());
    }
}

#[test]
fn m5_the_way_out_does_not_name_what_is_in_use() {
    let smoothing = "[dynamic_mesh.smoothing]\nmethod = \"inverse_distance\"\nexponent = 1.0\n";
    let (out, _) = run(&liquid(0.1, false, smoothing));
    has(
        &out.reason,
        &["the moving mesh is squeezed", "Let the walls move less far"],
    );
    assert!(!out.reason.contains("inverse_"), "{}", out.reason);
}
