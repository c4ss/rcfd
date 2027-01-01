//! F-1816 (ADR 1872): `contact_solver.repeat_judges`, by which a cycle of states repeats only when little is still missing.
//! Checks A to E, G, I and, for the regions of `repeat_at` and `change_at`, J to N, P and Q; F and O are beside the rule.

mod creeping_bar;

use creeping_bar::{bar, never};
use rcfd_api::solid_case::cost::Cost;
use rcfd_api::solid_case::{run_solid_case_any, CaseRun, Part2Outcome, Part2Run, SolidCase};
use rcfd_api::solid_case::{with_checkpoint, Checkpoint};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

const CELLS: usize = 22;
const BOTH: &str = "repeat_judges = \"change_and_missing\"";

type Stress = Vec<Vec<[f64; 6]>>;

/// The run of the case `text` and its `.vtu`.
fn run(tag: &str, text: &str) -> (Box<Part2Run>, String) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1816").join(tag);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("case.toml"), text).unwrap();
    let Ok(CaseRun::Part2(r)) = run_solid_case_any(dir.join("case.toml"), None) else {
        panic!("{tag}: no result of [fatigue.states]")
    };
    println!("{tag} {}", r.report["passes"]);
    (r, std::fs::read_to_string(dir.join("r.vtu")).unwrap())
}

fn stress(r: &Part2Run) -> Stress {
    let Part2Outcome::FatigueStates { states, .. } = &r.outcome else {
        panic!("not states")
    };
    states.iter().map(|s| s.stress.clone()).collect()
}

fn von_mises(s: [f64; 6]) -> f64 {
    let [x, y, z, a, b, c] = s;
    (0.5 * ((x - y).powi(2) + (y - z).powi(2) + (z - x).powi(2)) + 3.0 * (a * a + b * b + c * c)).sqrt()
}

/// The largest von Mises stress of the difference of two states.
fn apart(a: &[[f64; 6]], b: &[[f64; 6]]) -> f64 {
    let of = |(x, y): (&[f64; 6], &[f64; 6])| von_mises(std::array::from_fn(|c| x[c] - y[c]));
    a.iter().zip(b).map(of).fold(0.0, f64::max)
}

/// A: the default by its name has the bits of a case without the key.
#[test]
fn a_the_default_by_its_name_changes_nothing() {
    let (a, vtu_a) = run("a_without", &bar(CELLS, ""));
    let (b, vtu_b) = run("a_named", &bar(CELLS, "repeat_judges = \"change\""));
    let (Part2Outcome::FatigueStates { states: x, .. }, Part2Outcome::FatigueStates { states: y, .. }) =
        (&a.outcome, &b.outcome)
    else {
        panic!("not states")
    };
    for (x, y) in x.iter().zip(y) {
        assert!(
            x.displacement == y.displacement && x.stress == y.stress,
            "A: state '{}'",
            x.name
        );
    }
    assert!(vtu_a == vtu_b, "A: the .vtu files differ");
    assert_eq!(a.report["passes"], b.report["passes"]);
    assert_eq!(b.report["passes"].get("judged"), None);
    assert_eq!(b.report["passes"].get("missing"), None);
}

