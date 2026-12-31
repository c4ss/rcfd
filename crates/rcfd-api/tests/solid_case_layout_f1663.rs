//! F-1663 (ADR 1745): `[layout]` in the solid case file. C1: the case against the library call, its lines, its report and its
//! files; P1: a closed surface file as a place; R1: a run that goes on from the state file; X1: the refusals at their keys.

use rcfd_api::solid_case::{run_solid_case_any, watching, CaseRun, LayoutRun, SolidCase};
use rcfd_fem::layout::{spread_force, Grid, Keep, Layout, LoadCase, Options, Problem};
use serde_json::Value;
use std::cell::RefCell;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::rc::Rc;

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1663").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A bracket of 24 x 12 x 12 cells of 1 mm, held at one end, with a force on a face and one on a set, and two places.
const BLOCK: &str = r#"
[mesh]
lengths = ["24 mm", "12 mm", "12 mm"]
divisions = [24, 12, 12]

[node_sets.seat]
box_min = [0.0239, 0.0039, 0.0039]
box_max = [0.0241, 0.0081, 0.0081]

[materials.steel]
youngs_modulus = "200 GPa"
poisson_ratio = 0.3
density = 7850.0

[constraints.wall]
set = "xmin"
components = ["x", "y", "z"]

[loads.push]
kind = "surface_force"
set = "zmax"
force = [0.0, 0.0, -100.0]
"#;

const LAYOUT: &str = r#"
[layout]
volume_share = 0.4
smallest_wall = "3 mm"
rounds = 12

[layout.forces.bearing]
set = "seat"
force = ["1 kN", 0.0, 0.0]
at = [0.024, 0.006, 0.012]

[layout.full.lid]
box_min = [0.0, 0.0, 0.011]
box_max = [0.024, 0.012, 0.012]

[layout.empty.bore]
by = "cylinder"
origin = [0.012, 0.0, 0.006]
axis = [0, 1, 0]
radius = 0.0025

[layout.cases.pull]
loads = ["bearing"]
weight = 2.0

[layout.cases.press]
loads = ["push", "bearing"]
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

/// The problem of the case, built by hand.
fn by_hand() -> Layout {
    let mm = 1.0e-3;
    let n = [24, 12, 12];
    let grid = Grid {
        n,
        cell: [0.024 / 24.0, 0.012 / 12.0, 0.012 / 12.0],
        origin: [0.0; 3],
    };
    let mut keep = vec![Keep::Design; grid.cells()];
    for (c, k) in keep.iter_mut().enumerate() {
        let p = grid.centre(c);
        if ((p[0] - 12.0 * mm).powi(2) + (p[2] - 6.0 * mm).powi(2)).sqrt() <= 2.5 * mm {
            *k = Keep::Empty;
        } else if grid.at(c)[2] == 11 {
            *k = Keep::Full;
        }
    }
    let held = (0..3 * grid.nodes()).map(|i| (i / 3) % 25 == 0).collect();
    let seat: Vec<usize> = (0..grid.nodes())
        .filter(|&i| {
            let p = grid.node_place(i).map(|x| (x / mm).round());
            p[0] == 24.0 && (4.0..=8.0).contains(&p[1]) && (4.0..=8.0).contains(&p[2])
        })
        .collect();
    assert_eq!(seat.len(), 25);
    let places: Vec<[f64; 3]> = seat.iter().map(|&i| grid.node_place(i)).collect();
    let mut bearing = vec![0.0; 3 * grid.nodes()];
    let forces = spread_force(&places, [1000.0, 0.0, 0.0], Some([0.024, 0.006, 0.012]), [0.0; 3]).unwrap();
    for (&i, f) in seat.iter().zip(&forces) {
        bearing[3 * i..3 * i + 3].copy_from_slice(f);
    }
    // 100 N over 24 x 12 faces, a quarter of each to its nodes
    let mut both = bearing.clone();
    for i in 0..grid.nodes() {
        let p = grid.node_place(i).map(|x| (x / mm).round());
        if p[2] == 12.0 {
            let half = |x: f64, end: f64| if x == 0.0 || x == end { 0.5 } else { 1.0 };
            both[3 * i + 2] -= 100.0 / 288.0 * half(p[0], 24.0) * half(p[1], 12.0);
        }
    }
    let problem = Problem {
        grid,
        keep,
        held,
        // in the order of the names
        cases: vec![
            LoadCase {
                weight: 1.0,
                force: both,
            },
            LoadCase {
                weight: 2.0,
                force: bearing,
            },
        ],
        youngs_modulus: 200.0e9,
        poisson_ratio: 0.3,
        volume_share: 0.4,
        smallest_wall: 3.0 * mm,
    };
    Layout::new(
        problem,
        Options {
            rounds: 12,
            ..Options::default()
        },
    )
    .unwrap()
}

