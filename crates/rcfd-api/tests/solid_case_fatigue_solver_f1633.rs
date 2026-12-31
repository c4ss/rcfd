//! F-1633 (ADR 1714): `[fatigue]` with a mean and an alternating case has the response of the complex solve (F), and reads
//! `[solver]` or refuses it (G).

use rcfd_api::solid_case::{run_solid_case_any, CaseRun, Part2Analysis, Part2Outcome, SolidCase};
use rcfd_fem::harmonic::HarmonicLoad;
use rcfd_fem::harmonic_direct::{DirectHarmonic, DirectHarmonicOptions};
use std::path::Path;

/// The fatigue case of the repository, with its files switched on.
fn text() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/solid_cases_si/fatigue_cantilever.toml");
    let text = std::fs::read_to_string(path).unwrap();
    assert!(!text.contains("[output]") && !text.contains("[solver]"));
    text + "\n[output]\nvtu = \"result.vtu\"\n"
}

/// The outcome's response, the report without its paths and the text of the `.vtu`.
fn run(tag: &str, text: &str) -> (Box<rcfd_api::solid_case::Part2Run>, serde_json::Value, String) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1633").join(tag);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let case = dir.join("case.toml");
    std::fs::write(&case, text).unwrap();
    let r = match run_solid_case_any(&case, Some(&dir)) {
        Ok(CaseRun::Part2(r)) => r,
        Ok(_) => panic!("{tag}: not a run of ADR 0872"),
        Err(d) => panic!("{tag}: {d:?}"),
    };
    let mut report = r.report.clone();
    report.as_object_mut().unwrap().remove("outputs");
    let vtu = std::fs::read_to_string(dir.join("result.vtu")).unwrap();
    (r, report, vtu)
}

#[test]
fn f_the_response_is_that_of_the_complex_solve() {
    let (r, _, _) = run("f", &text());
    let Some(Part2Analysis::Fatigue {
        alternating, frequency, ..
    }) = &r.setup.time_random
    else {
        panic!("not a fatigue case");
    };
    let Part2Outcome::Fatigue { response, .. } = &r.outcome else {
        panic!("not a fatigue result");
    };
    let complex = DirectHarmonic::new(alternating, &DirectHarmonicOptions::new()).unwrap();
    let load = HarmonicLoad::from_model(alternating).unwrap();
    let want = complex.response(&load, *frequency).unwrap();
    let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
    assert!(response.re.iter().any(|&v| v != 0.0));
    assert_eq!(bits(&response.re), bits(&want.re));
    assert_eq!(bits(&response.im), bits(&want.im));
}

#[test]
fn g_the_solver_key_is_read_or_refused() {
    let plain = text();
    let (_, report, vtu) = run("g-none", &plain);
    let (_, with, with_vtu) = run("g-direct", &format!("{plain}\n[solver]\nmethod = \"direct\"\n"));
    assert_eq!(with, report);
    assert!(with_vtu == vtu, "the .vtu differs");
    let cg = format!("{plain}\n[solver]\nmethod = \"cg\"\n");
    let line = cg.lines().position(|l| l == "method = \"cg\"").unwrap() + 1;
    let d = SolidCase::parse_toml_in(&cg, Path::new(".")).err().unwrap();
    println!("{d:#?}");
    assert_eq!(d.len(), 1);
    assert_eq!((d[0].path.as_str(), d[0].line), ("solver.method", Some(line)));
    assert!(d[0].message.contains("[fatigue.states]"));
    // the states read the key
    let states = cg.replace(
        "mean_loads = [\"mean\"]\nalternating_loads = [\"alternating\"]\n",
        "states = { one = [\"mean\"], two = [\"alternating\"] }\n",
    );
    assert_ne!(states, cg);
    if let Err(d) = SolidCase::parse_toml_in(&states, Path::new(".")) {
        panic!("{d:#?}");
    }
}