/// B: the pass in which the bar repeats, and what is missing worked out from the changes.
#[test]
fn b_the_bar_repeats_when_little_is_missing() {
    let (one, _) = run("b_change", &bar(CELLS, ""));
    assert_eq!(one.report["passes"]["number"], 2);
    let (both, _) = run("b_both", &bar(CELLS, BOTH));
    let p = &both.report["passes"];
    assert_eq!((&p["verdict"], &p["number"]), (&"repeated".into(), &10.into()));
    assert_eq!(
        p["judged"],
        json!({"by": "change_and_missing", "at": ["whole model"], "watched": []})
    );
    let c: Vec<f64> = p["changes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_f64().unwrap())
        .collect();
    let (first, last) = (c[7] / c[6], c[8] / c[7]);
    assert!(last <= first && first < 1.0, "B: the changes fall slower than before");
    let (got, want) = (p["missing"].as_f64().unwrap(), c[8] * first / (1.0 - first));
    println!("B missing {got:e}, by hand {want:e}");
    assert!((got / want - 1.0).abs() <= 1e-12 && got <= 1e-3);
}

/// How far the states of the bar are from those after 200 passes, over the largest swing, for each of `keys`.
fn distances<const N: usize>(tag: &str, keys: [&str; N]) -> [f64; N] {
    let (end, _) = run(&format!("{tag}_end"), &bar(CELLS, &never(200)));
    let e = stress(&end);
    let range = apart(&e[0], &e[1]);
    keys.map(|k| {
        let (r, _) = run(tag, &bar(CELLS, &format!("max_passes = 199\n{k}")));
        assert_eq!(r.report["passes"]["verdict"], "repeated");
        let s = stress(&r);
        s.iter().zip(&e).map(|(a, b)| apart(a, b)).fold(0.0, f64::max) / range
    })
}

/// C: the estimate of pass 4 is far too low, and the cycle does not end on it (amendment 5).
#[test]
fn c_the_states_when_little_is_missing() {
    let [c] = distances("c", [&format!("repeat_tolerance = 2.0e-4\n{BOTH}")]);
    println!("C {c:e} (limit 4e-4)");
    assert!(c <= 4e-4, "C: {c:e}");
}

/// D and C2: the rule of today is far off, and with the key a smaller tolerance is kept to within a factor of two.
#[test]
fn c2_d_the_states_against_those_after_200_passes() {
    let narrow = format!("repeat_tolerance = 1.0e-4\n{BOTH}");
    let [d, c2] = distances("c2", ["repeat_tolerance = 2.0e-4", &narrow]);
    println!("D {d:e} (above 4e-4); C2 {c2:e} (limit 2e-4)");
    assert!(d > 4e-4, "D: {d:e}");
    assert!(c2 <= 2e-4, "C2: {c2:e}");
}

/// E: a cycle in which nothing slides repeats soon after the first pass that can be judged.
#[test]
fn e_a_bar_that_is_held_repeats_soon() {
    let text = bar(CELLS, BOTH).replace("friction = 0.02", "friction = 10.0");
    assert!(text.contains("friction = 10.0"));
    let (r, _) = run("e", &text);
    let p = &r.report["passes"];
    assert_eq!(p["verdict"], "repeated");
    let n = number(&p["number"]);
    assert!((6.0..=10.0).contains(&n), "E: pass {n}");
}

fn built(text: &str) -> Result<rcfd_api::solid_case::SolidSetup, String> {
    let built = SolidCase::parse_toml_in(text, Path::new(".")).and_then(|c| c.build());
    built.map_err(|d| d.iter().map(|d| format!("{}: {}\n", d.path, d.message)).collect())
}

/// G: what is refused, with the key named.
#[test]
fn g_refused() {
    let separate = bar(CELLS, BOTH).replace(
        "state_path = \"cycle\"\ncycle = [\"pulled\", \"rest\"]",
        "state_path = \"separate\"",
    );
    for (what, text) in [
        ("without a cycle", separate),
        ("unknown value", bar(CELLS, "repeat_judges = \"both\"")),
        ("five passes", bar(CELLS, &format!("max_passes = 5\n{BOTH}"))),
    ] {
        let Err(m) = built(&text) else {
            panic!("G: {what} is not refused")
        };
        println!("G {what}: {m}");
        assert!(m.contains("contact_solver.repeat_judges"), "G: {what}: {m}");
    }
}

/// I: the cost before the start counts 6 to 12 passes in place of 2 to 4.
#[test]
fn i_the_cost_counts_the_passes() {
    let times = |keys: &str| {
        let setup = built(&bar(CELLS, keys)).unwrap();
        let c = Cost::of(&setup).unwrap();
        c.factorisations.iter().find_map(|f| f.usual).unwrap()
    };
    let (one, both) = (times(""), times(BOTH));
    println!("I {one:?} and {both:?}");
    assert_eq!(both, one.map(|n| 3 * n));
}

/// The bar with three regions: `tip`, the nodes of its pulled end, `middle`, which swings little, and `all`, all nodes.
fn regions(keys: &str) -> String {
    bar(CELLS, keys)
        + "\n[node_sets.tip]\nby = \"surface\"\nsurface = \"bar.xmax\"\n\n\
           [node_sets.middle]\nbox_min = [39.0, -0.1, -1e-4]\nbox_max = [61.0, 1.1, 1.1]\nbody = \"bar\"\n\n\
           [node_sets.all_nodes]\nbox_min = [-1e3, -1e3, -1e3]\nbox_max = [1e3, 1e3, 1e3]\n"
}

fn number(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| panic!("{v} is no number"))
}

