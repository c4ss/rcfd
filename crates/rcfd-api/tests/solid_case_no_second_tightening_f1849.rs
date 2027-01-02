//! F-1849 (ADR 1905): a cycle that goes on from its file takes the tightening of its preloads from there. A to C: the bits of a
//! run without a stop, and no contact iteration of a tightening; D: a file of form 2; E and F: a file with other numbers.

#[path = "f1643/cases.rs"]
mod cases;

use rcfd_api::solid_case::{
    run_solid_case_any, watching, with_checkpoint, CaseRun, Checkpoint, Part2Outcome, Part2Run, SolveLine,
};
use rcfd_fem::contact::condense::take_work;
use rcfd_fem::contact::keep::cycle::Cycle;
use serde_json::Value;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

#[derive(Clone, Copy)]
struct Joint {
    condense: &'static str,
    /// The modulus depends on the temperature, and the loaded state is warm.
    warm: bool,
}

/// Two bolted blocks with friction, pulled and let go in turn.
fn text(j: Joint, passes: usize) -> String {
    let solver = format!(
        "condense = \"{}\"\nstate_path = \"cycle\"\ncycle = [\"loaded\", \"rest\"]\nmax_passes = {passes}\n\
         repeat_tolerance = 1.0e-300\n",
        j.condense
    );
    let text = cases::case("J", cases::cells("1"), &solver);
    assert!(text.contains("interference = 1e-7\n"));
    let heat = "\n[temperature]\nreference = 300.0\nuniform = 340.0\n\n[temperature.materials.steel]\ntemperatures = [300.0, 400.0]\n\
                youngs_modulus = [2.0e11, 1.8e11]\n";
    let (heat, loaded) = if j.warm {
        (heat, "\"push\", \"temperature\"")
    } else {
        ("", "\"push\"")
    };
    text.replace("interference = 1e-7\n", "interference = 1e-7\nfriction = 0.15\n")
        + heat
        + "\n[fatigue]\nfrequency = 1.0\nfatigue_strength = 9.0e8\nfatigue_exponent = -0.09\nmean_stress = \"none\"\n\n\
           [fatigue.states]\n"
        + &format!("loaded = [{loaded}]\nrest = []\n")
}

struct Done {
    run: Box<Part2Run>,
    dir: PathBuf,
    lines: Vec<SolveLine>,
    condensations: usize,
}

impl Done {
    /// The contact iterations of the tightening.
    fn tightening(&self) -> usize {
        let of = |l: &&SolveLine| l.value["stage"] == "tightening";
        self.lines.iter().filter(of).count()
    }

    fn says(&self, what: &str) -> bool {
        self.lines.iter().any(|l| l.text.contains(what))
    }

    /// The displacements, and those with the stresses.
    fn values(&self) -> [Vec<f64>; 2] {
        let Part2Outcome::FatigueStates { states, .. } = &self.run.outcome else {
            panic!("not states")
        };
        let moved: Vec<f64> = states.iter().flat_map(|s| s.displacement.iter().copied()).collect();
        let stress = states.iter().flat_map(|s| s.stress.iter().flatten().copied());
        let all = moved.iter().copied().chain(stress).collect();
        [moved, all]
    }

    fn report(&self) -> Value {
        let mut report = self.run.report.clone();
        strip(&mut report);
        report
    }
}

/// Takes the times, the counts of work, the paths and the entry of a continued run out of a report, and the path in its first
/// warning.
fn strip(v: &mut Value) {
    const OUT: [&str; 5] = ["continued", "outputs", "case", "dense_factors", "steps_between"];
    match v {
        Value::Object(o) => {
            o.retain(|k, _| !(k.ends_with("seconds") || OUT.contains(&k.as_str())));
            o.values_mut().for_each(strip);
        }
        Value::Array(a) => a.iter_mut().for_each(strip),
        Value::String(s) => {
            if let Some(at) = s.find(". To go on after this pass") {
                s.truncate(at);
            }
        }
        _ => {}
    }
}

/// The run of `j` to the pass `passes`, from the file `from` if there is one; the message where it is refused.
fn run(tag: &str, j: Joint, passes: usize, from: Option<&Path>) -> Result<Done, String> {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1849").join(tag);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("case.toml"), text(j, passes)).unwrap();
    let keep = Checkpoint {
        from: from.map(Path::to_path_buf),
        ..Checkpoint::default()
    };
    let lines = Rc::new(RefCell::new(Vec::new()));
    let sink = lines.clone();
    take_work();
    let done = watching(
        move |l: &SolveLine| sink.borrow_mut().push(l.clone()),
        || with_checkpoint(&keep, || run_solid_case_any(dir.join("case.toml"), None)).and_then(|r| r),
    );
    let condensations = take_work().condensations;
    match done {
        Ok(CaseRun::Part2(run)) => Ok(Done {
            run,
            dir,
            lines: lines.take(),
            condensations,
        }),
        Ok(_) => panic!("{tag}: no result of [fatigue.states]"),
        Err(d) => Err(d.iter().map(|d| format!("{}: {} ", d.path, d.message)).collect()),
    }
}

