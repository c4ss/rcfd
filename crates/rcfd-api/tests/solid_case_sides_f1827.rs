//! F-1827 (ADR 1883): each pass of a cycle tells how the first side of a contact moved against the second. Checks F to I; A to E
//! are beside the code.

use rcfd_api::solid_case::{run_solid_case_any, watching, with_checkpoint, CaseRun, Checkpoint};
use rcfd_api::solid_case::{Part2Outcome, Part2Run, SolveLine};
use rcfd_core::cancel;
use rcfd_fem::contact::keep::cycle::Cycle;
use serde_json::Value;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

const YOUNG: f64 = 2.0e11;
const FRICTION: f64 = 0.05;
const PULL: f64 = 1.0e6;
/// Where the middle of the block lies on the bar, from its held end.
const MIDDLE: f64 = 19.1;
const STATES: [&str; 4] = ["down", "down_pulled", "up_pulled", "up"];

/// The carrier: a bar on rollers that is held at one end takes a block along under a rigid wall, and goes back without it.
fn carrier(passes: usize) -> String {
    let mut s = format!(
        "[bodies.bar]\norigin = [0.0, 0.0, -1.0]\nlengths = [22.0, 1.0, 1.0]\ndivisions = [22, 1, 1]\n\n\
         [bodies.block]\norigin = [18.6, 0.0, 0.0]\nlengths = [1.0, 1.0, 1.0]\ndivisions = [2, 1, 2]\n\n\
         [bodies.wall]\norigin = [16.3, -1.0, 1.0]\nlengths = [5.0, 3.0, 1.0]\ndivisions = [2, 1, 1]\n\n\
         [materials.metal]\nelement_set = \"all\"\nyoungs_modulus = {YOUNG:?}\npoisson_ratio = 0.0\n\n"
    );
    let wall = ["wall.zmin", "wall.zmax"].into_iter();
    let wall = wall.flat_map(|set| ["x", "y", "z"].map(|k| (set, k)));
    let held = [
        ("bar.xmin", "x"),
        ("bar.zmin", "z"),
        ("bar.ymin", "y"),
        ("bar.ymax", "y"),
        ("block.ymin", "y"),
        ("block.ymax", "y"),
    ];
    for (i, (set, k)) in held.into_iter().chain(wall).enumerate() {
        s += &format!("[constraints.c{i}]\nset = \"{set}\"\ncomponents = [\"{k}\"]\n\n");
    }
    for (name, set, t) in [
        ("pull", "bar.xmax", [PULL, 0.0, 0.0]),
        ("press", "block.zmin", [0.0, 0.0, -2e6]),
        ("lift", "block.zmin", [0.0, 0.0, 2e6]),
    ] {
        s += &format!("[loads.{name}]\nkind = \"traction\"\nset = \"{set}\"\ntraction = {t:?}\n\n");
    }
    for (name, first, second) in [
        ("on_wall", "block.zmax", "wall.zmin"),
        ("on_bar", "block.zmin", "bar.zmax"),
    ] {
        s += &format!(
            "[contacts.{name}]\nsurfaces = [\"{first}\", \"{second}\"]\nfriction = {FRICTION:?}\ninterference = 1.0e-5\n\n"
        );
    }
    s + &format!(
        "[contact_solver]\ntolerance = 1.0e-12\nsteps = 10\nstate_path = \"cycle\"\ncycle = {STATES:?}\nmax_passes = {passes}\n\
         repeat_tolerance = 1.0e-300\n\n\
         [fatigue]\nfrequency = 1.0\nfatigue_strength = 9.0e8\nfatigue_exponent = -0.09\nultimate_strength = 1.2e9\n\n\
         [fatigue.states]\ndown = [\"press\"]\ndown_pulled = [\"press\", \"pull\"]\nup_pulled = [\"lift\", \"pull\"]\n\
         up = [\"lift\"]\n\n[output]\nvtu = \"r.vtu\"\nreport = \"r.json\"\n"
    )
}

fn place(tag: &str) -> PathBuf {
    Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1827").join(tag)
}

struct Run {
    run: Box<Part2Run>,
    vtu: String,
    lines: Vec<Value>,
}