fn numbers(v: &Value) -> Vec<f64> {
    v.as_array().unwrap().iter().map(number).collect()
}

/// The stress of the nodes `of` alone.
fn only(s: &[[f64; 6]], of: &[usize]) -> Vec<[f64; 6]> {
    of.iter().map(|&n| s[n]).collect()
}

/// J and L: the shares of two regions after the fourth pass from the states after three and after four, and the floor.
#[test]
fn j_l_the_change_of_a_region_by_its_own_swing() {
    let keys = |n: usize, more: &str| regions(&format!("{}\nchange_at = [\"tip\", \"middle\"]\n{more}", never(n)));
    let (three, _) = run("j_three", &keys(3, ""));
    let (four, _) = run("j_four", &keys(4, ""));
    let (high, _) = run("l_floor", &keys(4, "repeat_floor = 1.0e12"));
    let (a, b) = (stress(&three), stress(&four));
    let whole = apart(&b[0], &b[1]);
    for name in ["tip", "middle"] {
        let nodes = four.setup.model.mesh().node_set(name).unwrap();
        let most = (0..2)
            .map(|k| apart(&only(&a[k], nodes), &only(&b[k], nodes)))
            .fold(0.0, f64::max);
        let swing = apart(&only(&b[0], nodes), &only(&b[1], nodes));
        let at = &four.report["passes"]["at"][name];
        println!("J {name}: {at}; by hand {:e} of {swing:e}", most / swing.max(1e6));
        let near = |got: f64, want: f64| got == want || (got / want - 1.0).abs() <= 1e-12;
        assert!(near(number(&at["swing"]), swing), "J {name}");
        assert!(near(number(&at["change"]), most / whole), "J {name}");
        assert!(near(number(&at["own_change"]), most / swing.max(1e6)), "J {name}");
        let c = numbers(&at["own_changes"]);
        assert_eq!(c.len(), 3);
        let (first, last) = (c[1] / c[0], c[2] / c[1]);
        let want = if first < 1.0 && last < 1.0 {
            let r = first.max(last);
            c[2] * r / (1.0 - r)
        } else {
            c.iter().copied().fold(0.0, f64::max) * 4.0
        };
        assert!(near(number(&at["missing"]), want), "J {name}");
        assert_eq!((&at["judges"], &at["of"]), (&false.into(), &"node set".into()));
        assert_eq!(at.get("floor").is_some(), swing < 1e6);
        // L
        let at = &high.report["passes"]["at"][name];
        println!("L {name}: {at}");
        assert!(near(number(&at["own_change"]), most / 1e12), "L {name}");
        assert_eq!(at["floor"], 1e12);
    }
    let at = &four.report["passes"]["at"];
    assert!(number(&at["middle"]["own_change"]) > 2.0 * number(&at["middle"]["change"]));
}

/// K: one region judges, and the whole model and the other one are watched.
#[test]
fn k_a_region_decides_when_the_cycle_repeats() {
    let text = regions("repeat_tolerance = 1.0e-4\nrepeat_at = [\"tip\"]\nchange_at = [\"middle\"]");
    let (r, _) = run("k", &text);
    let p = &r.report["passes"];
    assert_eq!(p["verdict"], "repeated");
    let own = numbers(&p["at"]["tip"]["own_changes"]);
    let (last, before) = own.split_last().unwrap();
    assert!(*last <= 1e-4 && before.iter().all(|c| *c > 1e-4), "K: {own:?}");
    assert!(number(&p["change"]) > 1e-4, "K: the whole model repeats too");
    assert_eq!(
        p["judged"],
        json!({"by": "change", "at": ["tip"], "watched": ["whole model", "middle"]})
    );
    assert_eq!(
        (&p["at"]["tip"]["judges"], &p["at"]["middle"]["judges"]),
        (&true.into(), &false.into())
    );
    let said = numbers_of_warnings(&r, "contact_solver.repeat_at: only tip judged");
    assert_eq!(said, 1);
    // where the region does not repeat, the warning names it
    let (r, _) = run("k_not", &regions(&format!("{}\nrepeat_at = [\"middle\"]", never(2))));
    assert_eq!(r.report["passes"]["verdict"], "not repeated");
    assert_eq!(numbers_of_warnings(&r, "at 'middle', which judges"), 1);
}

