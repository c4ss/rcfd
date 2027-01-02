//! ADR 1742, addendum 2: features of solid cases that came from branches of their own, together. A1, A2: an open start with
//! condensed bodies; B1 to B3: states and blocks of damage with them; C1 to C3: a stopped run with a gap by the place and an
//! open start; D1, D2: the likely error of the stress beside curved cells and a cut-out; E1 to E3: states with an open start;
//! F1, F2: the likely error of the smallest safety; G1: the estimate; H1, H2: damage with the force of a flat face; X1, X2:
//! refusals. Every value is printed.

#[path = "f1643/cases.rs"]
mod cases;
mod curved_ring;

use curved_ring::{rings, Ring};
use rcfd_api::cancel::{self, Token};
use rcfd_api::solid_case::cost::{Cost, Time};
use rcfd_api::solid_case::{
    run_solid_case_any, takes_checkpoint, watching, with_checkpoint, CaseRun, Checkpoint, SolidCase, SolidOutcome,
    SolveLine,
};
use rcfd_fem::builders::hex_box;
use rcfd_io::native_mesh::{write_file, NativeMesh};
use serde_json::Value;
use std::cell::Cell;
use std::collections::BTreeSet;
use std::f64::consts::PI;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::rc::Rc;

struct Checks(Vec<String>);

impl Checks {
    fn holds(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {detail} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{name}: {detail}"));
        }
    }
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        self.holds(name, value <= limit, &format!("{value:.3e} (limit <= {limit:e})"));
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:?}", self.0);
    }
}

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1660-together").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A finished run: the report, the point arrays of the `.vtu` and the nodes; the displacement of a static case.
struct Done {
    report: Value,
    arrays: Vec<(String, Vec<f64>)>,
    nodes: Vec<[f64; 3]>,
    moved: Vec<f64>,
}

impl Done {
    fn array(&self, name: &str) -> &[f64] {
        let found = self.arrays.iter().find(|a| a.0 == name);
        &found.unwrap_or_else(|| panic!("no array {name}")).1
    }

    fn number(&self, path: &str) -> f64 {
        number(&self.report, path)
    }

    /// The entry of a state.
    fn state(&self, name: &str) -> &Value {
        let mut all = self.report["states"].as_array().unwrap().iter();
        all.find(|s| s["name"] == name).unwrap()
    }
}

enum End {
    Solved(Box<Done>),
    Refused(String),
    Stopped,
}

/// Runs `text`, a case without `[output]`, as `name` in `dir`, saving or continuing as `keep` says; stops it when it has told
/// `stop` iterations. Also gives how many it told.
fn run_with(dir: &Path, name: &str, text: &str, keep: &Checkpoint, stop: Option<usize>) -> (End, usize) {
    let file = dir.join(format!("{name}.toml"));
    let output = format!("\n[output]\nvtu = \"{name}.vtu\"\nreport = \"{name}.json\"\n");
    std::fs::write(&file, text.to_string() + &output).unwrap();
    let (token, told) = (Token::new(), Rc::new(Cell::new(0)));
    let (own, count) = (token.clone(), told.clone());
    let say = move |l: &SolveLine| {
        if l.value.get("iteration").is_some() {
            count.set(count.get() + 1);
            if stop == Some(count.get()) {
                own.cancel();
            }
        }
    };
    let work = || with_checkpoint(keep, || run_solid_case_any(&file, None));
    let ended = match cancel::run(&token, || watching(say, work)) {
        None => return (End::Stopped, told.get()),
        Some(r) => r.and_then(|r| r),
    };
    let (report, nodes, moved) = match ended {
        Ok(CaseRun::Solid(r)) => {
            let SolidOutcome::Static { result, .. } = &r.outcome else {
                panic!("not static")
            };
            let nodes = r.setup.model.mesh().nodes().to_vec();
            (r.report.clone(), nodes, result.displacement_values().to_vec())
        }
        Ok(CaseRun::Part2(r)) => (r.report.clone(), r.setup.model.mesh().nodes().to_vec(), Vec::new()),
        Ok(_) => panic!("another run"),
        Err(d) => {
            let said = d.iter().map(|d| format!("{}: {}\n", d.path, d.message)).collect();
            return (End::Refused(said), told.get());
        }
    };
    let vtu = std::fs::read_to_string(dir.join(format!("{name}.vtu"))).unwrap();
    let block = &vtu[vtu.find("<PointData>").unwrap()..vtu.find("</PointData>").unwrap()];
    let array = |e: &str| {
        let (head, rest) = e.split_once('>').unwrap();
        let name = head.split("Name=\"").nth(1).unwrap().split('"').next().unwrap();
        let values = rest.split("</DataArray>").next().unwrap().split_whitespace();
        (name.to_string(), values.map(|x| x.parse().unwrap()).collect())
    };
    let done = Done {
        report,
        arrays: block.split("<DataArray").skip(1).map(array).collect(),
        nodes,
        moved,
    };
    (End::Solved(Box::new(done)), told.get())
}

