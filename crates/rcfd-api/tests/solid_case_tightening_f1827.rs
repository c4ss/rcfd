//! F-1827 (ADR 1883 amendment 3), L and M: the file of a cycle has the numbers of the tightening of its preloads, and a file
//! with other ones is refused.

#[path = "f1643/cases.rs"]
mod cases;

use rcfd_api::solid_case::{run_solid_case_any, with_checkpoint, CaseRun, Checkpoint, Part2Outcome, Part2Run};
use rcfd_fem::contact::keep::cycle::Cycle;
use std::path::{Path, PathBuf};

/// Two bolted blocks with friction, pulled and let go in turn.
fn joint(passes: usize) -> String {
    let solver = format!(
        "condense = \"on\"\nstate_path = \"cycle\"\ncycle = [\"loaded\", \"rest\"]\nmax_passes = {passes}\n\
         repeat_tolerance = 1.0e-300\n"
    );
    let text = cases::case("J", cases::cells("1"), &solver);
    assert!(text.contains("interference = 1e-7\n"));
    text.replace("interference = 1e-7\n", "interference = 1e-7\nfriction = 0.15\n")
        + "\n[fatigue]\nfrequency = 1.0\nfatigue_strength = 9.0e8\nfatigue_exponent = -0.09\nmean_stress = \"none\"\n\n\
           [fatigue.states]\nloaded = [\"push\"]\nrest = []\n"
}

/// The run to the pass `passes`, from the file `from` if there is one, and its folder; the message where it is refused.
fn run(tag: &str, passes: usize, from: Option<&Path>) -> Result<(Box<Part2Run>, PathBuf), String> {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("f1827_tightening")
        .join(tag);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("case.toml"), joint(passes)).unwrap();
    let keep = Checkpoint {
        from: from.map(Path::to_path_buf),
        ..Checkpoint::default()
    };
    match with_checkpoint(&keep, || run_solid_case_any(dir.join("case.toml"), None)).and_then(|r| r) {
        Ok(CaseRun::Part2(r)) => Ok((r, dir)),
        Ok(_) => panic!("{tag}: no result of [fatigue.states]"),
        Err(d) => Err(d.iter().map(|d| format!("{}: {} ", d.path, d.message)).collect()),
    }
}

/// The bits of the displacements and the stress of every state.
fn bits(r: &Part2Run) -> Vec<u64> {
    let Part2Outcome::FatigueStates { states, .. } = &r.outcome else {
        panic!("not states")
    };
    let all = states
        .iter()
        .flat_map(|s| s.displacement.iter().chain(s.stress.iter().flatten()));
    all.map(|v| v.to_bits()).collect()
}

#[test]
fn l_m_the_numbers_of_the_tightening() {
    let (three, dir) = run("three", 3, None).unwrap();
    let file = dir.join("restart.rcfd");
    let state = Cycle::read(&std::fs::read(&file).unwrap()).unwrap();
    let kept = state.tightened.as_ref().expect("L: the file has the tightening");
    println!("L {kept:?}");
    // L
    let told = three.report["states"][0]["preloads"].as_object().unwrap();
    let of = |key: &str| -> Vec<u64> { told.values().map(|p| p[key].as_f64().unwrap().to_bits()).collect() };
    let in_file = |k: usize| -> Vec<u64> { kept.sections.iter().map(|s| s[k].to_bits()).collect() };
    assert!(!told.is_empty() && !kept.steps.is_empty());
    let sorted = |mut v: Vec<u64>| {
        v.sort_unstable();
        v
    };
    assert_eq!(sorted(in_file(0)), sorted(of("shortening")));
    assert_eq!(sorted(in_file(1)), sorted(of("preload")));
    // M
    let whole = bits(&run("five", 5, None).unwrap().0);
    for k in [0, 1] {
        for (share, goes_on) in [(1e-5, false), (1e-8, true)] {
            let mut other = state.clone();
            let sections = &mut other.tightened.as_mut().unwrap().sections;
            let most = (0..sections.len())
                .max_by(|a, b| sections[*a][k].abs().total_cmp(&sections[*b][k].abs()))
                .unwrap();
            sections[most][k] *= 1.0 + share;
            let changed = dir.join("changed.rcfd");
            std::fs::write(&changed, other.bytes()).unwrap();
            match run("from_changed", 5, Some(&changed)) {
                Ok((r, _)) => assert!(goes_on && bits(&r) == whole, "M: number {k} by {share}"),
                Err(why) => {
                    println!("M number {k} by {share:e}: {why}");
                    assert!(!goes_on && why.contains("its tightening of the preloads"), "M: {why}");
                }
            }
        }
    }
}