fn numbers_of_warnings(r: &Part2Run, part: &str) -> usize {
    let list = r.report["warnings"].as_array();
    let all = list.into_iter().flatten().filter_map(Value::as_str);
    all.filter(|w| w.contains(part)).count()
}

/// M: an element set and a surface of the mesh against node sets with the same nodes.
#[test]
fn m_the_kinds_of_a_region() {
    let keys = format!(
        "{}\nchange_at = [\"tip\", \"all_nodes\", \"bar.xmax\", \"all\"]",
        never(3)
    );
    let (r, _) = run("m", &regions(&keys));
    let at = &r.report["passes"]["at"];
    for (a, b) in [("tip", "bar.xmax"), ("all_nodes", "all")] {
        let (mut x, mut y) = (at[a].clone(), at[b].clone());
        println!("M {a} {x}, {b} {y}");
        for v in [&mut x, &mut y] {
            v.as_object_mut().unwrap().remove("of");
        }
        assert_eq!(x, y);
    }
    assert_eq!(at["all"]["of"], "element set");
}

/// N: what is refused, at its key.
#[test]
fn n_refused_regions() {
    for (key, text) in [
        ("repeat_at", regions("repeat_at = [\"nowhere\"]")),
        ("change_at", regions("repeat_at = [\"tip\"]\nchange_at = [\"tip\"]")),
        ("repeat_floor", regions("repeat_at = [\"tip\"]\nrepeat_floor = 0.0")),
        (
            "repeat_at",
            regions("repeat_at = [\"tip\"]").replace(
                "state_path = \"cycle\"\ncycle = [\"pulled\", \"rest\"]",
                "state_path = \"separate\"",
            ),
        ),
    ] {
        let Err(m) = built(&text) else {
            panic!("N: {key} is not refused")
        };
        println!("N {m}");
        assert!(m.starts_with(&format!("contact_solver.{key}: ")), "N: {m}");
    }
}

/// P: regions that are only watched change nothing outside of `at`.
#[test]
fn p_a_watched_region_changes_nothing_else() {
    let (with, vtu_a) = run("p_with", &regions(&format!("{}\nchange_at = [\"tip\"]", never(4))));
    let (without, vtu_b) = run("p_without", &regions(&never(4)));
    let mut a = with.report["passes"].clone();
    assert!(a.as_object_mut().unwrap().remove("at").is_some());
    assert_eq!(a, without.report["passes"]);
    assert!(vtu_a == vtu_b && stress(&with) == stress(&without));
}

/// Q: a cycle whose region judges goes on from its file, and a file of form 1 is refused as an older one.
#[test]
fn q_it_goes_on_from_a_file() {
    let text = |n: usize| regions(&format!("{}\nrepeat_at = [\"tip\"]", never(n)));
    let (six, _) = run("q_six", &text(6));
    run("q_three", &text(3));
    let file = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1816/q_three/restart.rcfd");
    let go_on = |from: PathBuf| {
        let keep = Checkpoint {
            from: Some(from),
            ..Checkpoint::default()
        };
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1816/q_more");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("case.toml"), text(6)).unwrap();
        with_checkpoint(&keep, || run_solid_case_any(dir.join("case.toml"), None)).and_then(|r| r)
    };
    let Ok(CaseRun::Part2(more)) = go_on(file.clone()) else {
        panic!("Q: does not go on")
    };
    assert!(stress(&more) == stress(&six), "Q: other bits");
    assert_eq!(more.report["passes"], six.report["passes"]);
    let mut old = std::fs::read(&file).unwrap();
    let digit = old.iter().position(|b| *b == b'\n').unwrap() - 1;
    assert_eq!(old[digit], b'2');
    old[digit] = b'1';
    let of_before = file.with_file_name("form1.rcfd");
    std::fs::write(&of_before, old).unwrap();
    let why: String = match go_on(of_before) {
        Err(d) => d.iter().map(|d| d.message.clone()).collect(),
        Ok(_) => panic!("Q: a file of form 1 is taken"),
    };
    println!("Q {why}");
    assert!(why.contains("of an older or a newer program"));
}