#[test]
fn c1_a_case_file_against_the_library() {
    let dir = scratch("c1");
    let lines: Rc<RefCell<Vec<(String, Value)>>> = Rc::default();
    let sink = lines.clone();
    let r = watching(
        move |l| sink.borrow_mut().push((l.text.clone(), l.value.clone())),
        || run(&dir, &format!("{BLOCK}{LAYOUT}")),
    );
    let lines = lines.take();
    println!("C1 {}\nC1 {}", lines[0].0, lines[12].0);
    assert_eq!(lines.len(), 13);
    assert!(lines[0].0.contains("12 rounds: about ") && lines[0].0.contains(" GB"));
    assert!(lines[0].1["seconds_left"].as_f64().unwrap() > 0.0);
    assert!(lines[12].0.contains("round 12 of 12") && lines[12].0.contains("about 0 s left"));

    let layout = by_hand();
    let theirs = r.setup.layout.as_ref().unwrap();
    assert_eq!(theirs.case_names, ["press", "pull"]);
    let (ours, p) = (layout.problem(), theirs.layout.problem());
    assert_eq!(ours.keep, p.keep);
    assert_eq!(ours.held, p.held);
    let force = |c: &LoadCase| c.force.clone();
    let off = ours.cases.iter().zip(&p.cases).flat_map(|(a, b)| {
        let pairs = force(a).into_iter().zip(force(b));
        pairs.map(|(a, b)| (a - b).abs()).collect::<Vec<_>>()
    });
    let off = off.fold(0.0f64, f64::max);
    // the forces of the surface come from its integration and not from the count of the faces
    println!("C1 the forces differ by {off:.2e} N");
    assert!(off < 1e-9);
    // with the forces of the case the library gives the bits of the run
    let mut same = ours.clone();
    same.cases = p.cases.clone();
    same.grid = p.grid;
    let library = Layout::new(same, *layout.options()).unwrap();
    let mut state = library.start();
    for _ in 0..12 {
        library.round(&mut state).unwrap();
    }
    assert!(state.x == r.state.x, "the numbers of the cells");
    assert!(!r.stopped);

    let written: Vec<&str> = r
        .written
        .iter()
        .map(|p| p.file_name().unwrap().to_str().unwrap())
        .collect();
    assert_eq!(written, ["layout.state", "result.vtu", "report.json"]);
    let report: Value = serde_json::from_str(&std::fs::read_to_string(dir.join("report.json")).unwrap()).unwrap();
    assert_eq!(report, r.report);
    let l = &report["layout"];
    println!("C1 {l:#}");
    assert_eq!(l["rounds"], 12);
    assert_eq!(l["ended"], "rounds");
    assert_eq!(l["cases"]["pull"]["weight"], 2.0);
    assert_eq!(l["cases"]["pull"]["carried"], r.outcome.connected[1]);
    let share = l["volume_share"].as_f64().unwrap();
    assert!((share / 0.4 - 1.0).abs() < 1e-3, "{share}");
    let mass = l["mass"].as_f64().unwrap();
    assert!((mass / (l["volume"].as_f64().unwrap() * 7850.0) - 1.0).abs() < 1e-12);
    assert!(l["weighted_compliance"].as_f64() > l["weighted_compliance_of_the_full_block"].as_f64());
    assert!(report["warnings"][0]
        .as_str()
        .unwrap()
        .contains("the start of a design and not a finished part"));
    let vtu = std::fs::read_to_string(dir.join("result.vtu")).unwrap();
    assert!(vtu.contains("Name=\"density\""));
}