fn solved(end: End) -> Box<Done> {
    match end {
        End::Solved(r) => r,
        End::Refused(m) => panic!("refused: {m}"),
        End::Stopped => panic!("stopped"),
    }
}

fn run_in(dir: &Path, name: &str, text: &str) -> Box<Done> {
    solved(run_with(dir, name, text, &Checkpoint::default(), None).0)
}

fn run(name: &str, text: &str) -> Box<Done> {
    run_in(&scratch(name), "case", text)
}

/// What the refusal of a case says.
fn refused(dir: &Path, name: &str, text: &str, keep: &Checkpoint) -> String {
    match run_with(dir, name, text, keep, None).0 {
        End::Refused(m) => m,
        _ => "not refused".into(),
    }
}

fn number(v: &Value, path: &str) -> f64 {
    let v = path.split('.').fold(v, |v, k| match k.parse::<usize>() {
        Ok(i) => &v[i],
        Err(_) => &v[k],
    });
    v.as_f64().unwrap_or_else(|| panic!("no number {path}: {v}"))
}

/// The relative difference of `a` from `b`.
fn off(a: f64, b: f64) -> f64 {
    (a / b - 1.0).abs()
}

/// The largest difference over the largest value of `b`.
fn far(a: &[f64], b: &[f64]) -> f64 {
    assert_eq!(a.len(), b.len());
    let size = b.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    let most = a.iter().zip(b).fold(0.0f64, |m, (x, y)| {
        let d = if x == y { 0.0 } else { (x - y).abs() };
        if d.is_nan() {
            f64::INFINITY
        } else {
            m.max(d)
        }
    });
    if most == 0.0 {
        0.0
    } else {
        most / size
    }
}

const STIFF: f64 = 2.0e11;
const SIDE: f64 = 0.1;
const GAP: f64 = 3.0e-5;
const PRESS: f64 = 1.0e8;
/// The force of `PRESS` on the end of a box.
const LOAD: f64 = PRESS * SIDE * SIDE;
const OPEN: &str = "[contact_solver]\nopen_start = true\ntolerance = 1.0e-13\n";
const CONDENSE: &str = "condense = \"on\"\n";

/// `[constraints.<n>]` of zero displacement, one per `(set, component)`.
fn held(sets: &[(&str, &str)]) -> String {
    let one = |(set, k): &(&str, &str)| {
        let name = format!("{}_{k}", set.replace('.', "_"));
        format!("[constraints.{name}]\nset = \"{set}\"\ncomponents = [\"{k}\"]\n\n")
    };
    sets.iter().map(one).collect()
}

/// Boxes along x, `(name, corner, length, cells)`, that move along x alone; `walls` are held along it.
fn boxes(parts: &[(&str, [f64; 2], f64, usize)], walls: &[&str]) -> String {
    let mut s = format!("[materials.metal]\nyoungs_modulus = {STIFF:?}\npoisson_ratio = 0.0\n\n");
    for (name, [x, y], length, cells) in parts {
        writeln!(
            s,
            "[bodies.{name}]\norigin = [{x:?}, {y:?}, 0.0]\nlengths = [{length:?}, {SIDE:?}, {SIDE:?}]\n\
             divisions = [{cells}, 3, 3]\n"
        )
        .unwrap();
        s += &held(&[(&format!("{name}.ymin"), "y"), (&format!("{name}.zmin"), "z")]);
    }
    s + &walls.iter().map(|w| held(&[(w, "x")])).collect::<String>()
}

