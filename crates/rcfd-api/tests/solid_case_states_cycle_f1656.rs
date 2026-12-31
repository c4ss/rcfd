//! F-1656 (ADR 1737) with friction: a bar on a floor, pulled in one state and free in the other, with each state on its own
//! and as a cycle, against the closed form (D) and against the same loads as stages (E); a cycle that does not repeat (G),
//! the lines and the estimate (H, I). Every value is printed.

use rcfd_api::solid_case::{
    cost::Cost, run_solid_case_any, watching, CaseRun, Part2Outcome, Part2Run, SolidCase, SolidOutcome, SolveLine,
};
use serde_json::Value;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

const E: f64 = 2e11;
const MU: f64 = 0.02;
const PRESS: f64 = 1e-5;
/// Half the height of the bar; the pull slides over 100 of it.
const SLIP: f64 = 100.0;
const LENGTH: f64 = 110.0;
/// The stress of the pull.
const PULL: f64 = MU * E * PRESS * SLIP;

/// Half of a bar between two floors: `cells` along it, `keys` of `[contact_solver]` and what follows.
fn bar(cells: usize, keys: &str, rest: &str) -> String {
    let mut s = format!(
        "[bodies.bar]\nlengths = [{LENGTH:?}, 1.0, 1.0]\ndivisions = [{cells}, 1, 1]\n\n\
         [bodies.floor]\norigin = [-3.3, -1.0, -1.0]\nlengths = [{:?}, 3.0, 1.0]\ndivisions = [4, 1, 1]\n\n\
         [materials.metal]\nelement_set = \"all\"\nyoungs_modulus = {E:?}\npoisson_ratio = 0.0\n\n",
        LENGTH + 7.0
    );
    let floor = ["floor.zmin", "floor.zmax"].into_iter();
    let floor = floor.flat_map(|set| ["x", "y", "z"].map(|k| (set, k)));
    let bar = [("bar.zmax", "z"), ("bar.ymin", "y"), ("bar.ymax", "y")];
    for (i, (set, k)) in bar.into_iter().chain(floor).enumerate() {
        s += &format!("[constraints.c{i}]\nset = \"{set}\"\ncomponents = [\"{k}\"]\n\n");
    }
    s + &format!(
        "[loads.pull]\nkind = \"traction\"\nset = \"bar.xmax\"\ntraction = [{PULL:?}, 0.0, 0.0]\n\n\
         [contacts.floor]\nsurfaces = [\"bar.zmin\", \"floor.zmax\"]\nfriction = {MU:?}\ninterference = {PRESS:?}\n\n\
         [contact_solver]\ntolerance = 1.0e-12\nsteps = 10\n{keys}\n\n{rest}"
    )
}

const FATIGUE: &str = "[fatigue]\nfrequency = 1.0\nfatigue_strength = 9.0e8\nfatigue_exponent = -0.09\n\
                       ultimate_strength = 1.2e9\n\n[fatigue.states]\npulled = [\"pull\"]\nrest = []\n";
const CYCLE: &str = "state_path = \"cycle\"\ncycle = [\"pulled\", \"rest\"]\n";

fn case(tag: &str, text: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1656_cycle").join(tag);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("case.toml"), text).unwrap();
    dir.join("case.toml")
}

fn run(tag: &str, text: &str) -> (Box<Part2Run>, Vec<String>) {
    let lines: Rc<RefCell<Vec<String>>> = Rc::default();
    let kept = lines.clone();
    let done = watching(
        move |l: &SolveLine| kept.borrow_mut().extend(l.value["stage"].as_str().map(str::to_string)),
        || run_solid_case_any(case(tag, text), None),
    );
    match done {
        Ok(CaseRun::Part2(r)) => {
            println!("{tag} {:#}", r.report);
            let mut said = lines.take();
            said.dedup();
            (r, said)
        }
        Ok(_) => panic!("{tag}: not a run of [fatigue]"),
        Err(d) => panic!("{tag}: {d:?}\n{text}"),
    }
}

/// The axial stress of each state, `pulled` first, over the pull: the mean over the section at the distance `from` of the
/// pulled end.
fn section(r: &Part2Run, from: f64) -> [f64; 2] {
    let Part2Outcome::FatigueStates { states, .. } = &r.outcome else {
        panic!("not states")
    };
    assert_eq!([&states[0].name, &states[1].name], ["pulled", "rest"]);
    let nodes = r.setup.model.mesh().nodes();
    let on = |x: &[f64; 3]| (x[0] - (LENGTH - from)).abs() < 1e-6 && x[2] > -1e-6 && x[2] < 1.0 + 1e-6;
    let own: Vec<usize> = (0..nodes.len()).filter(|&n| on(&nodes[n])).collect();
    assert_eq!(own.len(), 4);
    [0, 1].map(|k| own.iter().map(|&n| states[k].stress[n][0]).sum::<f64>() / 4.0 / PULL)
}

