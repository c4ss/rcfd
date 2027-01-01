//! F-1664 (ADR 1746), second part: `[layout]` with `[temperature]` in the solid case file. C2: the case, with one temperature
//! and with a file, against the library; R2: a run that goes on from the state file; X2: the refusals at their keys.

use rcfd_api::solid_case::{run_solid_case_any, CaseRun, LayoutRun, SolidCase};
use rcfd_fem::layout::heat::Heat;
use rcfd_fem::layout::Layout;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1664-heat").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A bracket of 24 x 12 x 12 cells of 1 mm, held at both ends, with a force in the middle, 40 K hot.
const CASE: &str = r#"
[mesh]
lengths = ["24 mm", "12 mm", "12 mm"]
divisions = [24, 12, 12]

[node_sets.seat]
box_min = [0.0109, 0.0039, -0.0001]
box_max = [0.0131, 0.0081, 0.0001]

[materials.steel]
youngs_modulus = "200 GPa"
poisson_ratio = 0.3
expansion = 1.2e-5

[constraints.left]
set = "xmin"
components = ["x", "y", "z"]

[constraints.right]
set = "xmax"
components = ["x", "y", "z"]

[layout]
volume_share = 0.4
smallest_wall = "3 mm"
rounds = 12

[layout.forces.bearing]
set = "seat"
force = [0.0, 0.0, "1 kN"]

[layout.cases.up]
loads = ["bearing"]
weight = 2.0

[temperature]
reference = 300.0
uniform = 340.0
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

/// The numbers of the cells that the library finds for the problem of `r` with `heat`.
fn library(r: &LayoutRun, heat: Heat) -> Vec<f64> {
    let theirs = &r.setup.layout.as_ref().unwrap().layout;
    let layout = Layout::new(theirs.problem().clone(), *theirs.options()).unwrap();
    let layout = layout.with_heat(heat).unwrap();
    let mut state = layout.start();
    for _ in 0..layout.options().rounds {
        layout.round(&mut state).unwrap();
    }
    state.x
}

#[test]
fn c2_a_case_file_against_the_library() {
    let dir = scratch("c2");
    let r = run(&dir, CASE);
    let grid = r.setup.layout.as_ref().unwrap().layout.problem().grid;
    let heat = |change: Vec<f64>, weight: f64| Heat {
        change,
        expansion: 1.2e-5,
        weight,
    };
    assert!(
        library(&r, heat(vec![40.0; grid.nodes()], 2.0)) == r.state.x,
        "one temperature, the weight of the case"
    );
    let l = &r.report["layout"];
    println!("C2 {} volume share {}", l["heat"], l["volume_share"]);
    let own = r.outcome.heat.unwrap();
    assert_eq!(l["heat"]["weight"], 2.0);
    assert_eq!(l["heat"]["energy"].as_f64(), Some(own.part));
    assert_eq!(l["heat"]["energy_without_skin"].as_f64(), Some(own.thin));
    assert_eq!(l["heat"]["energy_of_the_full_block"].as_f64(), Some(own.block));
    assert!(own.block > own.part && own.part > 0.0);
    let lighter = r.outcome.volume_share < 0.999 * 0.4;
    assert_eq!(
        r.report["warnings"].to_string().contains("more material would add"),
        lighter
    );

    let mut csv = String::from("node,temperature\n");
    let nodal: Vec<f64> = (0..grid.nodes()).map(|n| 310.0 + (n % 25) as f64).collect();
    nodal
        .iter()
        .enumerate()
        .for_each(|(n, t)| writeln!(csv, "{n},{t}").unwrap());
    std::fs::write(dir.join("field.csv"), csv).unwrap();
    let text = CASE.replace("uniform = 340.0", "file = \"field.csv\"");
    let text = text.replace("rounds = 12", "rounds = 12\nheat_weight = 0.5");
    let r = run(&dir, &text);
    let change = nodal.iter().map(|t| t - 300.0).collect();
    assert!(library(&r, heat(change, 0.5)) == r.state.x, "a file and a weight");

    // without the table there is no heat, in the report neither
    let r = run(&dir, CASE.split("[temperature]").next().unwrap());
    assert!(r.outcome.heat.is_none() && r.report["layout"].get("heat").is_none());
}

#[test]
fn r2_going_on_and_the_state_of_another_temperature() {
    let dir = scratch("r2");
    let whole = run(&dir, CASE);
    let on = CASE.replace("rounds = 12", "rounds = 12\ncontinue_from = \"layout.state\"");
    assert!(run(&dir, &on).outcome == whole.outcome);
    for other in [
        on.replace("340.0", "341.0"),
        on.replace("rounds = 12", "rounds = 12\nheat_weight = 1.0"),
        on.split("[temperature]").next().unwrap().to_string(),
    ] {
        let e = SolidCase::parse_toml_in(&other, &dir).unwrap().build().unwrap_err();
        assert_eq!(e[0].path, "layout.continue_from");
        assert!(e[0].message.contains("belongs to another block"), "{}", e[0].message);
    }
    println!("R2 the same outcome; 3 other temperatures refused");
}

#[test]
fn x2_every_refusal_at_its_key() {
    let changed = |from: &str, to: &str| {
        assert!(CASE.contains(from), "{from}");
        CASE.replacen(from, to, 1)
    };
    let own = "a temperature that does not depend on the part";
    let wall = "[temperature.boundaries.wall]\nsurface = \"xmin\"\ntemperature = 300.0\n";
    let cases = [
        (
            changed("uniform = 340.0\n", &format!("\n{wall}")),
            "temperature.boundaries",
            own,
        ),
        (
            changed(
                "uniform = 340.0\n",
                "uniform = 340.0\n\n[temperature.contacts.a]\nsurfaces = [\"xmin\", \"xmax\"]\nresistance = 1e-4\n",
            ),
            "temperature.contacts",
            own,
        ),
        (
            changed("uniform = 340.0", "cut_out = true"),
            "temperature.cut_out",
            own,
        ),
        (
            changed(
                "uniform = 340.0\n",
                "uniform = 340.0\n\n[temperature.materials.steel]\ntemperatures = [300.0, 400.0]\nyoungs_modulus = [2e11, 1.9e11]\n",
            ),
            "temperature.materials",
            "the same at every temperature",
        ),
        (changed("expansion = 1.2e-5", ""), "materials.steel.expansion", "required"),
        (
            changed("rounds = 12", "rounds = 12\nheat_weight = 0.0"),
            "layout.heat_weight",
            "above 0",
        ),
        (
            changed("rounds = 12", "rounds = 12\nheat_weight = 1.0")
                .split("[temperature]")
                .next()
                .unwrap()
                .to_string(),
            "layout.heat_weight",
            "applies with [temperature]",
        ),
    ];
    for (text, key, part) in cases {
        let found = SolidCase::parse_toml_in(&text, Path::new(".")).and_then(|c| c.build().map(|_| ()));
        let errs = found.expect_err(key);
        println!(
            "X2 {key}: {:?}",
            errs.iter().map(|e| (&e.path, &e.message)).collect::<Vec<_>>()
        );
        let hit = errs.iter().any(|e| e.path == key && e.message.contains(part));
        assert!(hit, "{key} '{part}': {errs:?}");
    }
}