fn load(name: &str, set: &str, traction: f64) -> String {
    format!("[loads.{name}]\nkind = \"traction\"\nset = \"{set}\"\ntraction = [{traction:?}, 0.0, 0.0]\n\n")
}

/// A block between a wall at each side, `GAP` from both; `more` belongs to the contact on the right.
fn between(more: &str) -> String {
    let parts = [
        ("left", [-0.2 - GAP, 0.0], 0.2, 2),
        ("block", [0.0, 0.0], 0.4, 4),
        ("right", [0.4 + GAP, 0.0], 0.2, 2),
    ];
    boxes(&parts, &["left.xmin", "right.xmax"])
        + "[contacts.low]\nsurfaces = [\"block.xmin\", \"left.xmax\"]\n\n"
        + &format!("[contacts.high]\nsurfaces = [\"block.xmax\", \"right.xmin\"]\n{more}\n")
}

const BOLT: f64 = 3.0e4;

/// A block `GAP` from another one that is held, and beside them a post with a preload.
fn beside() -> String {
    let parts = [
        ("block", [0.0, 0.0], 0.4, 4),
        ("held", [0.4 + GAP, 0.0], 0.4, 4),
        ("post", [0.0, 1.0], 0.4, 4),
    ];
    boxes(&parts, &["held.xmax", "post.xmin", "post.xmax"])
        + "[contacts.face]\nsurfaces = [\"block.xmax\", \"held.xmin\"]\n\n"
        + &format!(
            "[preloads.bolt]\nelement_set = \"post.all\"\norigin = [0.2, 1.0, 0.0]\nnormal = [1.0, 0.0, 0.0]\n\
             force = {BOLT:?}\n\n"
        )
}

const STRENGTH: f64 = 9.0e8;
const B: f64 = -0.09;

/// `[fatigue]` without an influence of the mean stress, and its states.
fn fatigue(states: &str) -> String {
    format!(
        "\n[fatigue]\nfrequency = 1.0\nfatigue_strength = {STRENGTH:?}\nfatigue_exponent = {B:?}\ndesign_life = 1.0e6\n\
         mean_stress = \"none\"\nfields = true\n\n[fatigue.states]\n{states}\n\n"
    )
}

#[test]
fn a1_a2_an_open_start_with_condensed_bodies() {
    let mut c = Checks(Vec::new());
    let both_ways = [("right", "block.xmin", PRESS), ("left", "block.xmax", -PRESS)];
    let mut cases: Vec<(String, String)> = both_ways
        .iter()
        .map(|(name, set, t)| (format!("A1 {name}"), between("") + &load("push", set, *t) + OPEN))
        .collect();
    cases.push(("A2".into(), beside() + &load("push", "block.xmin", PRESS) + OPEN));
    for (name, text) in cases {
        let off = run(&name, &text);
        let on = run(&name, &(text + CONDENSE));
        println!(
            "{name} {}\n{}",
            on.report["contact_condensation"], on.report["open_start"]
        );
        c.at_most(&format!("{name}, displacement"), far(&on.moved, &off.moved), 1e-8);
        c.holds(
            &format!("{name}, condensed"),
            on.report["contact_condensation"]["condensed"] == true,
            "told",
        );
        let ways = on.report["open_start"].as_array().unwrap();
        c.at_most(
            &format!("{name}, share held"),
            number(ways.last().unwrap(), "share_held"),
            1e-6,
        );
    }
    c.finish();
}

/// The bolted joint of F-1643 with two states, `solver` in `[contact_solver]` and `friction` at its contact.
fn joint(solver: &str, friction: &str) -> String {
    let text = cases::case("J", cases::cells("1"), solver);
    let output = "[output]\nvtu = \"case.vtu\"\nreport = \"case.json\"\n\n";
    let rough = format!("interference = 1e-7\n{friction}");
    assert!(text.contains(output) && text.contains("interference = 1e-7\n"));
    text.replace(output, "").replace("interference = 1e-7\n", &rough) + &fatigue("loaded = [\"push\"]\nrest = []")
}

