//! F-1664 (ADR 1746), first part: `[layout.mould]` in the solid case file. C1: the case against the library, its report and its
//! warnings; R1: a run that goes on from the state file, and the state of another mould; X1: the refusals at their keys.

use rcfd_api::solid_case::{run_solid_case_any, CaseRun, LayoutRun, SolidCase};
use rcfd_fem::layout::mould::Mould;
use rcfd_fem::layout::{Layout, Options};
use std::path::{Path, PathBuf};

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1664").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A bracket of 24 x 12 x 12 cells of 1 mm, held at one end, with a force at the other and a hole across the pull.
const CASE: &str = r#"
[mesh]
lengths = ["24 mm", "12 mm", "12 mm"]
divisions = [24, 12, 12]

[node_sets.seat]
box_min = [0.0239, 0.0039, 0.0039]
box_max = [0.0241, 0.0081, 0.0081]

[materials.steel]
youngs_modulus = "200 GPa"
poisson_ratio = 0.3

[constraints.wall]
set = "xmin"
components = ["x", "y", "z"]

[layout]
volume_share = 0.5
smallest_wall = "3 mm"
rounds = 12

[layout.forces.bearing]
set = "seat"
force = [0.0, 0.0, "1 kN"]

[layout.empty.bore]
by = "cylinder"
origin = [0.012, 0.0, 0.006]
axis = [0, 1, 0]
radius = 0.0025

[layout.mould]
direction = [0, 0, -2]
sides = 1
draft = 3.0
"#;

fn run(dir: &Path, text: &str) -> Box<LayoutRun> {
    let file = dir.join("case.toml");
    std::fs::write(&file, text).unwrap();
    match run_solid_case_any(&file, None) {
        Ok(CaseRun::Layout(r)) => r,
        Ok(_) => panic!("not a layout"),
        Err(d) => panic!("{d:?}\n{text}"),
    }
}

#[test]
fn c1_a_case_file_against_the_library() {
    let r = run(&scratch("c1"), CASE);
    let theirs = &r.setup.layout.as_ref().unwrap().layout;
    let mould = Mould {
        axis: 2,
        up: false,
        two_sided: false,
        draft: 3.0,
    };
    let options = Options {
        rounds: 12,
        mould: Some(mould),
        ..Options::default()
    };
    let layout = Layout::new(theirs.problem().clone(), options).unwrap();
    let mut state = layout.start();
    for _ in 0..12 {
        layout.round(&mut state).unwrap();
    }
    assert!(state.x == r.state.x, "the numbers of the cells");
    let own = layout.finish(&state).unwrap().moulded.unwrap();
    let m = &r.report["layout"]["mould"];
    println!("C1 {m}");
    assert_eq!(m["direction"], serde_json::json!([0.0, 0.0, -1.0]));
    assert_eq!((m["sides"].as_u64(), m["draft"].as_f64()), (Some(1), Some(3.0)));
    assert_eq!(m["undercut_cells"], own.undercut_cells);
    assert_eq!(m["area_without_draft"].as_f64(), Some(own.area_without_draft));
    // the bore lies across the pull, and the part is held on the side xmin
    assert!(own.undercut_cells > 0 && own.area_without_draft > 0.0);
    let warnings = r.report["warnings"].to_string();
    println!("C1 {warnings}");
    assert!(warnings.contains("need a pin, a slide or a drill"));
    assert!(warnings.contains("have no draft. Make the block larger"));

    // two sides and 2 degrees are what a mould has if only its direction is given, and without the table there is none
    let bare = |text: &str| {
        let setup = SolidCase::parse_toml_in(text, Path::new(".")).and_then(|c| c.build());
        setup.unwrap().layout.unwrap().layout.options().mould
    };
    let short = CASE.replace("sides = 1\ndraft = 3.0\n", "");
    let default = Mould {
        two_sided: true,
        draft: 2.0,
        ..mould
    };
    assert_eq!(bare(&short), Some(default));
    assert_eq!(bare(CASE.split("[layout.mould]").next().unwrap()), None);
}

#[test]
fn r1_going_on_and_the_state_of_another_mould() {
    let dir = scratch("r1");
    let whole = run(&dir, CASE);
    let on = CASE.replace("rounds = 12", "rounds = 12\ncontinue_from = \"layout.state\"");
    assert!(run(&dir, &on).outcome == whole.outcome);
    for other in [
        on.replace("draft = 3.0", "draft = 2.0"),
        on.replace("sides = 1", "sides = 2"),
        on.replace("[0, 0, -2]", "[0, 0, 1]"),
        on.split("[layout.mould]").next().unwrap().to_string(),
    ] {
        let e = SolidCase::parse_toml_in(&other, &dir).unwrap().build().unwrap_err();
        assert_eq!(e[0].path, "layout.continue_from");
        assert!(e[0].message.contains("belongs to another block"), "{}", e[0].message);
    }
    println!("R1 the same outcome; 4 other moulds refused");
}

#[test]
fn x1_every_refusal_at_its_key() {
    let changed = |from: &str, to: &str| {
        assert!(CASE.contains(from), "{from}");
        CASE.replacen(from, to, 1)
    };
    let direction = "direction = [0, 0, -2]";
    let along = "opens along an axis of the block";
    let cases = [
        (changed(direction, ""), "layout.mould.direction", along),
        (
            changed(direction, "direction = [0, 1, 1]"),
            "layout.mould.direction",
            along,
        ),
        (
            changed(direction, "direction = [0, 0, 0]"),
            "layout.mould.direction",
            along,
        ),
        (
            changed(direction, "direction = [0, 1]"),
            "layout.mould.direction",
            along,
        ),
        (changed("sides = 1", "sides = 3"), "layout.mould.sides", ""),
        (changed("draft = 3.0", "draft = 31.0"), "layout.mould.draft", ""),
        (changed("draft = 3.0", "draft = -1.0"), "layout.mould.draft", ""),
        (
            changed("draft = 3.0", "draft = 28.0"),
            "layout.mould.draft",
            "more than half a cell",
        ),
        (
            changed(
                "[layout.mould]",
                "[layout.full.lid]\nbox_min = [0.0, 0.0, 0.0]\nbox_max = [0.024, 0.012, 0.001]\n\n[layout.mould]",
            ),
            "layout",
            "the mould must fill",
        ),
    ];
    for (text, key, part) in cases {
        let found = SolidCase::parse_toml_in(&text, Path::new(".")).and_then(|c| c.build().map(|_| ()));
        let errs = found.expect_err(key);
        println!(
            "X1 {key}: {:?}",
            errs.iter().map(|e| (&e.path, &e.message)).collect::<Vec<_>>()
        );
        let hit = errs.iter().any(|e| e.path == key && e.message.contains(part));
        assert!(hit, "{key} '{part}': {errs:?}");
    }
}
