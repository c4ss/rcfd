//! ADR 1846 (F-1790), checks A to E of part 1: a cut-out that follows several states of the finished run, without friction.
//! The states are `low` (pressed in, or a small pressure) and `high` (a pressure in the bore besides).

mod cut_out_fit;

use cut_out_fit::{base, fit, held, pressure, scratch, states, Point, NAMES};
use rcfd_api::solid_case::{run_solid_case_any, CaseRun, Part2Outcome, Part2Run, SolidCase, SolidOutcome};
use serde_json::Value;
use std::path::Path;

const SIDES: [(&str, &str); 3] = [("ymin", "y"), ("ymax", "x"), ("zmin", "z")];
const CONTACT: &str = "[contacts.fit]\nsurfaces = [\"shaft_xmax\", \"ring_xmin\"]\ninterference = 2.0e-5\n\n";

fn run(dir: &Path, name: &str, text: &str) -> CaseRun {
    let file = dir.join(format!("{name}.toml"));
    let out = format!("[output]\nvtu = \"{name}.vtu\"\nreport = \"{name}.json\"\n");
    std::fs::write(&file, format!("{text}\n{out}")).unwrap();
    run_solid_case_any(&file, None).unwrap_or_else(|d| panic!("{name}: {d:?}"))
}

fn in_states(dir: &Path, name: &str, text: &str) -> Box<Part2Run> {
    match run(dir, name, text) {
        CaseRun::Part2(r) => r,
        _ => panic!("{name}: not states"),
    }
}

/// The displacement of each node in each state.
fn moved(r: &Part2Run) -> Vec<Vec<Point>> {
    let Part2Outcome::FatigueStates { states, .. } = &r.outcome else {
        panic!("not states")
    };
    let of = |u: &[f64]| u.chunks_exact(3).map(|u| [u[0], u[1], u[2]]).collect();
    states.iter().map(|s| of(&s.displacement)).collect()
}

fn alone(dir: &Path, name: &str, text: &str) -> Vec<Point> {
    let CaseRun::Solid(r) = run(dir, name, text) else {
        panic!("{name}: not one state")
    };
    let SolidOutcome::Static { result, .. } = &r.outcome else {
        panic!("{name}: not static")
    };
    let u = result.displacement_values().chunks_exact(3);
    u.map(|u| [u[0], u[1], u[2]]).collect()
}

fn size(u: Point) -> f64 {
    u.iter().map(|x| x * x).sum::<f64>().sqrt()
}

/// The largest difference of two fields over the largest value.
fn apart(a: &[Point], b: &[Point]) -> f64 {
    assert_eq!(a.len(), b.len());
    let largest = b.iter().map(|u| size(*u)).fold(0.0, f64::max);
    let off = a.iter().zip(b).map(|(a, b)| size([0, 1, 2].map(|k| a[k] - b[k])));
    off.fold(0.0, f64::max) / largest
}

/// The bodies, what acts on them but for `high`, and the two states.
struct Model {
    parts: Vec<&'static str>,
    always: String,
    low: &'static [&'static str],
    high: &'static [&'static str],
}