#[test]
fn b1_b2_b3_states_and_damage_with_condensed_bodies() {
    let mut c = Checks(Vec::new());
    let cycle = "state_path = \"cycle\"\ncycle = [\"loaded\", \"rest\"]\nrepeat_tolerance = 0.05\n";
    let blocks = "[damage.blocks.hard]\nstates = [\"loaded\", \"rest\"]\ncycles = 1.0e3\nfactors = { push = 1.5 }\n\n\
                  [damage.blocks.soft]\nstates = [\"loaded\", \"rest\"]\ncycles = 1.0e6\n\n";
    for (name, solver, friction, more, limit) in [
        ("B1", "", "", "", 1e-7),
        ("B2", cycle, "friction = 0.15\n", "", 1e-5),
        ("B3", "", "", blocks, 1e-6),
    ] {
        let [off, on] = ["off", "on"].map(|w| {
            let solver = format!("condense = \"{w}\"\n{solver}");
            run(&format!("{name}-{w}"), &(joint(&solver, friction) + more))
        });
        if name == "B3" {
            println!("B3 {:#}", on.report["damage"]);
            let field = "damage_per_pass";
            c.at_most("B3 per pass", far(on.array(field), off.array(field)), limit);
            continue;
        }
        for (a, b) in on.arrays.iter().zip(&off.arrays) {
            assert_eq!(a.0, b.0);
            c.at_most(&format!("{name}, {}", a.0), far(&a.1, &b.1), limit);
        }
        for state in ["loaded", "rest"] {
            let (a, b) = (on.state(state), off.state(state));
            println!("{name} {state} {}", a["contact_condensation"]);
            let told = a["contact_condensation"]["condensed"] == true && b["contact_condensation"].is_null();
            c.holds(&format!("{name}, {state}, condensed"), told, "told");
            let of = |v| number(v, "contacts.split.normal_force");
            let limit = if name == "B1" { 1e-8 } else { limit };
            c.at_most(&format!("{name}, {state}, force"), off_by(of(a), of(b)), limit);
        }
    }
    c.finish();
}

/// [`off`], where both may be 0.
fn off_by(a: f64, b: f64) -> f64 {
    if a == b {
        0.0
    } else {
        off(a, b)
    }
}

#[test]
fn c1_c2_c3_a_stopped_run_with_a_gap_by_the_place_and_an_open_start() {
    let mut c = Checks(Vec::new());
    let expression = "gap = \"1.0e-6 [m] * (1 + s / 0.1 [m])\"\naxis = [0.0, 1.0, 0.0]\naxis_point = [0.0, 0.0, 0.0]\n";
    let table = "table = \"gap.csv\"\n";
    let case = |rows: &str, way: &str| {
        between(rows) + &load("push", "block.xmin", PRESS) + OPEN + &format!("condense = \"{way}\"\n")
    };
    let saves = |file: &Path| Checkpoint {
        file: Some(file.to_path_buf()),
        ..Checkpoint::default()
    };
    let from = |file: &Path| Checkpoint {
        from: Some(file.to_path_buf()),
        ..Checkpoint::default()
    };
    for way in ["off", "on"] {
        let dir = scratch(&format!("c1-{way}"));
        let text = case(expression, way);
        let (whole, n) = run_with(&dir, "whole", &text, &Checkpoint::default(), None);
        let whole = solved(whole);
        println!("C1 {way}: {n} iterations, {}", whole.report["open_start"]);
        for (at, k) in [("first", 1), ("middle", n / 2), ("last", n)] {
            let file = dir.join(at);
            let stopped = matches!(run_with(&dir, "part", &text, &saves(&file), Some(k)).0, End::Stopped);
            let (end, more) = run_with(&dir, "rest", &text, &from(&file), None);
            let end = solved(end);
            println!(
                "C1 {way}, {at}: stopped {stopped}, {more} more, {}",
                end.report["continued"]
            );
            let name = format!("C1 {way}, {at}");
            c.at_most(&name, far(&end.moved, &whole.moved), 1e-10);
            c.holds(&name, end.report["continued"].is_object(), "told as continued");
        }
    }

    let dir = scratch("c2");
    let write =
        |last: &str| std::fs::write(dir.join("gap.csv"), format!("y [m], gap [m]\n0, 1e-6\n0.1, {last}\n")).unwrap();
    write("2e-6");
    let halves = |name: &str, rows: &str| {
        let file = dir.join(name);
        let (end, _) = run_with(&dir, "part", &case(rows, "off"), &saves(&file), Some(3));
        assert!(matches!(end, End::Stopped), "{name}");
        file
    };
    let (by_text, by_table) = (halves("text", expression), halves("table", table));
    let rows = [
        ("expression", expression.replace("1 + s", "2 + s"), &by_text),
        (
            "axis_point",
            expression.replace("point = [0.0, 0.0", "point = [0.0, 0.01"),
            &by_text,
        ),
        ("table", table.to_string(), &by_table),
    ];
    write("3e-6");
    for (name, other, file) in rows {
        assert_ne!(other, expression);
        let said = refused(&dir, "other", &case(&other, "off"), &from(file));
        c.holds(&format!("C2 {name}"), said.contains("another contact"), &said);
    }
    let states = SolidCase::parse_toml_in(&joint("", ""), &dir).and_then(|c| c.build());
    let said = takes_checkpoint(&states.unwrap(), "--checkpoint").err();
    let said = said.map_or("not refused".into(), |d| format!("{}: {}", d.path, d.message));
    c.holds("C3", said.contains("static case with [contacts]"), &said);
    c.finish();
}