/// The box from `lo` to `hi` as an ASCII STL in millimetres.
fn stl_box(lo: [f64; 3], hi: [f64; 3], open: bool) -> String {
    let p = |i: usize| [0, 1, 2].map(|a| if i >> a & 1 == 1 { hi[a] } else { lo[a] });
    let faces = [
        [0, 2, 3],
        [0, 3, 1],
        [4, 5, 7],
        [4, 7, 6],
        [0, 1, 5],
        [0, 5, 4],
        [2, 6, 7],
        [2, 7, 3],
        [0, 4, 6],
        [0, 6, 2],
        [1, 3, 7],
        [1, 7, 5],
    ];
    let mut out = "solid box\n".to_string();
    for f in &faces[usize::from(open)..] {
        out += "facet normal 0 0 0\nouter loop\n";
        for &i in f {
            let v = p(i);
            let _ = writeln!(out, "vertex {} {} {}", v[0], v[1], v[2]);
        }
        out += "endloop\nendfacet\n";
    }
    out + "endsolid box\n"
}

#[test]
fn p1_a_closed_surface_as_a_place_and_r1_going_on() {
    let dir = scratch("p1");
    std::fs::write(
        dir.join("hull.stl"),
        stl_box([-1.0, 2.5, -1.0], [30.0, 9.5, 30.0], false),
    )
    .unwrap();
    let text = format!(
        "{BLOCK}{LAYOUT}\n[layout.empty.around]\nby = \"surface_file\"\nfile = \"hull.stl\"\nunit = \"mm\"\noutside = true\n"
    );
    // the load on the whole top would stand on empty cells
    let text = text
        .replace(
            "kind = \"surface_force\"\nset = \"zmax\"",
            "kind = \"nodal_force\"\nset = \"seat\"",
        )
        .replace("rounds = 12", "rounds = 10");
    let whole = run(&dir, &text);
    let p = whole.setup.layout.as_ref().unwrap().layout.problem();
    for c in 0..p.keep.len() {
        let j = p.grid.at(c)[1];
        // the centres at 2.5 mm and 9.5 mm lie on the faces of the hull, and may belong to either side
        if !(2..=9).contains(&j) {
            assert_eq!(p.keep[c], Keep::Empty);
            assert_eq!(whole.outcome.densities.part[c], 0.0);
        } else if (3..=8).contains(&j) && p.grid.at(c)[2] == 11 {
            assert_eq!(p.keep[c], Keep::Full);
            assert_eq!(whole.outcome.densities.part[c], 1.0);
        }
    }

    // the state of a run that was cut off after 4 rounds, made by the library: the case goes on to the same bits
    let layout = &whole.setup.layout.as_ref().unwrap().layout;
    let mut early = layout.start();
    for _ in 0..4 {
        layout.round(&mut early).unwrap();
    }
    let kept = std::fs::read(dir.join("layout.state")).unwrap();
    let end = kept.iter().position(|&b| b == b'\n').unwrap();
    let mut head: Value = serde_json::from_slice(&kept[..end]).unwrap();
    head["round"] = 4.into();
    head["history"].as_array_mut().unwrap().truncate(4);
    let mut bytes = head.to_string().into_bytes();
    bytes.push(b'\n');
    let numbers = early.x.iter().chain(early.displacements.iter().flatten());
    numbers.for_each(|x| bytes.extend_from_slice(&x.to_le_bytes()));
    std::fs::write(dir.join("early.state"), &bytes).unwrap();
    let on = text.replace("rounds = 10", "rounds = 10\ncontinue_from = \"early.state\"");
    let on = run(&dir, &on);
    assert!(on.state.x == whole.state.x && on.state.history == whole.state.history);
    assert_eq!(std::fs::read(dir.join("layout.state")).unwrap(), kept, "the last state");

    // with all rounds done only the files are written
    let done = text.replace("rounds = 10", "rounds = 10\ncontinue_from = \"layout.state\"");
    assert!(run(&dir, &done).outcome == whole.outcome);
    // another case, a file that is cut off, and one of another kind
    let refused = |text: &str| -> String {
        let e = SolidCase::parse_toml_in(text, &dir).unwrap().build().unwrap_err();
        assert_eq!(e[0].path, "layout.continue_from");
        e[0].message.clone()
    };
    assert!(refused(&done.replace("0.4", "0.41")).contains("belongs to another block"));
    std::fs::write(dir.join("early.state"), &bytes[..bytes.len() - 8]).unwrap();
    let cut = text.replace("rounds = 10", "rounds = 10\ncontinue_from = \"early.state\"");
    assert!(refused(&cut).contains("cut off"));
    let other = cut.replace("early.state", "hull.stl");
    assert!(refused(&other).contains("is not a file of the kind"));
}

