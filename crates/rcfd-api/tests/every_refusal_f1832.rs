//! F-1832 (ADR 1888): a refused case names every refused setting that the case alone shows, whichever stage of the checks ends,
//! without errors that only follow from another one. Rows Q1 to Q8 of the ADR; the lines of the program are in
//! crates/rcfd-cli/tests/more_may_follow_f1832.rs.

use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::sim::Simulation;
use rcfd_api::validate_case::{page, validate, Input};
use serde_json::{json, Value};
use std::path::Path;

/// The refusals of a case as `rcfd check` gets them: of the load, else of the set-up.
fn refusals(case: &Value) -> Vec<Diagnostic> {
    match Case::from_json(case) {
        Ok(c) => Simulation::new(&c).err().unwrap_or_default(),
        Err(d) => d,
    }
}

fn keys(case: &Value) -> Vec<String> {
    let mut all: Vec<String> = refusals(case).into_iter().map(|d| d.path).collect();
    all.sort();
    all.dedup();
    all
}

/// `case` with the settings `set`.
fn with(case: &Value, set: &[(&str, Value)]) -> Value {
    let mut out = case.clone();
    for (path, v) in set {
        let at = format!("/{}", path.replace('.', "/"));
        let (table, key) = at.rsplit_once('/').unwrap();
        let mut here = &mut out;
        for name in table.split('/').skip(1) {
            if here.get(name).is_none() {
                here[name] = json!({});
            }
            here = &mut here[name];
        }
        here[key] = v.clone();
    }
    out
}

fn cavity(algorithm: &str) -> Value {
    json!({
        "mesh": {"generator": "cavity_2d", "nx": 8, "ny": 8},
        "physics": {"nu": 0.01},
        "boundaries": {
            "lid": {"velocity": "fixed", "velocity_value": [1.0, 0.0, 0.0]},
            "walls": {"velocity": "fixed"},
        },
        "solver": {"algorithm": algorithm, "convection": "upwind", "dt": 0.01, "end_time": 0.02},
    })
}

fn gas() -> Value {
    json!({
        "mesh": {"generator": "box_2d", "nx": 8, "ny": 4},
        "fluid": {"density": "ideal_gas", "mode": "low_mach"},
        "energy": {"enabled": true},
        "initial": {"temperature": 300.0, "pressure": 101325.0},
        "boundaries": {
            "xmin": {"velocity": "fixed", "velocity_value": [1.0, 0.0, 0.0], "temperature": "fixed",
                     "temperature_value": 300.0},
            "xmax": {"velocity": "zero_gradient", "pressure": "fixed", "pressure_value": 101325.0},
            "ymin": {"velocity": "fixed"},
            "ymax": {"velocity": "fixed"},
        },
        "solver": {"algorithm": "pimple", "dt": 1e-3, "end_time": 2e-3},
    })
}

const FACE_FLUX: &str = "solver.velocity_correction";

/// Q1 and Q3: all of `set` is refused together, and each of them alone.
fn all_and_each(row: &str, base: &Value, set: &[(&str, Value)]) {
    assert_eq!(keys(base), [""; 0], "{row}: the base case");
    let mut want: Vec<&str> = set.iter().map(|(k, _)| *k).collect();
    want.sort();
    let found = keys(&with(base, set));
    println!("{row}: {found:?}");
    assert_eq!(found, want, "{row}");
    for (key, value) in set {
        assert_eq!(keys(&with(base, &[(key, value.clone())])), [*key], "{row}: {key} alone");
    }
}

#[test]
fn q1_a_gas_names_all_five() {
    let set = [
        ("physics.body_force", json!([1.0, 0.0, 0.0])),
        ("solver.pseudo_mode", json!("auto")),
        (FACE_FLUX, json!("face_flux")),
        ("solver.simplec_boundary_compensation", json!(true)),
        ("solver.residual_norm", json!("speed")),
    ];
    all_and_each("Q1 gas", &gas(), &set);
}

#[test]
fn q1_keys_of_several_parts_of_the_set_up() {
    let set = [
        (FACE_FLUX, json!("face_flux")),
        ("statistics.enabled", json!(true)),
        ("solver.corrector_control", json!("adaptive")),
        ("initial.method", json!("potential")),
        ("solver.pressure_interpolation", json!("skew_corrected")),
        ("mesh.grading", json!(1.5)),
    ];
    all_and_each("Q1 coupled", &cavity("coupled"), &set);
}