#[test]
fn d1_the_likely_error_of_the_stress_on_curved_cells() {
    let mut c = Checks(Vec::new());
    let (a, b, p, nu) = (0.02, 0.04, 1.0e8, 0.3);
    let mut likely = Vec::new();
    for (name, cells) in [("coarse", [2, 6, 2]), ("fine", [4, 12, 4])] {
        let dir = scratch(&format!("d1-{name}"));
        let ring = Ring {
            name: "ring",
            radii: [a, b],
            high: 0.01,
            cells,
        };
        std::fs::write(dir.join("ring.msh"), rings(&[ring], true)).unwrap();
        let sets = [("y0", "y"), ("x0", "x"), ("low", "z"), ("high", "z")];
        let sets = sets.map(|(s, k)| (format!("ring.ring_{s}"), k));
        let text = "[bodies.ring]\nfile = \"ring.msh\"\nelement_order = \"file\"\n\n".to_string()
            + &format!("[materials.metal]\nyoungs_modulus = {STIFF:?}\npoisson_ratio = {nu:?}\n\n")
            + &sets.iter().map(|(s, k)| held(&[(s, *k)])).collect::<String>()
            + &format!("[loads.inside]\nkind = \"pressure\"\nset = \"ring.ring_bore\"\npressure = {p:?}\n\n")
            + "[stress_error]\n";
        let r = run_in(&dir, "case", &text);
        println!("D1 {name} {:#}\n{}", r.report["stress_error"], r.report["warnings"]);
        let inner = r.report["stress_error"].to_string().contains("inner_edge");
        c.holds(&format!("D1 {name}, inner edge"), !inner, "none");
        // plane strain
        let exact = |at: f64| {
            let k = p * a * a / (b * b - a * a);
            let (sr, st) = (k * (1.0 - (b / at).powi(2)), k * (1.0 + (b / at).powi(2)));
            let sz = nu * (sr + st);
            (0.5 * ((sr - st).powi(2) + (st - sz).powi(2) + (sz - sr).powi(2))).sqrt()
        };
        let place = &r.report["stress_error"]["largest_stress"];
        let node = r.nodes[place["node"].as_u64().unwrap() as usize];
        let at = node[0].hypot(node[1]);
        c.at_most(&format!("D1 {name}, at the bore"), off(at, a), 1e-6);
        let (own, error) = (number(place, "von_mises"), number(place, "likely_error"));
        println!("D1 {name}: {own:e} for {:e}", exact(at));
        c.at_most(
            &format!("D1 {name}, true over likely"),
            (own - exact(at)).abs() / error,
            2.0,
        );
        likely.push(error);
    }
    c.holds("D1 finer", likely[1] < likely[0], &format!("{likely:?}"));
    c.finish();
}