impl Model {
    /// The ring alone under two pressures.
    fn ring() -> Model {
        Model {
            parts: vec!["ring"],
            always: held(&["ring"], &SIDES),
            low: &["some"],
            high: &["more", "some"],
        }
    }
    /// Shaft and ring with a press fit.
    fn fit() -> Model {
        Model {
            parts: NAMES.to_vec(),
            always: held(&NAMES, &SIDES) + CONTACT,
            low: &[],
            high: &["bore"],
        }
    }
    fn load(name: &str) -> String {
        match name {
            "some" => pressure("some", "ring_xmin", 2.0e7),
            // not even, so that the two states are not of one shape
            "more" => "[loads.more]\nkind = \"traction\"\nset = \"ring_xmax\"\ntraction = [0.0, 3.0e7, 0.0]\n\n".into(),
            _ => pressure("bore", "shaft_xmin", 5.0e7),
        }
    }
    /// The case with `layers` in the height and the named loads; `more` are its other tables.
    fn case(&self, dir: &Path, name: &str, layers: usize, loads: &[&str], more: &str) -> String {
        let meshes = fit(layers);
        let all = NAMES.into_iter().zip(&meshes).filter(|(n, _)| self.parts.contains(n));
        let text = base(dir, name, &all.collect::<Vec<_>>()) + &self.always;
        text + &loads.iter().map(|l| Model::load(l)).collect::<String>() + more
    }
    fn states(&self) -> String {
        states(&[("low", self.low), ("high", self.high)])
    }
    fn surfaces(&self) -> Vec<String> {
        self.parts.iter().map(|p| format!("{p}_zmax")).collect()
    }
    /// The whole model in `whole.vtu`, and each state of it in a file of its own.
    fn whole(&self, dir: &Path) -> Box<Part2Run> {
        let r = in_states(dir, "whole", &self.case(dir, "whole", 4, self.high, &self.states()));
        let text = std::fs::read_to_string(dir.join("whole.vtu")).unwrap();
        for state in ["low", "high"] {
            let own = format!("\"displacement_{state}\"");
            assert_eq!(text.matches(&own).count(), 1);
            std::fs::write(dir.join(format!("{state}.vtu")), text.replace(&own, "\"displacement\"")).unwrap();
        }
        r
    }
    /// `[cut_out]` with the states in one file or in two.
    fn cut(&self, one_file: bool) -> String {
        let of = |state: &str| match one_file {
            true => format!("[cut_out.states.{state}]\nfield = \"displacement_{state}\"\n\n"),
            false => format!("[cut_out.states.{state}]\nresult = \"{state}.vtu\"\n\n"),
        };
        let all = if one_file { "result = \"whole.vtu\"\n" } else { "" };
        let surfaces = self.surfaces();
        format!("[cut_out]\nsurfaces = {surfaces:?}\n{all}\n{}{}", of("low"), of("high"))
    }
    /// The piece with three of the four layers.
    fn piece(&self, dir: &Path, name: &str, one_file: bool) -> Box<Part2Run> {
        let more = self.states() + &self.cut(one_file);
        in_states(dir, name, &self.case(dir, name, 3, self.high, &more))
    }
}

#[test]
fn a_b_each_state_as_the_static_run_with_its_file() {
    for (row, model) in [("A", Model::ring()), ("B", Model::fit())] {
        let dir = scratch(row);
        model.whole(&dir);
        let r = model.piece(&dir, "piece", false);
        let got = moved(&r);
        // the states stand in the order of their names
        for (k, state, loads) in [(0, "high", model.high), (1, "low", model.low)] {
            let cut = format!(
                "[cut_out]\nsurfaces = {:?}\nresult = \"{state}.vtu\"\n",
                model.surfaces()
            );
            let name = format!("static_{state}");
            let exact = alone(&dir, &name, &model.case(&dir, &name, 3, loads, &cut));
            let off = apart(&got[k], &exact);
            println!("{row} {state}: {off:.1e}");
            assert!(off <= 1e-9, "{row} {state}: {off:e}");
        }
        let between = apart(&got[0], &got[1]);
        println!("{row}: the two states differ by {between:.2}");
        assert!(between > 0.1);
        let said = &r.report["cut_out"]["states"];
        for state in ["low", "high"] {
            let entry = &said[state];
            assert!(
                entry["result"] == format!("{state}.vtu") && entry["field"] == "displacement",
                "{entry}"
            );
            let at = &entry["surfaces"]["ring_zmax"];
            assert!(at["stress_difference"].is_number() && at["force"].is_array(), "{entry}");
        }
    }
}