#[test]
fn c1_the_example_of_the_documentation() {
    let doc = include_str!("../../../docs/solid-case-file.md").replace('\r', "");
    let part = doc.split("## A part cut out of a block by its loads\n").nth(1).unwrap();
    let text = part.split("```toml\n").nth(1).unwrap().split("```").next().unwrap();
    let setup = SolidCase::parse_toml_in(text, Path::new("."))
        .and_then(|c| c.build())
        .unwrap_or_else(|d| panic!("{d:?}"));
    let own = setup.layout.unwrap();
    assert_eq!(own.case_names, ["one", "two"]);
    assert_eq!(own.layout.problem().keep.len(), 48 * 24 * 24);
}

#[test]
fn x1_every_refusal_at_its_key() {
    let dir = scratch("x1");
    std::fs::write(dir.join("open.stl"), stl_box([0.0; 3], [9.0; 3], true)).unwrap();
    let good = format!("{BLOCK}{LAYOUT}");
    let load = "kind = \"surface_force\"\nset = \"zmax\"\nforce = [0.0, 0.0, -100.0]";
    let changed = |from: &str, to: &str| {
        assert!(good.contains(from), "{from}");
        good.replacen(from, to, 1)
    };
    let with = |more: &str| format!("{good}\n{more}\n");
    let cases: Vec<(String, &str, &str)> = vec![
        (
            with("[analysis]\ntype = \"static\""),
            "analysis",
            "does not apply with [layout]",
        ),
        (
            with("[solver]\nmethod = \"cg\""),
            "solver",
            "does not apply with [layout]",
        ),
        (
            with("[buckling]\nfactors = 1"),
            "buckling",
            "does not apply with [layout]",
        ),
        (
            with("[mass_properties]\nsets = [\"all\"]"),
            "mass_properties",
            "does not apply",
        ),
        (
            changed("[mesh]", "[mesh]\nelement = \"tet4\""),
            "mesh",
            "needs a box of hex8",
        ),
        (
            changed("[24, 12, 12]", "[24, 4, 12]"),
            "mesh.divisions",
            "at most twice the shortest",
        ),
        (
            with("[materials.other]\nyoungs_modulus = 1e9\npoisson_ratio = 0.3"),
            "materials.steel",
            "takes one material",
        ),
        (
            changed("density = 7850.0", "formulation = \"bbar\""),
            "materials.steel.formulation",
            "does not apply",
        ),
        (
            changed(
                "components = [\"x\", \"y\", \"z\"]",
                "components = [\"x\", \"y\", \"z\"]\nvalue = 1e-5",
            ),
            "constraints.wall.value",
            "held places only",
        ),
        (
            changed(load, "kind = \"gravity\"\nacceleration = [0.0, 0.0, -9.81]"),
            "loads.push.kind",
            "does not take it yet",
        ),
        (
            changed("[loads.push]", "[loads.bearing]"),
            "layout.forces.bearing",
            "this name already",
        ),
        (
            changed("volume_share = 0.4", "volume_share = 1.0"),
            "layout.volume_share",
            "below 1",
        ),
        (
            changed("smallest_wall = \"3 mm\"", ""),
            "layout.smallest_wall",
            "required",
        ),
        (
            changed("\"3 mm\"", "\"2.5 mm\""),
            "layout.smallest_wall",
            "less than 3 cells",
        ),
        (changed("rounds = 12", "rounds = 3"), "layout.rounds", ""),
        (
            changed("set = \"seat\"", "set = \"chair\""),
            "layout.forces.bearing.set",
            "does not exist",
        ),
        (
            changed("force = [\"1 kN\", 0.0, 0.0]", "force = [1.0]"),
            "layout.forces.bearing.force",
            "3 finite",
        ),
        (
            changed("loads = [\"bearing\"]", "loads = [\"none\"]"),
            "layout.cases.pull.loads",
            "does not exist",
        ),
        (
            changed("loads = [\"push\", \"bearing\"]", "loads = [\"bearing\"]"),
            "layout.cases",
            "is in no case",
        ),
        (
            changed("weight = 2.0", "weight = 0.0"),
            "layout.cases.pull.weight",
            "above 0",
        ),
        (changed("radius = 0.0025", ""), "layout.empty.bore.radius", "required"),
        (
            changed("radius = 0.0025", "radius = 0.0025\nunit = \"mm\""),
            "layout.empty.bore.unit",
            "applies to by",
        ),
        (
            changed("box_max = [0.024, 0.012, 0.012]", ""),
            "layout.full.lid.box_max",
            "3 lengths",
        ),
        (
            changed("box_max = [0.024, 0.012, 0.012]", "box_max = [0.024, 0.012, 0.0112]"),
            "layout.full.lid",
            "no cell",
        ),
        (
            with("[layout.empty.hull]\nby = \"surface_file\"\nfile = \"open.stl\"\nunit = \"mm\""),
            "layout.empty.hull.file",
            "not closed",
        ),
        (
            with("[layout.empty.hull]\nby = \"surface_file\"\nfile = \"open.stl\""),
            "layout.empty.hull.unit",
            "required",
        ),
        (
            changed("components = [\"x\", \"y\", \"z\"]", "components = [\"x\", \"y\"]"),
            "layout",
            "can move",
        ),
        (
            changed("volume_share = 0.4", "volume_share = 0.05"),
            "layout",
            "volume share allows",
        ),
        (
            with("[layout.empty.end]\nbox_min = [0.02, 0.0, 0.0]\nbox_max = [0.024, 0.012, 0.012]"),
            "layout",
            "all cells are empty",
        ),
    ];
    for (text, key, part) in cases {
        let found = SolidCase::parse_toml_in(&text, &dir).and_then(|c| c.build().map(|_| ()));
        let errs = found.expect_err(key);
        let hit = errs.iter().any(|e| e.path == key && e.message.contains(part));
        println!(
            "X1 {key}: {:?}",
            errs.iter().map(|e| (&e.path, &e.message)).collect::<Vec<_>>()
        );
        assert!(hit, "{key} '{part}': {errs:?}");
    }
    // the files that a caller confines
    let text = with("[layout.empty.hull]\nby = \"surface_file\"\nfile = \"../a.stl\"\nunit = \"mm\"");
    let text = text.replacen("rounds = 12", "rounds = 12\ncontinue_from = \"../b.state\"", 1);
    let files = SolidCase::parse_toml_in(&text, &dir).unwrap().speed_history_files();
    assert_eq!(
        files,
        [
            ("layout.continue_from".to_string(), "../b.state".to_string()),
            ("layout.empty.hull.file".to_string(), "../a.stl".to_string()),
        ]
    );
}