#[test]
fn q2_a_moving_mesh_with_a_wrong_model() {
    let moving = with(
        &cavity("piso"),
        &[(
            "dynamic_mesh",
            json!({"enabled": true, "deformation": "rigid", "moving_patches": ["lid", "walls"],
                   "displacement_expression_x": "0.1 [m/s] * t"}),
        )],
    );
    assert_eq!(keys(&moving), [""; 0]);
    let wrong = with(&moving, &[("turbulence.model", json!("k_epsilon"))]);
    let alone = refusals(&wrong);
    let both = refusals(&with(&wrong, &[(FACE_FLUX, json!("face_flux"))]));
    println!("Q2: {both:?}");
    assert!(!alone.is_empty());
    let same = |a: &Diagnostic, b: &Diagnostic| a.path == b.path && a.message == b.message;
    assert!(alone.iter().zip(&both).all(|(a, b)| same(a, b)), "the first ones stay");
    assert_eq!(both.len(), alone.len() + 1);
    assert_eq!(both.last().unwrap().path, FACE_FLUX);
}

#[test]
fn q4_a_typing_error_stands_alone() {
    let case = with(
        &cavity("piso"),
        &[
            ("solver.velocity_corection", json!("face_flux")),
            ("solver.residual_norm", json!("speed")),
        ],
    );
    assert_eq!(keys(&case), ["solver.velocity_corection"]);
}

#[test]
fn q5_what_only_follows_is_not_said() {
    let limits = json!({"enabled": true});
    let case = with(
        &gas(),
        &[("energy.enabled", json!(false)), ("limits.temperature", limits)],
    );
    assert_eq!(keys(&case), ["energy.enabled"]);
    // the adaptive correctors need a run in time, which the refused solver.algorithm is about
    let steady = with(&cavity("simplec"), &[("solver.corrector_control", json!("adaptive"))]);
    assert_eq!(keys(&steady), ["solver.corrector_control"]);
    let melting = json!({"enabled": true, "solidus": 300.0, "liquidus": 301.0, "latent_heat": 1e5});
    let found = keys(&with(&steady, &[("phase_change", melting)]));
    println!("Q5: {found:?}");
    assert!(found.contains(&"solver.algorithm".to_string()), "{found:?}");
    assert!(!found.contains(&"solver.corrector_control".to_string()), "{found:?}");
}

/// Q6: key and words of the single refusals, recorded with the program of main at b671304be.
#[test]
fn q6_a_single_refusal_is_as_before() {
    let rows: Vec<Value> = serde_json::from_str(include_str!("data/single_refusals_f1832.json")).unwrap();
    assert_eq!(rows.len(), 24);
    for r in &rows {
        let found: Vec<[String; 2]> = refusals(&r["case"]).into_iter().map(|d| [d.path, d.message]).collect();
        assert_eq!(json!(found), json!([[r["key"], r["message"]]]), "{}", r["name"]);
    }
}

#[test]
fn q7_a_missing_mesh_file_hides_nothing() {
    let case = with(
        &cavity("piso"),
        &[
            ("mesh", json!({"source": "file", "file": "no_such_file_f1832.msh"})),
            (FACE_FLUX, json!("face_flux")),
        ],
    );
    assert_eq!(keys(&case), ["mesh.file", FACE_FLUX]);
}

/// Q8, the part of `validate_case`.
#[test]
fn q8_validate_case_says_that_more_may_follow() {
    let reply = |case: &Value| {
        let text = case.to_string();
        let report = validate(&Input {
            text: &text,
            is_json: true,
            solid: false,
            base_dir: Path::new("."),
            root: Path::new("."),
            confine: &|_, _| Ok(()),
        });
        page(&report, "c.json", 0, 1, 40_000)
    };
    let good = reply(&gas());
    assert!(good.get("more_may_follow").is_none(), "{}", good["diagnostics"]);
    let bad = reply(&with(
        &gas(),
        &[
            ("physics.body_force", json!([1.0, 0.0, 0.0])),
            ("solver.residual_norm", json!("speed")),
        ],
    ));
    assert_eq!(bad["more_may_follow"], true);
    let codes: Vec<(&str, &str)> = bad["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| (d["code"].as_str().unwrap(), d["path"].as_str().unwrap()))
        .collect();
    println!("Q8: {codes:?}");
    assert!(codes.contains(&("VC101", "physics.body_force")));
    assert!(codes.contains(&("VC120", "solver.residual_norm")));
}
