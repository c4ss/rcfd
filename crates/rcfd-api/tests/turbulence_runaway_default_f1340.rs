//! F-1340 (ADR 1534, amendment 3): a run whose turbulence quantities run away ends by default, and `stop_on_runaway = false` lets it
//! go on as before. Rows E2 to E4, with the limits registered there before this file existed, and E7 of amendment 4; E1 is in
//! `turbulence_range_f1340.rs`. The annulus of ADR 1415 runs away at step 23 with `linear_upwind` for the turbulence.

use rcfd_api::case::Case;
use rcfd_api::design::case_eval::{run_case, RunLimits};
use rcfd_api::init::coarse_case;
use rcfd_api::runctl::{self, exit, RunOptions, RunOutcome};
use rcfd_api::sim::Simulation;
use rcfd_api::{chain, study};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::Mutex;

const KEY: &str = "turbulence.stop_on_runaway";
const OFF: &str = "stop_on_runaway = false\n";

/// The annulus that says `false`, and the same without the key.
fn annulus() -> (String, String) {
    let off = include_str!("turbulence_runaway_said_f1340/annulus.in").replace("@SCHEME@", "linear_upwind");
    assert_eq!(off.matches(OFF).count(), 1);
    let unsaid = off.replace(OFF, "");
    (off, unsaid)
}