/// The run of the carrier to the pass `passes`, from the file `from` if there is one. It ends after one pass by a stop, since a
/// case has two at least.
fn run(tag: &str, passes: usize, from: Option<PathBuf>) -> Run {
    let dir = place(tag);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("case.toml"), carrier(passes.max(2))).unwrap();
    let keep = Checkpoint {
        from,
        ..Checkpoint::default()
    };
    let lines: Rc<RefCell<Vec<Value>>> = Rc::default();
    let kept = lines.clone();
    // as the program makes it: the first stop then ends after the pass in hand
    let token = cancel::Token::new().stops_twice();
    let stop = token.clone();
    let note = move |l: &SolveLine| {
        if passes == 1 && l.value.get("iteration").is_some() {
            stop.cancel();
        }
        if l.value.get("pass").is_some() {
            kept.borrow_mut().push(l.value.clone());
        }
    };
    let go = || with_checkpoint(&keep, || run_solid_case_any(dir.join("case.toml"), None)).and_then(|r| r);
    // a request that was stopped gets no answer, so the result is taken from inside
    let mut ended = None;
    cancel::run(&token, || ended = Some(watching(note, go)));
    let run = match ended {
        Some(Ok(CaseRun::Part2(run))) => run,
        Some(Ok(_)) => panic!("{tag}: no result of [fatigue.states]"),
        Some(Err(e)) => panic!("{tag}: {e:?}"),
        None => panic!("{tag}: stopped without a result"),
    };
    println!("{tag} {}", run.report["passes"]["contacts"]);
    let vtu = std::fs::read_to_string(dir.join("r.vtu")).unwrap();
    Run {
        run,
        vtu,
        lines: lines.take(),
    }
}

fn number(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| panic!("{v} is no number"))
}

fn vector(v: &Value) -> [f64; 3] {
    std::array::from_fn(|c| number(&v[c]))
}

fn size(v: [f64; 3]) -> f64 {
    v.iter().map(|c| c * c).sum::<f64>().sqrt()
}

impl Run {
    fn contact(&self, name: &str) -> &Value {
        &self.run.report["passes"]["contacts"][name]
    }

    /// The mean displacement of the face of the block on the wall in each state, by the area of its nodes.
    fn by_hand(&self) -> Vec<[f64; 3]> {
        let Part2Outcome::FatigueStates { states, .. } = &self.run.outcome else {
            panic!("not states")
        };
        let mesh = self.run.setup.model.mesh();
        let face = mesh.surface_set_nodes("block.zmax").unwrap();
        // two cells along x and one along y: a node in the middle of x has twice the area of one at an end
        let weight = |n: usize| {
            if (mesh.nodes()[n][0] - MIDDLE).abs() < 0.1 {
                2.0
            } else {
                1.0
            }
        };
        let all: f64 = face.iter().map(|&n| weight(n)).sum();
        let mean = |u: &[f64], c: usize| face.iter().map(|&n| weight(n) * u[3 * n + c]).sum::<f64>() / all;
        let of = |u: &Vec<f64>| std::array::from_fn(|c| mean(u, c));
        states.iter().map(|s| of(&s.displacement)).collect()
    }

    fn displacements(&self) -> Vec<Vec<f64>> {
        let Part2Outcome::FatigueStates { states, .. } = &self.run.outcome else {
            panic!("not states")
        };
        states.iter().map(|s| s.displacement.clone()).collect()
    }
}