#[test]
fn d2_x1_the_likely_error_beside_a_cut_out() {
    let mut c = Checks(Vec::new());
    let dir = scratch("d2");
    let ring = |cells: usize| {
        format!(
            "[mesh]\nelement = \"tet10\"\norigin = [0.02, 0.0, 0.0]\nlengths = [{:?}, {:?}, 0.01]\n\
             divisions = [{cells}, 6, 2]\n\n[mesh_map]\nkind = \"polar\"\n\n\
             [materials.metal]\nyoungs_modulus = {STIFF:?}\npoisson_ratio = 0.3\n\n",
            0.01 * cells as f64,
            PI / 2.0
        ) + &held(&[("ymin", "y"), ("ymax", "x"), ("zmin", "z")])
            + "[loads.bore]\nkind = \"pressure\"\nset = \"xmin\"\npressure = 5.0e7\n\n[stress_error]\n\n"
    };
    let whole = run_in(&dir, "whole", &ring(4));
    let cut = run_in(
        &dir,
        "cut",
        &(ring(2) + "[cut_out]\nresult = \"whole.vtu\"\nsurfaces = [\"xmax\"]\n"),
    );
    let at_bore = |r: &Done| {
        let (error, nodes) = (r.array("stress_error"), &r.nodes);
        let mut all: Vec<([i64; 3], f64)> = (nodes.iter().zip(error))
            .filter(|(p, _)| p[0].hypot(p[1]) < 0.02 + 1e-6)
            .map(|(p, e)| (p.map(|x| (x * 1e9).round() as i64), *e))
            .collect();
        all.sort_by_key(|v| v.0);
        let (places, errors): (Vec<_>, Vec<_>) = all.into_iter().unzip();
        (places, errors)
    };
    let (a, b) = (at_bore(&cut), at_bore(&whole));
    assert_eq!(a.0, b.0);
    println!("D2 {} nodes, {:?}", a.1.len(), &a.1[..3]);
    c.at_most("D2", far(&a.1, &b.1), 1e-6);

    let text = between("") + &load("push", "block.xmin", PRESS) + OPEN;
    let text = text + "\n[cut_out]\nresult = \"whole.vtu\"\nsurfaces = [\"left.ymax\"]\n";
    let said = refused(&dir, "x1", &text, &Checkpoint::default());
    let ok = said.contains("contact_solver.open_start: does not apply with [cut_out]");
    c.holds("X1", ok, &said);
    let flat = "[flat_faces.cut]\nset = \"xmax\"\ndirection = [1.0, 0.0, 0.0]\n\n";
    let text = ring(2) + flat + "[cut_out]\nresult = \"whole.vtu\"\nsurfaces = [\"xmax\"]\n";
    let said = refused(&dir, "x2", &text, &Checkpoint::default());
    c.holds("X2", said.contains("cut_out: does not apply with [flat_faces]"), &said);
    c.finish();
}

#[test]
fn e1_e3_a_block_between_two_walls_with_a_state_for_each() {
    let mut c = Checks(Vec::new());
    let loads = load("push", "block.xmin", PRESS) + &load("pull", "block.xmax", -PRESS);
    let r = run(
        "e1",
        &(between("") + &loads + OPEN + &fatigue("right = [\"push\"]\nleft = [\"pull\"]")),
    );
    println!("E1 {:#}", r.report);
    for (state, hit, free) in [("right", "high", "low"), ("left", "low", "high")] {
        let of = |k: &str| number(r.state(state), &format!("contacts.{k}.normal_force"));
        c.at_most(&format!("E1 {state}, force"), off(of(hit), LOAD), 1e-6);
        c.holds(&format!("E1 {state}, other side"), of(free) == 0.0, "0");
    }
    let worst = r.number("largest_damage.amplitude");
    c.at_most("E1 amplitude", off(worst, 0.5 * PRESS), 1e-6);
    let least = r.array("life").iter().fold(f64::INFINITY, |m, v| m.min(*v));
    let life = 0.5 * (0.5 * PRESS / STRENGTH).powf(1.0 / B);
    c.at_most("E1 life", off(least, life), 1e-5);

    let loads = load("push", "block.xmin", PRESS) + &load("other", "right.xmin", PRESS);
    let text = between("") + &loads + OPEN + &fatigue("right = [\"push\"]\nidle = [\"other\"]");
    let said = refused(&scratch("e3"), "case", &text, &Checkpoint::default());
    let ok = said.contains("state 'idle'") && said.contains("body 'block'");
    c.holds("E3", ok, &said);
    c.finish();
}