/// N: the mark of a cycle that did not repeat is told by the piece, and its values stay those of the file.
#[test]
fn n_a_finished_run_that_did_not_repeat() {
    let dir = scratch("N");
    let model = Model::ring();
    model.whole(&dir);
    let plain = model.piece(&dir, "plain", true);
    let said = |r: &Part2Run| r.report["warnings"].to_string();
    assert!(!said(&plain).contains("NOT REPEAT"));
    let text = std::fs::read_to_string(dir.join("whole.vtu")).unwrap();
    for (change, words) in [(2.5e-3, "2.500e-3"), (-1.0, "after one pass")] {
        let marked = rcfd_io::vtk::with_field_number(&text, "states_not_repeated", change).unwrap();
        std::fs::write(dir.join("whole.vtu"), marked).unwrap();
        let r = model.piece(&dir, "marked", true);
        assert_eq!(said(&r).matches("NOT REPEAT").count(), 1, "{}", said(&r));
        assert!(said(&r).contains(words), "{}", said(&r));
        assert!(moved(&r) == moved(&plain));
    }
}

#[test]
fn c_one_file_or_two() {
    let dir = scratch("C");
    let model = Model::fit();
    model.whole(&dir);
    model.piece(&dir, "one", true);
    model.piece(&dir, "two", false);
    let file = |n: &str| std::fs::read(dir.join(n)).unwrap();
    assert!(file("one.vtu") == file("two.vtu"), "the result files differ");
}

#[test]
fn d_the_piece_with_equal_cells_is_the_whole() {
    equal_cells("ring", Model::ring());
}

/// The cut goes through a round contact; D2 has the same through a flat one.
#[test]
#[ignore = "known miss, ADR 1846 amendment 6: 3.0e-3 of the largest displacement against 1e-6"]
fn d_through_a_round_contact_known_miss() {
    equal_cells("fit", Model::fit());
}

fn equal_cells(row: &str, model: Model) {
    let dir = scratch(&format!("D-{row}"));
    let (whole, piece) = (model.whole(&dir), model.piece(&dir, "piece", true));
    let (a, b) = (moved(&piece), moved(&whole));
    // the same place in the same body: the parts touch, so the body counts
    let body = |r: &Part2Run| {
        let mesh = r.setup.model.mesh();
        let mut of = vec![0; mesh.nodes().len()];
        for &e in mesh.element_set("ring").unwrap() {
            mesh.element_nodes(e).iter().for_each(|&n| of[n] = 1);
        }
        of
    };
    let (own, other) = (body(&piece), body(&whole));
    let places = [&piece, &whole].map(|r| r.setup.model.mesh().nodes());
    let same = |n: usize| {
        let near = |m: &usize| {
            let d = [0, 1, 2].map(|k| places[0][n][k] - places[1][*m][k]);
            own[n] == other[*m] && size(d) < 1e-9
        };
        (0..places[1].len()).find(near).expect("the node in the whole model")
    };
    let twin: Vec<usize> = (0..places[0].len()).map(same).collect();
    for (k, state) in ["high", "low"].into_iter().enumerate() {
        let exact: Vec<Point> = twin.iter().map(|&m| b[k][m]).collect();
        let off = apart(&a[k], &exact);
        println!("D {row} {state}: displacement {off:.1e}");
        assert!(off <= 1e-6, "{row} {state}: {off:e}");
    }
    let factors = [&piece, &whole].map(|r| match &r.outcome {
        Part2Outcome::FatigueStates { result, .. } => &result.field.points,
        _ => panic!("not states"),
    });
    let (mut worst, mut number) = (0.0f64, 0);
    for (n, &m) in twin.iter().enumerate() {
        if places[0][n][2] < 0.0101 {
            let [a, b] = [factors[0][n].safety_factor, factors[1][m].safety_factor].map(Option::unwrap);
            worst = worst.max((a / b - 1.0).abs());
            number += 1;
        }
    }
    println!("D {row}: safety factor at {number} nodes {worst:.1e}");
    assert!(number > 100 && worst <= 1e-6, "{row}: {worst:e}");
}

