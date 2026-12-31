//! F-1662 (ADR 1744): `[growth]`, a surface of a solid moves until its stress is even. The checks are those of the ADR.

mod holed_plate;

use holed_plate::{case, folder, on_written, pull, Plate, WIDE};
use rcfd_api::solid_case::{run_solid_case_any, watching, CaseRun, GrowthRun, SolidCase};
use rcfd_fem::SolidMesh;
use serde_json::Value;
use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

const S: f64 = 1.0e6;
const HOLE: &str = "[growth]\nsurface = \"hole\"\n";

fn growth(more: &str) -> String {
    case([2.0 * S, S], &format!("{HOLE}{more}"))
}

/// Runs `text` in `dir` with its files in `dir/out`.
fn run(dir: &Path, out: &str, text: &str) -> GrowthRun {
    let file = dir.join(format!("{out}.toml"));
    std::fs::write(&file, text).unwrap();
    let to = dir.join(out);
    std::fs::create_dir_all(&to).unwrap();
    match run_solid_case_any(&file, Some(&to)) {
        Ok(CaseRun::Growth(r)) => *r,
        Ok(r) => panic!("not a growth: {}", r.analysis().0),
        Err(e) => panic!("{e:?}"),
    }
}

fn first_mesh(dir: &Path) -> SolidMesh {
    SolidCase::parse_toml_in(&case([S, S], ""), dir)
        .unwrap()
        .mesh_with_sets()
        .unwrap()
}

fn mesh_of(r: &GrowthRun) -> &SolidMesh {
    r.setup.model.mesh()
}

fn hole(mesh: &SolidMesh) -> Vec<usize> {
    mesh.surface_set_nodes("hole").unwrap()
}

/// The half axes of the hole.
fn axes(mesh: &SolidMesh) -> [f64; 2] {
    let x = mesh.nodes();
    let least = |k: usize| {
        let on = hole(mesh).into_iter().filter(|&n| x[n][1 - k] == 0.0).map(|n| x[n][k]);
        on.fold(f64::INFINITY, f64::min)
    };
    [least(0), least(1)]
}

fn at(v: &Value, path: &str) -> f64 {
    v.pointer(path)
        .and_then(Value::as_f64)
        .unwrap_or_else(|| panic!("{path} of {v}"))
}