/// F1, F2: the entry of the smallest safety in a field of uniform stresses.
fn safety(c: &mut Checks, name: &str, r: &Done) {
    let own = &r.report["stress_error"]["smallest_safety_factor"];
    let whole = &r.report["smallest_safety_factor"];
    println!("{name} {own}\n{whole}");
    let given = number(own, "safety_factor");
    c.at_most(
        &format!("{name}, safety"),
        off(given, number(whole, "safety_factor")),
        1e-12,
    );
    c.at_most(
        &format!("{name}, with the error"),
        off(number(own, "safety_factor_with_error"), given),
        1e-6,
    );
}

#[test]
fn e2_f1_two_states_beside_a_preload() {
    let mut c = Checks(Vec::new());
    let loads = load("push", "block.xmin", PRESS) + &load("less", "block.xmin", 0.25 * PRESS);
    let text = beside() + &loads + OPEN + &fatigue("high = [\"push\"]\nlow = [\"less\"]") + "[stress_error]\n";
    let r = run("e2", &text);
    println!("E2 {}\n{:#}", r.report["open_start"], r.report["states"]);
    for (state, share) in [("high", 1.0), ("low", 0.25)] {
        let s = r.state(state);
        let bolt = number(s, "preloads.bolt.force");
        c.at_most(&format!("E2 {state}, preload"), off(bolt, BOLT), 1e-6);
        let force = number(s, "contacts.face.normal_force");
        c.at_most(&format!("E2 {state}, force"), off(force, share * LOAD), 1e-6);
        c.holds(&format!("E2 {state}, open start"), s["open_start"].is_array(), "there");
    }
    let tightening = &r.report["open_start"][0]["while"];
    c.holds("E2 tightening", tightening == "tightening", &tightening.to_string());
    safety(&mut c, "F1", &r);
    c.finish();
}

#[test]
fn f2_two_materials_that_share_nodes() {
    let mut c = Checks(Vec::new());
    let dir = scratch("f2");
    let mut mesh = hex_box([0.0; 3], [2.0, 1.0, 1.0], [4, 2, 2]).unwrap();
    let left: Vec<bool> = (0..mesh.n_elements())
        .map(|e| mesh.element_nodes(e).iter().map(|&n| mesh.nodes()[n][0]).sum::<f64>() < 8.0)
        .collect();
    let end = mesh.surface_set("ymax").unwrap().to_vec();
    for (name, want) in [("one", true), ("two", false)] {
        let set = (0..left.len()).filter(|&e| left[e] == want).collect();
        mesh.add_element_set(name, set).unwrap();
        let faces = end.iter().copied().filter(|f| left[f.element] == want).collect();
        mesh.add_surface_set(&format!("{name}_end"), faces).unwrap();
    }
    let native = NativeMesh {
        solid: Some(mesh),
        ..Default::default()
    };
    write_file(dir.join("m.rcfdmesh"), &native).unwrap();
    // stretched alike, so that each half has its uniform stress
    let mut text =
        "[mesh]\nsource = \"file\"\nfile = \"m.rcfdmesh\"\n\n[temperature]\nreference = 300.0\nuniform = 300.0\n\n"
            .to_string()
            + &held(&[("xmin", "x"), ("ymin", "y"), ("zmin", "z")]);
    for (name, e, strength) in [("one", 2.0e11, 9.0e8), ("two", 7.0e10, 2.5e8)] {
        text += &format!(
            "[materials.{name}]\nelement_set = \"{name}\"\nyoungs_modulus = {e:?}\npoisson_ratio = 0.0\n\n\
             [temperature.materials.{name}]\nfatigue_strength = [{strength:?}]\n\n\
             [loads.{name}]\nkind = \"traction\"\nset = \"{name}_end\"\ntraction = [0.0, {:?}, 0.0]\n\n",
            5e-4 * e
        );
    }
    text += &fatigue("loaded = [\"one\", \"two\", \"temperature\"]\nrest = [\"temperature\"]")
        .replace(&format!("fatigue_strength = {STRENGTH:?}\n"), "");
    let r = run_in(&dir, "case", &(text + "[stress_error]\n"));
    let node = r.report["smallest_safety_factor"]["node"].as_u64().unwrap() as usize;
    c.holds(
        "F2 place",
        r.nodes[node][0] > 1.0 - 1e-9,
        &format!("{:?}", r.nodes[node]),
    );
    safety(&mut c, "F2", &r);
    c.finish();
}

