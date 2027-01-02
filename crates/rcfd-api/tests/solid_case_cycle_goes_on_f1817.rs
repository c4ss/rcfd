//! F-1817 (ADR 1873). A1 to A4: the change of each pass at named node sets. B1 to B3, B5 to B7, B9: a cycle that goes on from
//! its last written pass has the bits of one that was not interrupted, and a file of another case is refused by name.

#[path = "f1643/cases.rs"]
mod cases;
mod creeping_bar;

use creeping_bar::{bar, never};
use rcfd_api::solid_case::{
    run_solid_case_any, takes_checkpoint, with_checkpoint, CaseRun, Checkpoint, Part2Outcome, Part2Run, SolidCase,
    SolvedState,
};
use rcfd_fem::recover::von_mises;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

fn folder(tag: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1817").join(tag);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The run of `text` in a folder of its own, from and into files as `keep` says; its folder comes with it.
fn run(tag: &str, text: &str, keep: &Checkpoint) -> Result<(Box<Part2Run>, PathBuf), String> {
    let dir = folder(tag);
    std::fs::write(dir.join("case.toml"), text).unwrap();
    match with_checkpoint(keep, || run_solid_case_any(dir.join("case.toml"), None)).and_then(|r| r) {
        Ok(CaseRun::Part2(r)) => Ok((r, dir)),
        Ok(_) => panic!("{tag}: not a run of [fatigue.states]"),
        Err(d) => Err(d.iter().map(|d| format!("{}: {} ", d.path, d.message)).collect()),
    }
}

fn from(file: &Path) -> Checkpoint {
    Checkpoint {
        from: Some(file.to_path_buf()),
        ..Checkpoint::default()
    }
}

fn states(r: &Part2Run) -> &[SolvedState] {
    let Part2Outcome::FatigueStates { states, .. } = &r.outcome else {
        panic!("not states")
    };
    states
}

/// The bits of each state, and the report without what may differ.
fn bits(r: &Part2Run) -> (Vec<Vec<u64>>, Value) {
    let of = |s: &SolvedState| {
        let stress = s.stress.iter().flatten();
        let all = s.displacement.iter().chain(s.reactions.iter().flatten()).chain(stress);
        all.map(|v| v.to_bits()).collect()
    };
    let mut report = r.report.clone();
    strip(&mut report);
    (states(r).iter().map(of).collect(), report)
}

/// Takes the times, the paths and the entry of a continued run out of a report, and the path in its first warning.
fn strip(v: &mut Value) {
    match v {
        Value::Object(o) => {
            o.retain(|k, _| !(k.ends_with("seconds") || k == "continued" || k == "outputs" || k == "case"));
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

/// The joint with a preload and friction, loaded and unloaded in turn.
fn joint(condense: &str, keys: &str) -> String {
    let solver = format!("condense = \"{condense}\"\nstate_path = \"cycle\"\ncycle = [\"loaded\", \"rest\"]\n{keys}\n");
    let text = cases::case("J", cases::cells("1"), &solver);
    assert!(text.contains("interference = 1e-7\n"));
    text.replace("interference = 1e-7\n", "interference = 1e-7\nfriction = 0.15\n")
        + "\n[fatigue]\nfrequency = 1.0\nfatigue_strength = 9.0e8\nfatigue_exponent = -0.09\nmean_stress = \"none\"\n\n\
           [fatigue.states]\nloaded = [\"push\"]\nrest = []\n"
}

const SETS: &str = "change_at = [\"everything\", \"end\"]";

/// The bar with two named node sets: all its nodes, and those of its pulled end.
fn named(passes: usize, more: &str) -> String {
    bar(22, &format!("{}\n{more}", never(passes)))
        + "\n[node_sets.everything]\nbox_min = [-1e3, -1e3, -1e3]\nbox_max = [1e3, 1e3, 1e3]\n\n\
           [node_sets.end]\nby = \"surface\"\nsurface = \"bar.xmax\"\n"
}

#[test]
fn a1_a2_the_change_at_named_sets() {
    let keep = Checkpoint::default();
    let (two, _) = run("a1_two", &named(2, SETS), &keep).unwrap();
    let (three, _) = run("a1_three", &named(3, SETS), &keep).unwrap();
    let (a, b) = (states(&two), states(&three));
    let apart = |x: &[f64; 6], y: &[f64; 6]| von_mises(&std::array::from_fn(|c| x[c] - y[c]));
    let range = (b[0].stress.iter().zip(&b[1].stress))
        .map(|(x, y)| apart(x, y))
        .fold(0.0, f64::max);
    let p = &three.report["passes"];
    let set = three.setup.model.mesh().node_set("end").unwrap();
    let all: Vec<usize> = (0..b[0].stress.len()).collect();
    for (name, nodes) in [("everything", &all[..]), ("end", set)] {
        let change = |k: usize, n: usize| apart(&a[k].stress[n], &b[k].stress[n]);
        let most = (0..2)
            .flat_map(|k| nodes.iter().map(move |&n| change(k, n)))
            .fold(0.0, f64::max);
        let above = nodes
            .iter()
            .filter(|&&n| (0..2).any(|k| change(k, n) > 1e-300 * range))
            .count();
        let at = &p["at"][name];
        let got = at["change"].as_f64().unwrap();
        println!("A1 {name}: {at}, by hand {:e}, {above} nodes", most / range);
        assert!((got / (most / range) - 1.0).abs() <= 1e-12, "{name}");
        assert_eq!(at["nodes_above"], above, "{name}");
        let (node, k) = (
            at["node"].as_u64().unwrap() as usize,
            usize::from(at["state"] == b[1].name),
        );
        assert!(
            nodes.contains(&node) && change(k, node) >= most * (1.0 - 1e-12),
            "{name}"
        );
        assert_eq!(at["changes"].as_array().unwrap().len(), 2);
        assert_eq!(at["changes"][1], at["change"]);
        assert_eq!(at["changes"][0], two.report["passes"]["at"][name]["change"]);
    }
    // A2
    assert_eq!(p["at"]["everything"]["change"], p["change"]);
    assert_eq!(p["at"]["everything"]["node"], p["largest"]["node"]);
    assert!(
        p["at"]["end"]["change"].as_f64().unwrap() < p["change"].as_f64().unwrap(),
        "the sets tell nothing apart"
    );
}

#[test]
fn a3_a_set_that_is_not_there_is_refused_at_the_key() {
    let refused = |text: &str| {
        let d = SolidCase::parse_toml_in(text, Path::new(""))
            .and_then(|c| c.build())
            .unwrap_err();
        println!("A3 {}: {}", d[0].path, d[0].message);
        assert_eq!(d[0].path, "contact_solver.change_at");
        d[0].message.clone()
    };
    assert!(refused(&named(2, "change_at = [\"nowhere\"]")).contains("'nowhere' does not exist (node sets: "));
    assert!(refused(&named(2, "change_at = [\"end\", \"end\"]")).contains("twice"));
    let separate = named(2, SETS)
        .replace(
            "state_path = \"cycle\"\ncycle = [\"pulled\", \"rest\"]\n",
            "state_path = \"separate\"\n",
        )
        .replace(&never(2), "");
    assert!(refused(&separate).contains("state_path = \"cycle\""));
}

#[test]
fn a4_the_key_changes_nothing_else() {
    let keep = Checkpoint::default();
    let (with, _) = run("a4_with", &named(2, SETS), &keep).unwrap();
    let (without, _) = run("a4_without", &named(2, ""), &keep).unwrap();
    let (a, b) = (bits(&with), bits(&without));
    assert!(a.0 == b.0, "other bits");
    let mut report = a.1;
    assert!(report["passes"].as_object_mut().unwrap().remove("at").is_some());
    assert_eq!(report, b.1);
}

/// 3 passes and 3 more against 6 in one go; the folder of the first has `restart.rcfd`.
fn goes_on(tag: &str, text: impl Fn(usize) -> String) {
    let whole = run(&format!("{tag}_six"), &text(6), &Checkpoint::default()).unwrap();
    let first = run(&format!("{tag}_three"), &text(3), &Checkpoint::default()).unwrap();
    let file = first.1.join("restart.rcfd");
    let more = run(&format!("{tag}_more"), &text(6), &from(&file)).unwrap();
    let said = &more.0.report["continued"];
    assert_eq!(said["passes_before"], 3, "{tag}");
    println!("{tag} {}", whole.0.report["passes"]);
    assert_eq!(whole.0.report["passes"]["number"], 6);
    let (a, b) = (bits(&more.0), bits(&whole.0));
    let off =
        a.0.iter()
            .flatten()
            .zip(b.0.iter().flatten())
            .filter(|(x, y)| x != y)
            .count();
    println!(
        "{tag}: {off} of {} values have other bits",
        b.0.iter().map(Vec::len).sum::<usize>()
    );
    assert_eq!(off, 0, "{tag}");
    assert_eq!(a.1, b.1, "{tag}");
    let vtu = |dir: &Path| {
        std::fs::read(
            std::fs::read_dir(dir)
                .unwrap()
                .map(|e| e.unwrap().path())
                .find(|p| p.extension().is_some_and(|e| e == "vtu"))
                .unwrap(),
        )
        .unwrap()
    };
    assert!(vtu(&more.1) == vtu(&whole.1), "{tag}: the .vtu");
    // the state after 6 passes does not depend on the way to it either
    let state = |dir: &Path| std::fs::read(dir.join("restart.rcfd")).unwrap();
    assert!(state(&more.1) == state(&whole.1), "{tag}: the state saved");
    // B9: the rule of the docs for the size
    let (values, places) = (states(&whole.0)[0].displacement.len(), states(&whole.0)[0].stress.len());
    // F-1827: 24 bytes for each point of a contact in each of the two states
    let contacts = whole.0.report["passes"]["contacts"].as_object().unwrap();
    let points: u64 = contacts.values().map(|c| c["points"].as_u64().unwrap()).sum();
    let (size, rule) = (
        state(&whole.1).len(),
        16 * values + (48 * places + 24 * points as usize) * 2,
    );
    println!("B9 {tag}: {size} bytes, {rule} by the rule without the contact entries");
    let condensed = tag.ends_with("on");
    assert!(
        size >= rule && (condensed || (size as f64) <= 1.2 * rule as f64),
        "{tag}"
    );
}

#[test]
fn b1_the_bar() {
    goes_on("b1", |n| named(n, SETS));
}

#[test]
fn b2_the_bar_with_condensed_bodies() {
    goes_on("b2_on", |n| bar(22, &format!("{}\ncondense = \"on\"", never(n))));
}

#[test]
fn b3_bolted_blocks() {
    for condense in ["off", "on"] {
        goes_on(&format!("b3_{condense}"), |n| joint(condense, &never(n)));
    }
}

#[test]
fn b5_a_file_of_another_case_is_refused_by_name() {
    let text = joint("off", &never(2));
    let file = run("b5", &text, &Checkpoint::default()).unwrap().1.join("restart.rcfd");
    let more = joint("off", &never(3));
    let with = |a: &str, b: &str| {
        assert!(more.contains(a), "{a}");
        more.replacen(a, b, 1)
    };
    let second = "\n[contacts.zero]\nsurfaces = [\"head.ymin\", \"nut.ymin\"]\nfriction = 0.1\n\n[fatigue]\n";
    let rows = [
        (
            "mesh",
            with("divisions = [3, 4, 2]", "divisions = [2, 4, 2]"),
            "another mesh",
        ),
        ("material", with("2.0e11", "2.1e11"), "another material"),
        (
            "constraint",
            with("components = [\"z\"]", "components = [\"z\", \"y\"]"),
            "another constraint or tie",
        ),
        ("friction", with("friction = 0.15", "friction = 0.2"), "another contact"),
        (
            "penalty",
            with("friction = 0.15", "friction = 0.15\npenalty = 1.0e15"),
            "another contact",
        ),
        (
            "sliding",
            with("state_path", "sliding = \"small\"\nstate_path"),
            "another contact",
        ),
        ("one more contact", with("\n[fatigue]\n", second), "another contact"),
        ("preload", with("force = 5000.0", "force = 5100.0"), "another preload"),
        ("load", with("5000000.0", "5100000.0"), "other loads in state 'loaded'"),
        (
            "order",
            with("cycle = [\"loaded\", \"rest\"]", "cycle = [\"rest\", \"loaded\"]"),
            "another order of the cycle",
        ),
        ("steps", with("state_path", "steps = 2\nstate_path"), "another `steps`"),
    ];
    for (name, other, what) in rows {
        let said = run("b5_other", &other, &from(&file)).map(|_| ()).expect_err(name);
        println!("B5 {name}: {said}");
        assert!(
            said.contains("--continue-from") && said.contains(what),
            "{name}: {said}"
        );
    }
    // what may differ
    let other = joint(
        "on",
        "max_passes = 3\nrepeat_tolerance = 0.5\nmax_iterations = 250\nchange_at = [\"here\"]",
    ) + "\n[node_sets.here]\nby = \"surface\"\nsurface = \"cover.zmin\"\n";
    let (r, _) = run("b5_may", &other, &from(&file)).unwrap();
    println!("B5 {:#}", r.report["passes"]);
    assert_eq!(r.report["passes"]["number"], 3);
    assert_eq!(r.report["passes"]["at"]["here"]["changes"][0], Value::Null);
}

#[test]
fn b6_b9_a_file_that_can_not_be_used_is_refused_with_the_reason() {
    let dir = run("b6", &named(2, ""), &Checkpoint::default()).unwrap().1;
    let file = dir.join("restart.rcfd");
    let good = std::fs::read(&file).unwrap();
    let refused = |bytes: &[u8], text: &str| {
        let other = dir.join("other");
        std::fs::write(&other, bytes).unwrap();
        let said = run("b6_other", text, &from(&other)).map(|_| ()).unwrap_err();
        println!("B6 {said}");
        said
    };
    let more = named(3, "");
    for cut in [0, 10, 30, 38, good.len() / 2, good.len() - 1] {
        assert!(refused(&good[..cut], &more).contains("it is not whole"), "cut at {cut}");
    }
    let mut bad = good.clone();
    bad[good.len() / 2] ^= 0x10;
    assert!(refused(&bad, &more).contains("checksum"));
    assert!(refused(b"another file", &more).contains("no checkpoint"));
    assert!(refused(&good, &named(2, "")).contains("it has 2 passes already"));
    // a static case: its file for a cycle, and that of a cycle for it
    let plain = cases::case("P", cases::cells("1"), "");
    let here = folder("b6_static");
    std::fs::write(here.join("case.toml"), plain).unwrap();
    let state = here.join("state");
    let save = Checkpoint {
        file: Some(state.clone()),
        ..Checkpoint::default()
    };
    with_checkpoint(&save, || run_solid_case_any(here.join("case.toml"), None))
        .unwrap()
        .unwrap();
    let saved = std::fs::read(&state).unwrap();
    assert!(saved.starts_with(b"rcfd solid checkpoint 5\n"));
    assert!(refused(&saved, &more).contains("it is of a static case"));
    let said = with_checkpoint(&from(&file), || run_solid_case_any(here.join("case.toml"), None));
    let said = said.and_then(|r| r.map(|_| ())).unwrap_err()[0].message.clone();
    println!("B6 {said}");
    assert!(said.contains("it is of a cycle of load states"));
    let setup = SolidCase::parse_toml_in(&more, Path::new(""))
        .and_then(|c| c.build())
        .unwrap();
    assert!(takes_checkpoint(&setup, "--checkpoint").is_ok());
    assert!(takes_checkpoint(&setup, "--checkpoint-every")
        .unwrap_err()
        .message
        .contains("after every pass"));
    // B9: a half file beside the whole one is what a kill leaves
    std::fs::write(dir.join("restart.rcfd.part"), &good[..good.len() / 2]).unwrap();
    let (r, _) = run("b9", &more, &from(&file)).unwrap();
    assert_eq!(r.report["passes"]["number"], 3);
    let said = r.report["warnings"][0].as_str().unwrap();
    println!("B9 {said}");
    assert!(said.contains("--continue-from") && said.contains("restart.rcfd") && said.contains("max_passes above 3"));
}

#[test]
fn b7_a_cycle_that_repeats_leaves_no_state_and_saves_one_when_asked() {
    let (r, dir) = run("b7", &bar(22, ""), &Checkpoint::default()).unwrap();
    assert_eq!(r.report["passes"]["verdict"], "repeated");
    assert!(!dir.join("restart.rcfd").exists());
    let file = dir.join("state");
    let keep = Checkpoint {
        file: Some(file.clone()),
        ..Checkpoint::default()
    };
    let (saving, dir) = run("b7_saving", &bar(22, ""), &keep).unwrap();
    assert!(bits(&saving) == bits(&r), "saving changes the answer");
    assert!(!dir.join("restart.rcfd").exists());
    // it goes on to a smaller tolerance
    let (on, _) = run("b7_on", &bar(22, "repeat_tolerance = 1.0e-4"), &from(&file)).unwrap();
    let (direct, _) = run(
        "b7_direct",
        &bar(22, "repeat_tolerance = 1.0e-4"),
        &Checkpoint::default(),
    )
    .unwrap();
    assert!(bits(&on) == bits(&direct), "the way to a smaller tolerance");
    assert_eq!(on.report["continued"]["passes_before"], r.report["passes"]["number"]);
    assert_eq!(json!(on.report["passes"]["verdict"]), "repeated");
}

/// C1 (amendment 1): the saved state of a static case with another `symmetric_points` is refused by name, and one of the form
/// before, which does not tell it, goes on with a warning.
#[test]
fn c1_a_static_state_tells_symmetric_points() {
    let dir = folder("c1");
    let text = |on: bool| cases::case("P", cases::cells("1"), if on { "symmetric_points = true" } else { "" });
    let run = |on: bool, keep: &Checkpoint| {
        std::fs::write(dir.join("case.toml"), text(on)).unwrap();
        match with_checkpoint(keep, || run_solid_case_any(dir.join("case.toml"), None)).and_then(|r| r) {
            Ok(CaseRun::Solid(r)) => Ok(r.report.clone()),
            Ok(_) => panic!("not a static run"),
            Err(d) => Err(d[0].message.clone()),
        }
    };
    let state = |on: bool| dir.join(format!("state_{on}"));
    let warned = |r: &Value| {
        let list = r["warnings"].as_array();
        list.into_iter()
            .flatten()
            .any(|w| w.as_str().is_some_and(|w| w.contains("symmetric_points")))
    };
    for on in [false, true] {
        let keep = Checkpoint {
            file: Some(state(on)),
            ..Checkpoint::default()
        };
        run(on, &keep).unwrap();
        let same = run(on, &from(&state(on))).unwrap();
        assert!(same["continued"]["load_steps_before"] == 1 && !warned(&same), "{on}");
    }
    for on in [false, true] {
        let said = run(on, &from(&state(!on))).unwrap_err();
        println!("C1 {said}");
        assert!(
            said.contains("another contact") && said.contains("symmetric_points"),
            "{on}"
        );
    }
    // the file of the version before: the same content after another first line
    let mut old = std::fs::read(state(false)).unwrap();
    old[22] = b'4';
    assert!(old.starts_with(b"rcfd solid checkpoint 4\n"));
    std::fs::write(dir.join("old"), old).unwrap();
    for on in [false, true] {
        let r = run(on, &from(&dir.join("old"))).unwrap();
        assert!(r["continued"]["load_steps_before"] == 1 && warned(&r), "{on}");
    }
}