fn far(r: &GrowthRun, first: &SolidMesh) -> f64 {
    let d = |n: usize| -> f64 {
        let (a, b) = (mesh_of(r).nodes()[n], first.nodes()[n]);
        (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f64>().sqrt()
    };
    hole(first).into_iter().map(d).fold(0.0, f64::max)
}

fn summary(name: &str, r: &GrowthRun) {
    let g = &r.report["growth"];
    println!(
        "{name}: ended {} after {}; first {}; last {}; radius {}; wall {}; move {}",
        g["ended"], g["rounds"], g["first"], g["last"], g["smallest_radius"], g["smallest_wall"], g["largest_move"]
    );
}

/// E1 to E3 with B1, M1 and P1: the round hole under tension of 2 to 1 becomes the ellipse of 2 to 1.
#[test]
fn e_a_round_hole_becomes_the_ellipse_of_even_stress() {
    let dir = folder("ellipse", WIDE);
    let text = growth("");
    let lines = Rc::new(RefCell::new(Vec::new()));
    let kept = lines.clone();
    let r = watching(move |l| kept.borrow_mut().push(l.clone()), || run(&dir, "one", &text));
    summary("E", &r);
    let g = &r.report["growth"];
    let (first, last) = (at(g, "/first/largest_stress") / S, at(g, "/last/largest_stress") / S);
    let [a, b] = axes(mesh_of(&r));
    println!("E1 {first} for 5, E2 {last} for 3, E3 {a} / {b} = {} for 2", a / b);
    assert!((first / 5.0 - 1.0).abs() <= 0.05, "E1 {first}");
    assert!((last / 3.0 - 1.0).abs() <= 0.05, "E2 {last}");
    assert!((a / b / 2.0 - 1.0).abs() <= 0.05, "E3 {}", a / b);
    // the straight edges off the hole leave a last few percent that no round takes away
    assert!(g["ended"] == "even" || g["ended"] == "no_better", "{}", g["ended"]);
    assert!(!r.stopped);

    // P1: a line for each round, and what the report has
    let rounds = g["rounds"].as_u64().unwrap();
    let own: Vec<_> = lines
        .borrow()
        .iter()
        .filter(|l| l.value["stage"] == "growth")
        .cloned()
        .collect();
    assert_eq!(own.len() as u64, rounds + 1);
    assert!(own[0].value["bytes"].as_u64().unwrap() > 0);
    for (k, l) in own.iter().enumerate().skip(1) {
        assert_eq!(
            (l.value["round"].as_u64(), l.value["rounds"].as_u64()),
            (Some(k as u64), Some(30))
        );
        assert!(l.value["seconds_left"].as_f64().is_some());
        assert_eq!(l.value["largest_stress"], g["history"][k - 1]["largest_stress"]);
        assert!(
            l.text.starts_with(&format!("growth: round {k} of 30: largest stress ")),
            "{}",
            l.text
        );
    }
    assert_eq!(g["history"].as_array().unwrap().len() as u64, rounds);
    assert_eq!(
        (g["rounds_asked"].as_u64(), g["by"].as_str()),
        (Some(30), Some("von_mises"))
    );
    assert_eq!(r.report["analysis"], "growth");
    assert!(r.report["warnings"][0]
        .as_str()
        .unwrap()
        .contains("not a proof of strength"));

    // B1: again; the number of threads is tried with the program
    let again = run(&dir, "two", &text);
    let read = |out: &str, name: &str| std::fs::read(dir.join(out).join(name)).unwrap();
    for name in ["growth.state", "growth.rcfdmesh", "r.vtu"] {
        assert!(read("one", name) == read("two", name), "{name} is not the same");
    }
    assert_eq!(mesh_of(&r).nodes(), mesh_of(&again).nodes());

    // M1: the case without the table on the mesh that was written
    let file = dir.join("plain.toml");
    std::fs::write(&file, on_written(&case([2.0 * S, S], ""), "one")).unwrap();
    let Ok(CaseRun::Solid(plain)) = run_solid_case_any(&file, Some(&dir)) else {
        panic!("the written mesh does not solve")
    };
    let (a, b) = (
        at(&plain.report, "/stress/von_mises_max"),
        at(g, "/last/largest_stress"),
    );
    println!("M1 {a} and {b}");
    assert!((a / b - 1.0).abs() <= 1e-9);
}

/// T1, T2: two states that need different shapes give one that serves both better than the round hole and than the ellipse
/// for one of them.
#[test]
fn t_two_states_give_a_shape_for_both() {
    let dir = folder("states", WIDE);
    let other = pull("less", "right", [S, 0.0]) + &pull("more", "top", [0.0, 2.0 * S]);
    let cases =
        "[growth.cases.one]\nloads = [\"along\", \"across\"]\n[growth.cases.two]\nloads = [\"less\", \"more\"]\n";
    let r = run(&dir, "both", &(growth(cases) + &other));
    summary("T", &r);
    let g = &r.report["growth"];
    let (first, last) = (at(g, "/first/largest_stress"), at(g, "/last/largest_stress"));
    println!("T1 {last} for {first} of the round hole");
    assert!(last < 0.95 * first, "T1 {}", last / first);
    for c in ["one", "two"] {
        assert!(at(&r.report, &format!("/cases/{c}/von_mises_max")) <= at(&r.report, "/stress/von_mises_max"));
    }

    // the ellipse for the first state, held as it is under both
    let ellipse = run(&dir, "ellipse", &growth(""));
    let held = on_written(
        &case([2.0 * S, S], &format!("{HOLE}rounds = 1\n{cases}{other}")),
        "ellipse",
    );
    let of_one = run(&dir, "ellipse_under_both", &held);
    let one = at(&of_one.report, "/growth/first/largest_stress");
    println!(
        "T2 {last} for {one} of the ellipse for one state, whose rounds were {}",
        ellipse.report["growth"]["rounds"]
    );
    assert!(last < one, "T2");
}

/// L1, L3, L4, L5: the largest move, the smallest radius, the volume and the nodes that stay.
#[test]
fn l_every_limit_is_held() {
    let dir = folder("limits", WIDE);
    let first = first_mesh(&dir);

    let r = run(&dir, "move", &growth("largest_move = 0.2\nrounds = 12\n"));
    summary("L1", &r);
    let d = far(&r, &first);
    assert!(d <= 0.2 * (1.0 + 1e-12) && d > 0.199, "L1 {d}");
    assert!(at(&r.report, "/growth/last/held_places") > 0.0);

    let r = run(&dir, "radius", &growth("smallest_radius = 0.5\n"));
    summary("L3", &r);
    let least = at(&r.report, "/growth/smallest_radius/value");
    assert!((0.5..=0.55).contains(&least), "L3 {least}");
    let ellipse = 0.36;
    assert!(least > 1.3 * ellipse, "the limit is at work");

    let r = run(&dir, "volume", &growth("keep_volume = true\nrounds = 12\n"));
    summary("L4", &r);
    let volume = |m: &SolidMesh| -> f64 { (0..m.n_elements()).map(|e| m.element_volume(e)).sum() };
    let (v, w) = (volume(&first), volume(mesh_of(&r)));
    println!("L4 {v} and {w}: {:e}", w / v - 1.0);
    assert!((w / v - 1.0).abs() <= 1e-9, "L4");
    assert!(far(&r, &first) > 0.1, "it moved");

    let r = run(&dir, "stay", &growth("stay = [\"back\"]\nrounds = 3\n"));
    summary("L5", &r);
    let back = first.surface_set_nodes("back").unwrap();
    assert!(back
        .iter()
        .all(|&n| mesh_of(&r).nodes()[n].map(f64::to_bits) == first.nodes()[n].map(f64::to_bits)));
    assert!(far(&r, &first) > 0.01, "the others moved");
}

/// L2: a wall between the hole and the edge of a narrow plate keeps its thickness. G1: a first mesh under a limit.
#[test]
fn l2_g1_the_smallest_wall_and_a_first_mesh_that_breaks_a_limit() {
    let narrow = Plate {
        half: 2.0,
        thick: 0.2,
        cells: [24, 10],
    };
    let dir = folder("wall", narrow);
    let r = run(&dir, "wall", &growth("smallest_wall = 0.8\n"));
    summary("L2", &r);
    let least = at(&r.report, "/growth/smallest_wall/value");
    let [a, _] = axes(mesh_of(&r));
    println!("L2 {least}, and {} on the axis", 2.0 - a);
    assert!(
        (0.8..=0.88).contains(&least) && 2.0 - a >= 0.8 * (1.0 - 1e-12),
        "L2 {least}"
    );

    for (key, value, of) in [("smallest_wall", 1.2, "wall"), ("smallest_radius", 1.2, "radius")] {
        let text = growth(&format!("{key} = {value}\n"));
        let e = SolidCase::parse_toml_in(&text, &dir).unwrap().build().unwrap_err();
        assert_eq!(e.len(), 1, "{e:?}");
        assert_eq!(e[0].path, format!("growth.{key}"), "{of}");
        assert!(
            e[0].message.contains("the first mesh has ") && e[0].message.contains(" at node "),
            "{}",
            e[0].message
        );
    }
}

/// C1: a target far below the stress spoils a cell; the run ends with its place and what it writes is good.
#[test]
fn c1_a_cell_that_would_turn_over_ends_the_run() {
    let dir = folder("cell", WIDE);
    let r = run(&dir, "cell", &growth(&format!("target = {S:?}\n")));
    summary("C1", &r);
    let g = &r.report["growth"];
    assert_eq!(g["ended"], "cell");
    let round = g["rounds"].as_u64().unwrap() + 1;
    assert_eq!(g["cell"]["round"].as_u64(), Some(round));
    let cell = g["cell"]["element"].as_u64().unwrap();
    let said = r.report["warnings"][1].as_str().unwrap();
    println!("C1 {said}");
    assert!(
        said.starts_with(&format!("Round {round} would spoil cell {cell} at [")),
        "{said}"
    );
    assert!(
        at(g, "/cell/position/0").hypot(at(g, "/cell/position/1")) < 2.0,
        "near the hole"
    );
    let written = rcfd_io::native_mesh::read_file(dir.join("cell/growth.rcfdmesh"))
        .unwrap()
        .solid
        .unwrap();
    assert_eq!(written.nodes(), mesh_of(&r).nodes());
    for e in 0..written.n_elements() {
        assert!(written.jacobians_at_nodes(e).iter().all(|j| *j > 0.0), "cell {e}");
    }
}

/// F1, F2: the safety against fatigue between nothing and the full load.
#[test]
fn f_the_safety_against_fatigue_becomes_even() {
    let dir = folder("fatigue", WIDE);
    let text = growth("by = \"fatigue\"\n")
        + "[fatigue]\nfrequency = 10.0\nfatigue_strength = 900.0e6\nfatigue_exponent = -0.1\nultimate_strength = 600.0e6\n\
           design_life = 1.0e7\n[fatigue.states]\noff = []\non = [\"along\", \"across\"]\n";
    let r = run(&dir, "safety", &text);
    summary("F", &r);
    let (first, last) = (
        at(&r.report, "/growth/first/smallest_safety"),
        at(&r.report, "/growth/last/smallest_safety"),
    );
    println!("F1 {first} to {last}: {}", last / first);
    assert!(last / first >= 1.5, "F1");
    let vtu = std::fs::read_to_string(dir.join("safety/r.vtu")).unwrap();
    let of = |name: &str| -> Vec<f64> {
        let begin = vtu.find(&format!("Name=\"{name}\"")).unwrap();
        let text = &vtu[begin + vtu[begin..].find('>').unwrap() + 1..];
        text[..text.find('<').unwrap()]
            .split_whitespace()
            .map(|x| x.parse().unwrap())
            .collect()
    };
    let safety = of("safety_factor");
    let own: Vec<f64> = hole(mesh_of(&r)).into_iter().map(|n| safety[n]).collect();
    let (least, most) = own
        .iter()
        .fold((f64::INFINITY, 0.0f64), |(a, b), s| (a.min(*s), b.max(*s)));
    println!("F2 {least} to {most}: {}", most / least);
    assert!(most / least <= 1.08, "F2");
    assert!((least / last - 1.0).abs() < 1e-9);
}

/// S1, S2: a run goes on from its state with the same bits; a state of another case or a cut one is refused by name.
#[test]
fn s_a_run_goes_on_from_its_state() {
    let dir = folder("state", WIDE);
    let whole = run(&dir, "whole", &growth("rounds = 5\neven_within = 0.001\n"));
    let part = run(&dir, "part", &growth("rounds = 2\n"));
    assert_eq!(
        (&part.report["growth"]["ended"], &part.report["growth"]["rounds"]),
        (&"rounds".into(), &2.into())
    );
    let on = |more: &str| {
        growth(&format!(
            "continue_from = \"part/growth.state\"\neven_within = 0.001\n{more}"
        ))
    };
    let r = run(&dir, "on", &on("rounds = 5\n"));
    let read = |out: &str, name: &str| std::fs::read(dir.join(out).join(name)).unwrap();
    for name in ["growth.state", "growth.rcfdmesh", "r.vtu"] {
        assert!(read("whole", name) == read("on", name), "S1 {name}");
    }
    assert_eq!(whole.report["growth"], r.report["growth"]);

    let refused = |text: &str, what: &str| {
        let e = SolidCase::parse_toml_in(text, &dir).unwrap().build().unwrap_err();
        assert_eq!(e[0].path, "growth.continue_from", "{e:?}");
        assert!(e[0].message.contains(what), "{what}: {}", e[0].message);
    };
    refused(
        &on("rounds = 5\n").replace("2000000.0", "2100000.0"),
        "[loads] is not the same",
    );
    refused(&on("smoothing = 0.2\n"), "[growth] is not the same");
    refused(
        &on("").replace("youngs_modulus = 2.0e11", "youngs_modulus = 2.1e11"),
        "[materials] is not the same",
    );
    let state = read("part", "growth.state");
    std::fs::write(dir.join("part/growth.state"), &state[..state.len() - 8]).unwrap();
    refused(&on(""), "is cut off");
    std::fs::write(dir.join("part/growth.state"), "no state").unwrap();
    refused(&on(""), "is not a file of the kind rcfd-growth-state/1");
    std::fs::write(dir.join("part/growth.state"), &state).unwrap();
    let smaller = Plate {
        cells: [24, 23],
        ..WIDE
    };
    std::fs::write(dir.join("plate.msh"), smaller.msh()).unwrap();
    refused(&on(""), "the mesh is not the same");
}

/// X1: what does not go with the table is refused at its key.
#[test]
fn x1_the_refusals_name_their_keys() {
    let small = Plate {
        half: 4.0,
        thick: 0.5,
        cells: [4, 3],
    };
    let dir = folder("refusals", small);
    let fatigue =
        "[fatigue]\nfrequency = 10.0\nfatigue_strength = 900.0e6\nfatigue_exponent = -0.1\nultimate_strength = \
                   600.0e6\ndesign_life = 1.0e7\n[fatigue.states]\noff = []\non = [\"along\", \"across\"]\n";
    let plain = |more: &str| case([S, S], more);
    let build = |text: &str| SolidCase::parse_toml_in(text, &dir).and_then(|c| c.build().map(|_| ()));
    assert_eq!(build(&growth("")), Ok(()));
    let list = [
        (plain("[growth]\nrounds = 3\n"), "growth.surface", "required"),
        (
            plain("[growth]\nsurface = \"none\"\n"),
            "growth.surface",
            "does not exist (surface sets: ",
        ),
        (growth("stay = [\"none\"]\n"), "growth.stay", "does not exist"),
        (
            growth("stay = [\"hole\"]\n"),
            "growth.surface",
            "none of its nodes can move",
        ),
        (growth("target = -1.0\n"), "growth.target", "above 0"),
        (
            growth("target = 1.0\nkeep_volume = true\n"),
            "growth.target",
            "keep_volume",
        ),
        (
            growth("target_safety = 2.0\n"),
            "growth.target_safety",
            "goes with growth.by",
        ),
        (growth("even_within = 1.5\n"), "growth.even_within", "below 1"),
        (growth("smallest_wall = -1.0\n"), "growth.smallest_wall", "0 or more"),
        (growth("largest_move = -1.0\n"), "growth.largest_move", "0 or more"),
        (growth("rounds = 0\n"), "growth.rounds", ""),
        (growth("colour = 1\n"), "growth.colour", "unknown setting"),
        (growth("by = \"fatigue\"\n"), "growth.by", "[fatigue]"),
        (
            growth("by = \"fatigue\"\n") + &fatigue.replace("design_life = 1.0e7\n", ""),
            "growth.by",
            "design_life",
        ),
        (growth("") + fatigue, "fatigue", "goes with growth.by"),
        (
            growth("[growth.cases.a]\nloads = [\"along\"]\n"),
            "growth.cases",
            "load 'across' is in no case",
        ),
        (
            growth("[growth.cases.a]\nloads = [\"up\"]\n"),
            "growth.cases.a.loads",
            "load 'up' does not exist",
        ),
        (
            growth("[growth.cases.a]\nloads = []\n"),
            "growth.cases.a.loads",
            "required",
        ),
        (
            growth("[stress_error]\nlimit = 0.1\n"),
            "stress_error",
            "does not apply with [growth]",
        ),
        (growth("[nonlinear]\n"), "nonlinear", "does not apply with [growth]"),
        (
            growth("[mass_properties]\nsets = [\"plate\"]\n"),
            "mass_properties",
            "does not apply with [growth]",
        ),
        (growth("[analysis]\ntype = \"modal\"\n"), "growth", "modal"),
        (
            growth("continue_from = \"none.state\"\n"),
            "growth.continue_from",
            "cannot read",
        ),
    ];
    for (text, key, what) in list {
        let e = build(&text).expect_err(key);
        assert!(
            e.iter().any(|d| d.path == key && d.message.contains(what)),
            "{key}, {what}: {e:?}"
        );
    }
}