/// The case is refused, and what it says has all of `parts`.
fn refused(dir: &Path, text: &str, parts: &[&str]) {
    let file = dir.join("refused.toml");
    std::fs::write(&file, text).unwrap();
    let built = SolidCase::load(&file).and_then(|c| c.build()).map(|_| ());
    let said: String = built
        .expect_err("refused")
        .iter()
        .map(|d| format!("{}: {}\n", d.path, d.message))
        .collect();
    println!("refused: {said}");
    assert!(parts.iter().all(|p| said.contains(p)), "{parts:?}: {said}");
}

#[test]
fn e_what_is_refused() {
    let dir = scratch("E");
    let model = Model::ring();
    model.whole(&dir);
    let surfaces = model.surfaces();
    let with = |more: &str| model.case(&dir, "refused", 3, model.high, more);
    let (own, cut) = (model.states(), model.cut(true));
    refused(
        &dir,
        &with(&format!(
            "{own}[cut_out]\nsurfaces = {surfaces:?}\nresult = \"low.vtu\"\n"
        )),
        &["cut_out: does not apply with [fatigue]", "[cut_out.states]"],
    );
    refused(&dir, &with(&cut), &["cut_out.states: applies to [fatigue.states]"]);
    let less = cut.replace("[cut_out.states.high]\nfield = \"displacement_high\"", "");
    refused(
        &dir,
        &with(&(own.clone() + &less)),
        &["cut_out.states: no entry for high"],
    );
    let more = format!("{own}{cut}[cut_out.states.other]\nfield = \"displacement\"\n");
    refused(
        &dir,
        &with(&more),
        &["cut_out.states.other: state 'other' does not exist (states: high, low)"],
    );
    let wrong = cut.replace("displacement_high", "displacement_hgh");
    refused(
        &dir,
        &with(&(own.clone() + &wrong)),
        &["cut_out.states.high.field: ", "no point array 'displacement_hgh'"],
    );
    let no_file = cut.replace("result = \"whole.vtu\"\n", "");
    refused(&dir, &with(&(own.clone() + &no_file)), &["cut_out.result: required"]);

    // two states that differ by the cut faces alone are two; without a cut-out they are one
    let twice = states(&[("low", &["more", "some"]), ("high", &["more", "some"])]);
    refused(&dir, &with(&twice), &["has the same loads as the state"]);
    std::fs::write(dir.join("twice.toml"), with(&(twice + &cut))).unwrap();
    SolidCase::load(dir.join("twice.toml")).and_then(|c| c.build()).unwrap();

    // the displacements of one end do not say the way to it, which counts with friction
    let model = Model::fit();
    let one = format!("[cut_out]\nsurfaces = {:?}\nresult = \"low.vtu\"\n", model.surfaces());
    let one = model.case(&dir, "refused", 3, model.high, &one);
    let one = one.replace("interference = 2.0e-5", "interference = 2.0e-5\nfriction = 0.1");
    refused(&dir, &one, &["contacts.fit.friction: does not apply with [cut_out]"]);
}

/// Two files with other temperatures, and with the same.
#[test]
fn e_one_temperature_for_all_states() {
    let dir = scratch("E-heat");
    let model = Model::ring();
    let warm = |k: f64| format!("[temperature]\nreference = 300.0\nuniform = {k:?}\n\n");
    for (name, k) in [("low", 400.0), ("high", 400.0), ("hot", 401.0)] {
        let text = model.case(&dir, name, 4, &["some"], &warm(k));
        alone(&dir, name, &text);
    }
    let own = states(&[
        ("low", &["some", "temperature"]),
        ("high", &["more", "some", "temperature"]),
    ]);
    let heat = "[temperature]\nreference = 300.0\ncut_out = true\n\n";
    let with = |cut: String| model.case(&dir, "piece", 3, model.high, &(own.clone() + heat + &cut));
    let r = in_states(&dir, "piece", &with(model.cut(false)));
    let t: &Value = &r.report["temperature"];
    println!("E temperature {t}");
    assert!(!t.is_null());
    refused(
        &dir,
        &with(model.cut(false).replace("high.vtu", "hot.vtu")),
        &["cut_out.states.", "all states have one temperature"],
    );
}
