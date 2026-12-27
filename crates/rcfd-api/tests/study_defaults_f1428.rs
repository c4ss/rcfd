//! F-1428 (ADR 1565, addendum 2): the results stored in a design study are not used on after a change of a numerical default. A
//! case that writes `residual_norm` has the same text before and after the wall pressure of `simplec` came on by default, since the
//! text leaves `simplec_wall_compensation` out; its flow is another one.

use rcfd_api::case::Case;
use rcfd_api::service::{Service, ServiceConfig};
use rcfd_api::study::fingerprint;
use serde_json::{json, Value};
use std::path::PathBuf;

/// A closed box, its fluid pushed down, as a program saves it: with the norm written out.
const CLOSED: &str = "[mesh]\ngenerator = \"box_2d\"\nnx = 8\nny = 8\nlx = 1.0\nly = 1.0\n[physics]\nrho = 1.0\nnu = 0.01\nbody_force = [0.0, -1.0, 0.0]\n\
    [boundaries.xmin]\nvelocity = \"fixed\"\n[boundaries.xmax]\nvelocity = \"fixed\"\n[boundaries.ymin]\nvelocity = \"fixed\"\n\
    [boundaries.ymax]\nvelocity = \"fixed\"\n[reports.speed]\ntype = \"maximum\"\nfield = \"speed\"\n[solver]\nalgorithm = \"simplec\"\n\
    convection = \"upwind\"\nresidual_norm = \"reference\"\nmax_iterations = 20\n";

/// The fingerprint as versions before 2026-12-26 worked it out: the text alone.
fn of_the_text(case: &Case) -> String {
    let mut j = case.tree.to_json();
    j.as_object_mut().unwrap().remove("study");
    let text = j.to_string();
    assert!(!text.contains("simplec_wall_compensation"), "{text}");
    format!("{:016x}", rcfd_core::hash::fnv64(text.as_bytes()))
}

#[test]
fn a_study_of_an_earlier_version_is_not_continued_under_another_default() {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("f1428_study");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("box.toml"), CLOSED).unwrap();
    let svc = Service::new(ServiceConfig {
        root: Some(root.clone()),
        ..Default::default()
    });
    svc.call(
        "design.create_study",
        &json!({"dir": "s", "base": "box.toml", "name": "s", "method": {"type": "factorial", "levels": [2]},
            "parameters": [{"name": "nu", "lo": 0.01, "hi": 0.02, "path": "physics.nu"}],
            "objectives": [{"metric": "speed", "sense": "min"}]}),
    )
    .unwrap();
    // control: the study of this version goes on
    svc.call("design.run_study", &json!({"dir": "s"})).unwrap();

    let case = Case::parse_toml(CLOSED).unwrap();
    let file = root.join("s/study.json");
    let mut v: Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
    assert_eq!(v["base"]["fingerprint"], json!(fingerprint(&case)));
    v["base"]["fingerprint"] = json!(of_the_text(&case));
    std::fs::write(&file, v.to_string()).unwrap();
    let e = svc
        .call("design.run_study", &json!({"dir": "s"}))
        .expect_err("the results of another default were used on");
    println!("{}", e.message);
    assert!(e.message.contains("a default of the solver changed"), "{}", e.message);
    // `rcfd study --resume` compares the same fingerprint, row by row
    assert_ne!(fingerprint(&case), of_the_text(&case));
}