fn near(name: &str, got: f64, want: f64, limit: f64) {
    let off = (got - want).abs();
    println!("{name}: {got:.6}, closed form {want}: {off:e} (limit {limit:e})");
    assert!(off <= limit, "{name}: {off:e}");
}

/// The usual number of factors in the estimate of the case.
fn usual(text: &str) -> Option<[usize; 2]> {
    let setup = SolidCase::parse_toml_in(text, Path::new(".")).and_then(|c| c.build());
    let setup = setup.unwrap_or_else(|d| panic!("{d:?}"));
    Cost::of(&setup).unwrap().factorisations[0].usual
}

#[test]
fn d_e_the_way_to_a_state_counts() {
    const LIMIT: f64 = 5e-3;
    let [quarter, three] = [0.25 * SLIP, 0.75 * SLIP];
    let text = bar(220, "state_path = \"separate\"", FATIGUE);
    let (r, said) = run("separate", &text);
    assert_eq!(said, ["state 'pulled'", "state 'rest'"]);
    assert_eq!(usual(&text), Some([10 * 2 * 10, 40 * 2 * 10]));
    assert!(r.report["passes"].is_null());
    for (at, want) in [(quarter, 3.0 / 8.0), (three, 1.0 / 8.0)] {
        let [pulled, rest] = section(&r, at);
        near(
            &format!("D separate amplitude at {at}"),
            0.5 * (pulled - rest),
            want,
            LIMIT,
        );
        near(&format!("D separate rest at {at}"), rest, 0.0, LIMIT);
    }

    let text = bar(220, CYCLE, FATIGUE);
    let (r, said) = run("cycle", &text);
    assert_eq!(usual(&text), Some([10 * 2 * 10 * 2, 40 * 2 * 10 * 4]));
    for (at, amplitude, rest_stress) in [(quarter, 0.25, 0.25), (three, 0.0, 0.25)] {
        let [pulled, rest] = section(&r, at);
        near(
            &format!("D cycle amplitude at {at}"),
            0.5 * (pulled - rest),
            amplitude,
            LIMIT,
        );
        near(&format!("D cycle rest at {at}"), rest, rest_stress, LIMIT);
    }
    let passes = r.report["passes"]["number"].as_u64().unwrap() as usize;
    let change = r.report["passes"]["change"].as_f64().unwrap();
    println!("D passes {passes}, last change {change:e}");
    assert!(passes >= 2 && change <= 1e-3);
    let want: Vec<String> = (1..=passes)
        .flat_map(|p| ["pulled", "rest"].map(|s| format!("pass {p}, state '{s}'")))
        .collect();
    assert_eq!(said, want);

    // E: the same loads as the stages of a static case
    let stages = vec!["[\"pull\"], []"; passes].join(", ");
    let still = bar(220, &format!("stages = [{stages}]"), "");
    let done = run_solid_case_any(case("stages", &still), None);
    let Ok(CaseRun::Solid(s)) = done else {
        panic!("not a static run")
    };
    let SolidOutcome::Static { result, .. } = &s.outcome else {
        panic!("not static")
    };
    let Part2Outcome::FatigueStates { states, .. } = &r.outcome else {
        panic!("not states")
    };
    let model = &s.setup.model;
    let nodes = model.mesh().nodes();
    let end = (0..nodes.len()).filter(|&n| nodes[n][0] == LENGTH && nodes[n][2] >= 0.0 && nodes[n][2] <= 1.0);
    let end: Vec<usize> = end.filter(|&n| (0.0..=1.0).contains(&nodes[n][1])).collect();
    let mean = |u: &[f64]| {
        let own = end.iter().map(|&n| u[model.dof_map().equation(n, 0).unwrap()]);
        own.sum::<f64>() / end.len() as f64
    };
    assert_eq!(end.len(), 4);
    let (a, b) = (mean(&states[1].displacement), mean(result.displacement_values()));
    println!(
        "E end of the cycle {a:e}, of the stages {b:e}, {:e} off",
        (a / b - 1.0).abs()
    );
    assert!((a / b - 1.0).abs() <= 1e-8);
}

#[test]
fn g_a_cycle_that_does_not_repeat_is_no_result() {
    let keys = format!("{CYCLE}max_passes = 2\nrepeat_tolerance = 1.0e-300\n");
    let done = run_solid_case_any(case("no_repeat", &bar(22, &keys, FATIGUE)), None);
    let d = done.expect_err("a cycle that repeats within 1e-300");
    println!("G {d:?}");
    let m: &str = &d[0].message;
    assert_eq!(d[0].path, "contact_solver");
    assert!(
        m.contains("do not repeat after 2 passes") && m.contains("still changes by"),
        "{m}"
    );
    let number = m.split("still changes by ").nth(1).and_then(|r| r.split(' ').next());
    let number: Value = serde_json::from_str(number.unwrap()).unwrap();
    assert!(number.as_f64().unwrap() > 0.0);
}