/// F, F2 and F3: the block goes on by a known step in every pass.
#[test]
fn f_a_body_that_is_carried_on_in_every_pass() {
    let runs: Vec<Run> = (2..=6).map(|n| run(&format!("f_{n}"), n, None)).collect();
    let mut missed = Vec::new();
    for (before, now) in runs.iter().zip(&runs[1..]) {
        let (a, b) = (before.by_hand(), now.by_hand());
        let pass = &now.run.report["passes"]["number"];
        let names: Vec<&Value> = now.run.report["states"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| &s["name"])
            .collect();
        let force = |state: &str, contact: &str| {
            let k = names.iter().position(|n| *n == state).unwrap();
            number(&now.run.report["states"][k]["contacts"][contact]["normal_force"])
        };
        let least = FRICTION * (force("down_pulled", "on_wall") + force("up", "on_bar"));
        let step = (PULL - least) * MIDDLE / YOUNG;
        for (k, name) in names.iter().enumerate() {
            let name = name.as_str().unwrap();
            let told = vector(&now.contact("on_wall")["states"][name]["change"]["shift"]);
            let want: [f64; 3] = std::array::from_fn(|c| b[k][c] - a[k][c]);
            let off = size(std::array::from_fn(|c| told[c] - want[c])) / size(want);
            let of_step = (told[0] / step - 1.0).abs();
            println!(
                "F pass {pass} '{name}': {told:?}, {off:e} off the displacements (limit 1e-9); F2 {of_step:.2e} off the step \
                 {step:e} (limit 0.05)"
            );
            if off > 1e-9 || of_step > 0.05 {
                missed.push(format!("pass {pass} '{name}'"));
            }
        }
    }
    assert!(missed.is_empty(), "F: {missed:?}");
    // F3
    let three = &runs[1];
    let note = three.lines.last().unwrap()["note"].as_str().unwrap();
    println!("F3 {note}");
    let change = |name: &str| {
        let c = three.contact(name);
        number(&c["states"][c["state"].as_str().unwrap()]["change"]["moved"])
    };
    let (most, other) = if change("on_wall") >= change("on_bar") {
        ("on_wall", "on_bar")
    } else {
        ("on_bar", "on_wall")
    };
    assert!(note.contains(&format!("the sides of contact '{most}' moved on most")));
    assert!(!note.contains(&format!("the sides of contact '{other}'")));
}

/// G and H: on from the file of pass 3, in its own form and in the form before, which does not have the movements.
#[test]
fn g_h_it_goes_on_from_a_file() {
    let six = run("g_six", 6, None);
    run("g_three", 3, None);
    let file = place("g_three").join("restart.rcfd");
    let more = run("g_more", 6, Some(file.clone()));
    assert!(six.vtu == more.vtu && six.displacements() == more.displacements());
    assert_eq!(six.run.report["passes"], more.run.report["passes"]);
    assert_eq!(six.lines[six.lines.len() - 3..], more.lines[..]);

    let mut state = Cycle::read(&std::fs::read(&file).unwrap()).unwrap();
    (state.swings, state.moves) = (Vec::new(), Vec::new());
    let old = file.with_file_name("form2.rcfd");
    std::fs::write(&old, form_2(&state)).unwrap();
    let more = run("h_more", 6, Some(old.clone()));
    assert!(six.vtu == more.vtu && six.displacements() == more.displacements());
    for name in ["on_wall", "on_bar"] {
        let (a, b) = (six.contact(name), more.contact(name));
        assert_eq!(a["states"], b["states"], "H: '{name}'");
        for key in ["shift", "turn", "slip"] {
            let of = |v: &Value| v["changes"][key].as_array().unwrap().clone();
            let (a, b) = (of(a), of(b));
            assert_eq!((a.len(), b.len()), (5, 5));
            // passes 2 and 3 are not in the file, and pass 4 has nothing to be held against
            assert!(b[..3].iter().all(Value::is_null));
            assert_eq!(a[3..], b[3..], "H: '{name}' {key}");
        }
    }
}

/// The file of `state` in the form 2: without the two lists at its end, which are empty, and the byte for no tightening.
fn form_2(state: &Cycle) -> Vec<u8> {
    let first = b"rcfd solid cycle checkpoint 2\n";
    let bytes = state.bytes();
    let body = &bytes[first.len() + 8..bytes.len() - 8 - 17];
    let sum = rcfd_core::hash::fnv64(body).to_le_bytes();
    let length = (body.len() as u64).to_le_bytes();
    [&first[..], &length[..], body, &sum[..]].concat()
}

/// I: the last pass of a cycle that did not repeat has the movements, a single pass without a change.
#[test]
fn i_the_last_pass_tells_it_too() {
    for passes in [1, 3] {
        let r = run(&format!("i_{passes}"), passes, None);
        assert_eq!(r.run.report["passes"]["verdict"], "not repeated");
        assert_eq!(r.run.report["passes"]["number"], passes);
        for name in ["on_wall", "on_bar"] {
            let c = r.contact(name);
            assert!(number(&c["area"]) > 0.99 && c["left_out"] == 0);
            for state in STATES {
                let s = &c["states"][state];
                assert!(number(&s["moved"]) > 0.0);
                assert_eq!(s["change"].is_null(), passes == 1);
            }
            assert_eq!(c["changes"]["shift"].as_array().unwrap().len(), passes - 1);
        }
    }
}