/// A or B, and C: 3 passes and 2 more from the file against 5.
fn goes_on(tag: &str, j: Joint) -> [usize; 2] {
    let whole = run(&format!("{tag}_five"), j, 5, None).unwrap();
    let three = run(&format!("{tag}_three"), j, 3, None).unwrap();
    let file = three.dir.join("restart.rcfd");
    let more = run(&format!("{tag}_more"), j, 5, Some(&file)).unwrap();
    assert_eq!(more.run.report["continued"]["passes_before"], 3);
    assert!(three.run.report["passes"]["change"].as_f64().unwrap() > 0.0);
    let bits = |d: &Done| -> Vec<u64> { d.values()[1].iter().map(|v| v.to_bits()).collect() };
    let (a, b) = (bits(&more), bits(&whole));
    let off = a.iter().zip(&b).filter(|(x, y)| x != y).count();
    let (first, second) = (three.tightening(), more.tightening());
    println!(
        "{tag}: {off} of {} values have other bits; iterations of the tightening {first}, from the file {second}; \
         condensations {} in 5 passes, {} from the file",
        b.len(),
        whole.condensations,
        more.condensations
    );
    assert_eq!((a.len(), off), (b.len(), 0), "{tag}");
    assert_eq!(more.report(), whole.report(), "{tag}");
    assert!(first > 0 && second == 0, "C {tag}");
    assert!(more.says("the tightening is taken from"), "D5 {tag}");
    [whole.condensations, more.condensations]
}

#[test]
fn a_c_it_goes_on_with_the_same_bits() {
    let of = |condense| Joint { condense, warm: false };
    assert_eq!(goes_on("a_off", of("off")), [0, 0]);
    assert_eq!(goes_on("a_on", of("on")), [1, 1]);
}

#[test]
fn b_c_a_modulus_that_depends_on_the_temperature() {
    let [whole, more] = goes_on(
        "b",
        Joint {
            condense: "on",
            warm: true,
        },
    );
    // D2: one for each state of each pass; the one of the tightening is not made
    assert_eq!([whole, more], [11, 4]);
}

const ON: Joint = Joint {
    condense: "on",
    warm: false,
};

/// The bytes of `state` in the form 2, which has none of the three pieces at the end.
fn form_2(mut state: Cycle) -> Vec<u8> {
    (state.swings, state.moves, state.tightened) = (Vec::new(), Vec::new(), None);
    let first = b"rcfd solid cycle checkpoint 2\n";
    let bytes = state.bytes();
    let body = &bytes[first.len() + 8..bytes.len() - 8 - 17];
    let sum = rcfd_core::hash::fnv64(body).to_le_bytes();
    let length = (body.len() as u64).to_le_bytes();
    [&first[..], &length[..], body, &sum[..]].concat()
}

#[test]
fn d_e_f_an_older_file_and_other_numbers() {
    let whole = run("five", ON, 5, None).unwrap();
    let three = run("three", ON, 3, None).unwrap();
    let state = Cycle::read(&std::fs::read(three.dir.join("restart.rcfd")).unwrap()).unwrap();
    let file = three.dir.join("other.rcfd");
    // D
    std::fs::write(&file, form_2(state.clone())).unwrap();
    let old = run("form_2", ON, 5, Some(&file)).unwrap();
    let bits = |d: &Done| -> Vec<u64> { d.values()[1].iter().map(|v| v.to_bits()).collect() };
    assert!(bits(&old) == bits(&whole), "D: other bits");
    assert!(old.says("is of an older form and has no tightening, so it is solved again"));
    assert_eq!(old.tightening(), three.tightening());
    // E and F
    for k in [0, 1] {
        for (share, goes_on) in [(1e-5, false), (1e-8, true)] {
            let mut other = state.clone();
            other.tightened.as_mut().unwrap().sections[0][k] *= 1.0 + share;
            std::fs::write(&file, other.bytes()).unwrap();
            match run("other", ON, 5, Some(&file)) {
                Ok(r) => {
                    let (a, b) = (&r.values()[0], &whole.values()[0]);
                    let most = b.iter().fold(0.0, |m: f64, v| m.max(v.abs()));
                    let off = (a.iter().zip(b)).fold(0.0, |m: f64, (x, y)| m.max((x - y).abs())) / most;
                    println!("F number {k} by {share:e}: displacements apart by {off:e}");
                    assert!(goes_on && off <= 1e-6, "F: number {k} by {share:e}: {off:e}");
                }
                Err(why) => {
                    println!("E number {k} by {share:e}: {why}");
                    assert!(!goes_on && why.contains("its tightening of the preloads"), "E: {why}");
                }
            }
        }
    }
}