#[test]
fn h1_h2_the_force_of_a_flat_face_is_no_load_of_a_block() {
    let mut c = Checks(Vec::new());
    let (p, q, ultimate, cycles) = (1.0e8, 2.0e8, 1.2e9, 1.0e5f64);
    let text = "[mesh]\nelement = \"hex8\"\nlengths = [1.0, 0.1, 0.1]\ndivisions = [4, 1, 1]\n\n".to_string()
        + &format!("[materials.metal]\nyoungs_modulus = {STIFF:?}\npoisson_ratio = 0.0\n\n")
        + &held(&[("xmin", "x"), ("ymin", "y"), ("zmin", "z")])
        + &load("pull", "xmax", q)
        + &format!(
            "[flat_faces.end]\nset = \"xmax\"\ndirection = [1.0, 0.0, 0.0]\nforce = {:?}\n",
            p * SIDE * SIDE
        )
        + &fatigue("loaded = [\"pull\"]\nrest = []").replace(
            "mean_stress = \"none\"",
            &format!("mean_stress = \"goodman\"\nultimate_strength = {ultimate:?}"),
        )
        + &format!("[damage.blocks.one]\nstates = [\"loaded\", \"rest\"]\ncycles = {cycles:?}\n");
    let r = run("h1", &text);
    println!("H1 {:#}", r.report["damage"]);
    let s = STRENGTH * (2.0 * cycles).powf(B);
    let want = s * (1.0 - p / ultimate) / (0.5 * q * (1.0 + s / ultimate));
    c.at_most("H1", off(r.number("damage.factor_on_loads"), want), 1e-6);
    let all = s / (0.5 * q + s * (p + 0.5 * q) / ultimate);
    c.holds("H2", off(all, want) > 0.05, &format!("{all:.4} for {want:.4}"));
    c.finish();
}

#[test]
fn g1_the_estimate_knows_the_new_ways() {
    let mut c = Checks(Vec::new());
    let cost = |solver: &str| {
        let text = between("") + &held(&[("block.xmin", "x")]) + &load("push", "block.xmax", PRESS) + solver;
        let setup = SolidCase::parse_toml_in(&text, Path::new(".")).and_then(|c| c.build());
        let setup = setup.unwrap_or_else(|d| panic!("{d:?}\n{text}"));
        let mesh = setup.model.mesh();
        let sets = ["block.xmin", "left.xmax", "block.xmax", "right.xmin"];
        let nodes: BTreeSet<usize> = (sets.iter())
            .flat_map(|s| mesh.surface_set_nodes(s).unwrap().to_vec())
            .collect();
        (Cost::of(&setup).unwrap(), 3 * nodes.len() as u64)
    };
    let (plain, m) = cost("[contact_solver]\ncondense = \"off\"\n");
    let (condensed, _) = cost("[contact_solver]\ncondense = \"on\"\n");
    let (open, _) = cost(OPEN);
    let more = condensed.memory_bytes - plain.memory_bytes;
    let want = 3 * 8 * m * (m + 1) / 2;
    c.holds("G1 memory", more == want, &format!("{more} bytes for {want}"));
    assert!(plain.factorisations[0].usual.is_some());
    for (name, cost, word) in [("condense", condensed, "condense"), ("open start", open, "starts open")] {
        let f = &cost.factorisations[0];
        c.holds(&format!("G1 {name}, usual"), f.usual.is_none(), "none");
        let Time::Unknown(_, why) = cost.time() else {
            panic!("{name}: a time")
        };
        c.holds(&format!("G1 {name}, reason"), why.contains(word), &why);
    }
    c.finish();
}