fn case(text: &str) -> Case {
    Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

fn drive(text: &str) -> (RunOutcome, Vec<Value>) {
    let s = Mutex::new(Simulation::new(&case(text)).unwrap_or_else(|e| panic!("{e:?}")));
    let mut events = Vec::new();
    let out = runctl::drive(&s, &RunOptions::default(), &|| false, &mut |e| events.push(e.clone()));
    (out, events)
}

fn scratch(name: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("f1340_default")
        .join(name);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn e2_switched_off_the_run_goes_on_and_says_it_once() {
    let (out, events) = drive(&annulus().0);
    println!("E2 {} {} after {}", out.state, out.exit_code, out.iterations);
    assert_eq!((out.state, out.exit_code, out.iterations), ("finished", exit::OK, 30));
    let w: Vec<_> = events.iter().filter(|e| e["kind"] == "turbulence_range").collect();
    assert_eq!(w.len(), 1);
    assert_eq!((&w[0]["event"], &w[0]["step"]), (&json!("warning"), &json!(23)));
    assert!(
        out.reason.ends_with(w[0]["message"].as_str().unwrap()),
        "{}",
        out.reason
    );
}

#[test]
fn e3_a_study_a_design_point_and_a_chain_stop_there() {
    let text = annulus().1;
    let more = "[reports.k]\ntype = \"volume_average\"\nfield = \"k\"\n[study]\noutputs = [\"k\"]\n\
         [study.parameters.scheme]\npath = \"turbulence.convection\"\nstrings = [\"linear_upwind\", \"tvd_van_leer\"]\n";
    let opts = study::StudyOptions {
        out_dir: scratch("study"),
        no_fields: true,
        ..Default::default()
    };
    let out = study::run_study(&case(&(text.clone() + more)), &opts, &mut |_| {}).unwrap();
    let rows: Vec<_> = out.rows.iter().map(|r| (r.status.to_string(), r.exit_code)).collect();
    println!("E3 study {} {rows:?}", out.exit_code);
    assert_eq!((out.exit_code, out.failed), (exit::DIVERGED, 1));
    assert_eq!(rows, [("failed".into(), exit::DIVERGED), ("ok".into(), exit::OK)]);
    assert!(out.rows[0].message.contains("omega has run away: "));

    let point = run_case(&case(&text), None, &RunLimits::default());
    println!("E3 design point {} {}", point.state, point.status().name());
    assert_eq!((point.state.as_str(), point.status().name()), ("diverged", "diverged"));

    let stages = "[chain]\nsequence = [\"a\", \"b\"]\n[chain.stages.a]\nallow_unconverged = true\n[chain.stages.b]\nrestart = \"none\"\n\
         set = [\"turbulence.convection=\\\"upwind\\\"\"]\n";
    let out = chain::run_chain(
        &case(&(text + stages)),
        &RunOptions::default(),
        &scratch("chain"),
        &|| false,
        &mut |_| {},
    );
    println!("E3 chain {} after {} stages", out.exit_code, out.stages.len());
    assert_eq!((out.exit_code, out.stages.len()), (exit::DIVERGED, 1));
}

#[test]
fn e4_only_false_is_in_the_text_and_in_the_hash() {
    let (off, unsaid) = annulus();
    let on = off.replace(OFF, "stop_on_runaway = true\n");
    let (off, unsaid, on) = (case(&off), case(&unsaid), case(&on));
    assert_eq!(unsaid.tree.get(KEY).unwrap(), json!(true));
    assert!(!unsaid.to_toml().contains("stop_on_runaway"));
    assert_eq!(unsaid.tree.content_hash(), on.tree.content_hash());
    assert_ne!(unsaid.tree.content_hash(), off.tree.content_hash());
    let read = case(&off.to_toml());
    assert_eq!(read.tree.get(KEY).unwrap(), json!(false));
    assert_eq!(read.tree.content_hash(), off.tree.content_hash());
}

/// A duct that asks for a coarse pre-solve, with the lines `turbulence` in `[turbulence]`.
fn duct(turbulence: &str) -> Case {
    let inlet = if turbulence.contains("k_") || turbulence.contains("spalart") {
        "turbulence_spec = \"intensity_length\"\nturbulence_intensity = 0.05\nturbulence_length = 0.007\n"
    } else {
        ""
    };
    case(&format!(
        r#"[mesh]
generator = "channel_2d"
nx = 40
ny = 16
lx = 2.0
ly = 0.1
depth = 0.1
[physics]
nu = 1.5e-5
[initial]
method = "coarse"
coarse_factor = 2
coarse_iterations = 5
velocity = [10.0, 0.0, 0.0]
[boundaries.inlet]
velocity = "fixed"
velocity_value = [10.0, 0.0, 0.0]
{inlet}[boundaries.outlet]
velocity = "zero_gradient"
pressure = "fixed"
[boundaries.walls]
velocity = "fixed"
[solver]
algorithm = "simplec"
max_iterations = 5
[turbulence]
{turbulence}"#
    ))
}

/// ADR 1425 D6 under the new default: the pre-solve of a model with transport equations ignores the stop, whether the case says
/// `true`, `false` or nothing. Where the key does nothing the pre-solve leaves it as it is.
#[test]
fn e7_a_coarse_pre_solve_ignores_the_stop_where_it_can_act() {
    let coarse = |t: &str| coarse_case(&duct(t)).unwrap_or_else(|e| panic!("{e:?}"));
    for model in ["k_epsilon", "k_omega_sst", "k_omega_wilcox", "spalart_allmaras"] {
        let model = format!("model = \"{model}\"\n");
        let said = ["", "stop_on_runaway = true\n", OFF].map(|key| coarse(&format!("{model}{key}")));
        for c in &said {
            assert_eq!(c.tree.get("mesh.nx").unwrap(), json!(20));
            assert_eq!(c.tree.get(KEY).unwrap(), json!(false), "{model}");
            assert_eq!(c.tree.content_hash(), said[0].tree.content_hash(), "{model}");
        }
    }
    for model in ["", "model = \"mixing_length\"\nlength_scale = 0.1\n"] {
        let c = coarse(model);
        assert_eq!(c.tree.get("mesh.nx").unwrap(), json!(20));
        assert_eq!(c.tree.get(KEY).unwrap(), json!(true), "{model}");
        assert!(!c.to_toml().contains("stop_on_runaway"), "{model}");
    }
}
