//! ADR 1552 (F-1423): the one clock of the windows and the controls the person holds, through the `rcfd-mcp` and `rcfd`
//! binaries over a project with a stored run of five snapshots at uneven times on a box of 2 x 1 x 1 m. C1: moments. C2:
//! events of a monitor. C3: places. C4: play, pause, loop and live (the table is a unit test of
//! `crates/rcfd-workspace/src/windows/stage.rs`). C5: while the person holds a control no tool moves it. C6: the ways back.
//! C7: each tool and its command give the same answer. What is expected is worked out here from what the test stored.

mod common;

use common::{ok, Mcp};
use rcfd_mesh::gen::{box_mesh, Grading};
use rcfd_mesh::Mesh;
use rcfd_tsstore::{Location, Precision, WriteOptions, Writer};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

const L: [f64; 3] = [2.0, 1.0, 1.0];
/// The times (s) of the snapshots; their steps are 10, 20, ... 50.
const TIMES: [f64; 5] = [0.1, 0.2, 0.4, 0.8, 1.6];
/// The monitor `lift` at step 1, 2, ...: the largest value at step 33, the smallest at step 8.
fn lift(step: u64) -> f64 {
    match step {
        33 => 7.123456789012345,
        8 => -3.3333333333333335,
        s => (s as f64 * 0.7).sin(),
    }
}

fn mesh() -> Mesh {
    box_mesh([8, 4, 4], L, [Grading::Uniform; 3]).unwrap()
}

/// The pressure of snapshot `i`: its largest value is inside, not at a corner.
fn p_at(c: [f64; 3], i: usize) -> f64 {
    100.0 * (3.0 * c[0] + i as f64).sin() + 10.0 * (5.0 * c[1]).cos() + c[2] / 3.0
}

struct Proj {
    dir: PathBuf,
    run: String,
    _store: Writer,
    _studio: Mcp,
}

fn d(dir: &Path) -> String {
    dir.display().to_string()
}

fn proj(tag: &str) -> Proj {
    let dir = common::project(&format!("f1423-{tag}"));
    let p = rcfd_project::Project::open(&dir).unwrap();
    let run = p.create_run("cases/cavity.toml", None, "test", json!({})).unwrap().id;
    let mesh = mesh();
    let at = dir.join("runs").join(&run);
    let mut store = Writer::create(&at.join("fields"), &mesh, WriteOptions::default()).unwrap();
    for (i, t) in TIMES.iter().enumerate() {
        let mut s = store.snapshot(10 * (i as u64 + 1), *t).unwrap();
        let v: Vec<f64> = mesh.cell_centres().iter().map(|c| p_at(*c, i)).collect();
        s.field("p", "Pa", Location::Cell, &v, Precision::F64).unwrap();
        s.commit().unwrap();
    }
    let lines: String = (1..=50)
        .map(|s| {
            format!(
                "{}\n",
                json!({"step": s, "residuals": {"p": 1.0 / s as f64}, "monitors": {"lift": lift(s)}})
            )
        })
        .collect();
    std::fs::write(at.join("residuals.jsonl"), lines).unwrap();
    let mut studio = Mcp::start(&["--project", &d(&dir), "--client", "studio", "--read-only", "--canvas"]);
    studio.request("tools/list", json!({}));
    Proj {
        dir,
        run,
        _store: store,
        _studio: studio,
    }
}

/// A client with the windows `flow` (the box and a cut, a probe) and `side` (one patch) open.
fn client(p: &Proj) -> Mcp {
    let mut c = Mcp::start(&["--project", &d(&p.dir)]);
    let box_ = json!({"show": "surface", "field": "p"});
    let cut = json!({"show": "cut", "axis": "z", "at": 0.4, "field": "p"});
    for (name, place, objects) in [
        ("flow", "right", json!({"box": box_, "cut": cut})),
        (
            "side",
            "top-left",
            json!({"wall": {"show": "surface", "field": "p", "patch": "xmax"}}),
        ),
    ] {
        let scene = json!({"version": 1, "run": p.run, "objects": objects});
        ok(&c.call("open_window", json!({"window": name, "scene": scene, "place": place})));
    }
    ok(&c.call(
        "place_probe",
        json!({"window": "flow", "probe": "mid", "field": "p", "at": [1.1, 0.6, 0.6]}),
    ));
    c
}

fn error(r: &Value) -> Value {
    assert_eq!(r["isError"], true, "{r}");
    r["structuredContent"]["error"].clone()
}

fn cli(args: &[&str]) -> (i32, Value) {
    let rcfd = common::binaries().with_file_name(format!("rcfd{}", std::env::consts::EXE_SUFFIX));
    let o = Command::new(rcfd).arg("project").args(args).output().unwrap();
    let code = o.status.code().unwrap();
    let text = String::from_utf8(if code == 0 { o.stdout } else { o.stderr }).unwrap();
    (code, serde_json::from_str(&text).unwrap_or(json!(text)))
}

/// What the person does by hand.
fn hand(p: &Proj, args: &[&str]) -> Value {
    let dir = d(&p.dir);
    let mut a = vec![args[0], &dir];
    a.extend(&args[1..]);
    let (code, v) = cli(&a);
    assert_eq!(code, 0, "{args:?}: {v}");
    v
}

fn windows(c: &mut Mcp) -> Value {
    ok(&c.call("list_windows", json!({})))
}

/// The snapshot of every object and probe of the open windows.
fn snapshots(l: &Value) -> Vec<u64> {
    let of = |w: &Value, k: &str| {
        w[k].as_object()
            .into_iter()
            .flat_map(|m| m.values())
            .map(|v| v["snapshot"].as_u64().unwrap())
            .collect::<Vec<_>>()
    };
    let all = l["windows"].as_array().unwrap().iter();
    all.flat_map(|w| [of(w, "draw"), of(w, "probes")].concat()).collect()
}

/// The stage and the windows, with their bytes.
fn files(p: &Proj) -> Vec<(PathBuf, Vec<u8>)> {
    let mut all: Vec<PathBuf> = std::fs::read_dir(p.dir.join(".rcfd/windows"))
        .unwrap()
        .map(|f| f.unwrap().path())
        .collect();
    all.push(p.dir.join(".rcfd/stage.json"));
    all.sort();
    let read = |f: PathBuf| (f.clone(), std::fs::read(f).unwrap_or_default());
    all.into_iter().map(read).collect()
}

fn vector(v: &Value) -> [f64; 3] {
    [0, 1, 2].map(|k| v[k].as_f64().unwrap())
}

/// ADR 1552 C1.
#[test]
fn c1_a_moment_is_a_stored_snapshot_and_a_time_between_two_is_said() {
    let p = proj("c1");
    let mut c = client(&p);
    let one = |i: usize| json!({"snapshot": i, "step": 10 * (i + 1), "time": TIMES[i]});
    for (to, i, between) in [
        (json!({"snapshot": 1}), 1, None),
        (json!({"step": 40}), 3, None),
        (json!({"time": 0.4}), 2, None),
        (json!({"event": "first"}), 0, None),
        (json!({"event": "last"}), 4, None),
        (json!({"time": 0.7}), 3, Some((2, 3))),
        (json!({"time": 0.5}), 2, Some((2, 3))),
        (json!({"step": 23}), 1, Some((1, 2))),
    ] {
        let r = ok(&c.call("seek", json!({"to": to})));
        eprintln!("C1 {to}: {r}");
        assert_eq!(
            json!({"snapshot": r["snapshot"], "step": r["step"], "time": r["time"]}),
            one(i),
            "{to}"
        );
        assert_eq!(r["stored"], json!(between.is_none()), "{to}");
        let l = windows(&mut c);
        assert!(snapshots(&l).iter().all(|s| *s == i as u64), "{to}: {l}");
        assert_eq!(snapshots(&l).len(), 4);
        let clock = &l["stage"]["clock"];
        assert_eq!((&clock["mode"], &clock["snapshot"]), (&json!("held"), &json!(i)));
        let want = between.map_or(Value::Null, |(a, b)| json!([one(a), one(b)]));
        assert_eq!((&r["between"], &clock["between"]), (&want, &want), "{to}");
    }
    // outside of what is stored: the nearest, which lies between nothing, and what was asked
    let r = ok(&c.call("seek", json!({"to": {"time": 9.0}})));
    assert_eq!(
        json!([r["snapshot"], r["stored"], r["asked"]]),
        json!([4, false, {"time": 9.0}])
    );
    let before = files(&p);
    for to in [
        json!({"snapshot": 5}),
        json!({"step": 10, "time": 0.1}),
        json!({"when": 3}),
        json!({"time": "now"}),
    ] {
        let e = error(&c.call("seek", json!({"to": to})));
        eprintln!("C1 {to}: {}", e["message"]);
        assert!(e["data"]["errors"][0]["key"].as_str().unwrap().starts_with("to"), "{e}");
    }
    assert_eq!(files(&p), before);
}

/// ADR 1552 C2.
#[test]
fn c2_an_event_is_the_extreme_value_the_run_recorded() {
    let p = proj("c2");
    let mut c = client(&p);
    let text = std::fs::read_to_string(p.dir.join("runs").join(&p.run).join("residuals.jsonl")).unwrap();
    let lines: Vec<Value> = text.lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    for (extreme, sign, snapshot, between) in [("max", 1.0, 2, [2, 3]), ("min", -1.0, 0, [0, 0])] {
        let value = |l: &Value| l["monitors"]["lift"].as_f64().unwrap();
        let best = lines
            .iter()
            .max_by(|a, b| (sign * value(a)).total_cmp(&(sign * value(b))))
            .unwrap();
        let r = ok(&c.call("seek", json!({"to": {"monitor": "lift", "extreme": extreme}})));
        eprintln!("C2 {extreme}: {r}");
        assert_eq!(r["event"]["step"], best["step"]);
        assert_eq!(r["event"]["value"].as_f64().unwrap().to_bits(), value(best).to_bits());
        assert_eq!((&r["snapshot"], &r["stored"]), (&json!(snapshot), &json!(false)));
        // step 8 is before the first stored one, so it lies between none
        let named: Vec<&Value> = r["between"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|b| &b["snapshot"])
            .collect();
        let want = if between[0] == between[1] {
            vec![]
        } else {
            between.to_vec()
        };
        assert_eq!(json!(named), json!(want));
    }
    let e = error(&c.call("seek", json!({"to": {"monitor": "drag", "extreme": "max"}})));
    assert!(
        e["data"]["errors"][0]["possible"]
            .as_array()
            .unwrap()
            .contains(&json!("lift")),
        "{e}"
    );
}

/// ADR 1552 C3.
#[test]
fn c3_a_place_is_found_marked_and_looked_at() {
    let p = proj("c3");
    let mut c = client(&p);
    let m = mesh();
    ok(&c.call("seek", json!({"to": {"snapshot": 1}})));
    let wall = m.patch("xmax").unwrap();
    let on_wall: Vec<usize> = (wall.start..wall.start + wall.size).map(|f| m.owner()[f]).collect();
    let p_of = |cell: usize| p_at(m.cell_centres()[cell], 1);
    let best = |cells: &[usize], sign: f64| {
        let mut b = cells[0];
        for &c in cells {
            if sign * p_of(c) > sign * p_of(b) {
                b = c;
            }
        }
        b
    };
    let all: Vec<usize> = (0..m.n_cells()).collect();
    for (window, to, cell) in [
        ("flow", json!({"field": "p", "extreme": "max"}), best(&all, 1.0)),
        ("flow", json!({"field": "p", "extreme": "min"}), best(&all, -1.0)),
        (
            "side",
            json!({"field": "p", "extreme": "max", "object": "wall"}),
            best(&on_wall, 1.0),
        ),
    ] {
        let r = ok(&c.call("seek", json!({"window": window, "to": to})));
        eprintln!("C3 {to}: {r}");
        assert_eq!(
            (&r["moved"], &r["place"]["cell"]),
            (&json!("selection and camera"), &json!(cell))
        );
        assert_eq!(r["place"]["value"].as_f64().unwrap().to_bits(), p_of(cell).to_bits());
        let at = vector(&r["place"]["point"]);
        assert_eq!(at, m.cell_centres()[cell]);
        let l = windows(&mut c);
        let view = &l["windows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|w| w["name"] == window)
            .unwrap()["view"];
        let off = vector(&view["target"])
            .iter()
            .zip(at)
            .map(|(a, b)| (a - b).powi(2))
            .sum::<f64>()
            .sqrt();
        assert!(off <= 1e-12 * 6f64.sqrt(), "{off}");
        let s = &l["stage"]["selection"];
        assert_eq!(
            json!([s["window"], s["cell"], s["snapshot"], s["unit"]]),
            json!([window, cell, 1, "Pa"])
        );
        assert_eq!(s["value"].as_f64().unwrap().to_bits(), p_of(cell).to_bits());
    }
    // the value at the place follows the clock
    ok(&c.call("seek", json!({"to": {"snapshot": 3}})));
    let s = windows(&mut c)["stage"]["selection"].clone();
    let cell = s["cell"].as_u64().unwrap() as usize;
    assert_eq!(
        s["value"].as_f64().unwrap().to_bits(),
        p_at(m.cell_centres()[cell], 3).to_bits()
    );
    for (to, at) in [
        (json!({"object": "box"}), [1.0, 0.5, 0.5]),
        (json!({"probe": "mid"}), [1.1, 0.6, 0.6]),
        (json!({"at": [0.3, 0.3, 0.3]}), [0.3, 0.3, 0.3]),
    ] {
        let r = ok(&c.call("seek", json!({"window": "flow", "to": to})));
        assert_eq!(vector(&r["place"]["point"]), at, "{to}");
    }
    let e = error(&c.call("seek", json!({"to": {"object": "box"}})));
    assert_eq!(e["data"]["errors"][0]["possible"], json!(["flow", "side"]));
    let e = error(&c.call("seek", json!({"window": "flow", "to": {"at": [9, 9, 9]}})));
    assert!(
        e["data"]["errors"][0]["possible"]["distance"].as_f64().unwrap() > 1.0,
        "{e}"
    );
}

/// ADR 1552 C4: the table of `stands` is a unit test; here the modes, through the tools.
#[test]
fn c4_play_pause_loop_and_live() {
    let mut p = proj("c4");
    let mut c = client(&p);
    let clock = |c: &mut Mcp| windows(c)["stage"]["clock"].clone();
    assert_eq!(
        (&clock(&mut c)["mode"], &clock(&mut c)["snapshot"]),
        (&json!("live"), &json!(4))
    );
    // the whole run in 1000 s: five snapshots of 200 s, so it stands at the first
    let r = ok(&c.call("play", json!({"seconds": 1000})));
    assert_eq!(
        json!([r["from"], r["to"], r["loop"], r["seconds"]]),
        json!([0, 4, false, 1000.0])
    );
    assert!((r["rate"].as_f64().unwrap() - 0.005).abs() < 1e-15);
    let now = clock(&mut c);
    assert_eq!((&now["mode"], &now["snapshot"]), (&json!("playing"), &json!(0)));
    assert!((190e3..=200e3).contains(&now["next_ms"].as_f64().unwrap()), "{now}");
    // a range at 1000 snapshots a second is over at once, and stands at its end
    ok(&c.call(
        "play",
        json!({"from": {"time": 0.2}, "to": {"step": 40}, "speed": 1000}),
    ));
    std::thread::sleep(Duration::from_millis(50));
    let now = clock(&mut c);
    assert_eq!((&now["mode"], &now["snapshot"]), (&json!("held"), &json!(3)));
    // the same as a loop goes on, within its range
    ok(&c.call(
        "play",
        json!({"from": {"time": 0.2}, "to": {"step": 40}, "speed": 1000, "loop": true}),
    ));
    std::thread::sleep(Duration::from_millis(50));
    for _ in 0..5 {
        let now = clock(&mut c);
        assert_eq!(now["mode"], "playing");
        assert!((1..=3).contains(&now["snapshot"].as_u64().unwrap()), "{now}");
    }
    let r = ok(&c.call("play", json!({"do": "pause"})));
    assert_eq!(
        (&clock(&mut c)["mode"], &clock(&mut c)["snapshot"]),
        (&json!("held"), &r["snapshot"])
    );
    // from where it stands, to the end
    ok(&c.call("seek", json!({"to": {"snapshot": 2}})));
    let r = ok(&c.call("play", json!({"speed": 0.001, "loop": false})));
    assert_eq!(json!([r["from"], r["to"], r["snapshot"]]), json!([2, 4, 2]));
    // live: the newest, also after the run has stored one more
    ok(&c.call("play", json!({"do": "live"})));
    let mesh = mesh();
    let mut s = p._store.snapshot(60, 3.2).unwrap();
    let v: Vec<f64> = mesh.cell_centres().iter().map(|c| p_at(*c, 5)).collect();
    s.field("p", "Pa", Location::Cell, &v, Precision::F64).unwrap();
    s.commit().unwrap();
    let l = windows(&mut c);
    assert!(snapshots(&l).iter().all(|s| *s == 5), "{l}");
    for a in [
        json!({"seconds": 1, "speed": 1}),
        json!({"speed": 0}),
        json!({"do": "pause", "loop": true}),
        json!({"do": "stop"}),
        json!({"from": {"snapshot": 3}, "to": {"snapshot": 1}}),
    ] {
        error(&c.call("play", a));
    }
}

/// The calls of tools that would move `control` of window `flow`.
fn movers(control: &str) -> Vec<(&'static str, Value)> {
    match control {
        "clock" => vec![
            ("seek", json!({"to": {"snapshot": 0}})),
            ("seek", json!({"to": {"monitor": "lift", "extreme": "max"}})),
            ("play", json!({"seconds": 1})),
            ("play", json!({"do": "pause"})),
            ("play", json!({"do": "live"})),
        ],
        "selection" => vec![
            (
                "seek",
                json!({"window": "flow", "to": {"field": "p", "extreme": "max"}}),
            ),
            ("seek", json!({"window": "flow", "to": {"object": "box"}})),
        ],
        "camera" => vec![
            ("change_scene", json!({"window": "flow", "camera": {"from": "x"}})),
            (
                "change_scene",
                json!({"window": "flow", "camera": {"eye": [9, 9, 9], "target": [0, 0, 0]}}),
            ),
        ],
        _ => vec![
            ("change_scene", json!({"window": "flow", "place": "bottom-left"})),
            ("open_window", json!({"window": "flow", "place": "bottom-left"})),
            ("close_window", json!({"window": "flow"})),
        ],
    }
}

/// The person touches `control` of window `flow`.
fn touch(p: &Proj, control: &str) {
    match control {
        "clock" => hand(p, &["window-seek", "--to", "{\"snapshot\": 2}", "--by-hand"]),
        "selection" => hand(
            p,
            &[
                "window-seek",
                "--window",
                "flow",
                "--to",
                "{\"at\": [0.3, 0.3, 0.3]}",
                "--by-hand",
            ],
        ),
        _ => hand(p, &["window-control", control, "--window", "flow", "--take"]),
    };
}

/// ADR 1552 C5: the person always wins.
#[test]
fn c5_no_tool_moves_what_the_person_holds() {
    let p = proj("c5");
    let mut c = client(&p);
    ok(&c.call("play", json!({"seconds": 1000})));
    let (mut calls, mut moves) = (0, 0);
    for control in ["clock", "selection", "camera", "window"] {
        touch(&p, control);
        let before = files(&p);
        for (tool, args) in movers(control) {
            let e = error(&c.call(tool, args.clone()));
            eprintln!("C5 {control}, {tool} {args}: {}", e["message"]);
            calls += 1;
            moves += usize::from(files(&p) != before);
            assert_eq!(e["code"], 1004);
            assert_eq!(
                json!([e["data"]["held_by"], e["data"]["control"]]),
                json!(["person", control])
            );
            assert!(e["message"].as_str().unwrap().contains("the person holds"), "{e}");
        }
        // the others are still Claude's
        let l = windows(&mut c);
        let held = &l["stage"]["held"];
        assert_eq!(held.as_object().unwrap().len(), 1, "{held}");
        assert!(!held[control].is_null(), "{held}");
        for other in ["clock", "selection", "camera"].iter().filter(|o| **o != control) {
            let (tool, args) = movers(other).remove(0);
            ok(&c.call(tool, args));
        }
        hand(&p, &["window-control", control, "--window", "flow", "--give"]);
    }
    println!("C5: {calls} calls against a control the person held, {moves} moves");
    assert_eq!((calls, moves), (12, 0));

    // a new scene in a window whose camera is held: the scene, not the camera
    touch(&p, "camera");
    let scene =
        json!({"version": 1, "run": p.run, "objects": {"wall": {"show": "surface", "field": "p", "patch": "ymin"}}});
    let r = ok(&c.call("open_window", json!({"window": "flow", "scene": scene})));
    assert_eq!(r["held"], json!(["camera"]));
    // and a place is marked, and the answer says that the camera stayed
    let r = ok(&c.call(
        "seek",
        json!({"window": "flow", "to": {"field": "p", "extreme": "max"}}),
    ));
    assert_eq!(json!([r["moved"], r["held"]]), json!(["selection", ["camera"]]));
    // what is held of a window ends when the person closes it
    let dir = d(&p.dir);
    assert_eq!(cli(&["window-close", &dir, "flow"]).0, 0);
    assert_eq!(windows(&mut c)["stage"]["held"], json!({}));
}

/// ADR 1552 C6.
#[test]
fn c6_a_control_comes_back_by_the_button_or_once_by_a_new_request() {
    let p = proj("c6");
    let mut c = client(&p);
    ok(&c.call("play", json!({"seconds": 1000, "loop": true})));
    let stage = |c: &mut Mcp| windows(c)["stage"].clone();
    // Follow Claude: the replay goes on from where the person stopped it
    touch(&p, "clock");
    touch(&p, "camera");
    assert_eq!(
        json!([stage(&mut c)["clock"]["mode"], stage(&mut c)["clock"]["snapshot"]]),
        json!(["held", 2])
    );
    let r = hand(&p, &["window-control", "all", "--window", "flow", "--give"]);
    assert_eq!(r["changed"], json!(["camera", "clock"]));
    let s = stage(&mut c);
    assert_eq!(s["held"], json!({}));
    assert_eq!(
        json!([s["clock"]["mode"], s["clock"]["snapshot"], s["clock"]["loop"]]),
        json!(["playing", 0, true])
    );
    // a new request, with the call that needs the control
    touch(&p, "clock");
    let again = json!({"to": {"snapshot": 1}, "request": "show me the second moment"});
    let r = ok(&c.call("seek", again.clone()));
    assert_eq!(r["snapshot"], 1);
    assert_eq!(stage(&mut c)["held"], json!({}));
    // the same words do not count twice, in any tool
    touch(&p, "clock");
    let before = files(&p);
    let e = error(&c.call("seek", again));
    eprintln!("C6: {}", e["message"]);
    assert_eq!(json!([e["code"], e["data"]["held_by"]]), json!([1004, "person"]));
    let e = error(&c.call(
        "take_control",
        json!({"control": "clock", "request": " show me the second moment "}),
    ));
    assert_eq!(e["code"], 1004);
    assert_eq!(files(&p), before);
    // take_control, for the controls whose tools carry no request
    for control in ["camera", "window"] {
        touch(&p, control);
        let said = format!("turn it so that I see the {control}");
        let r = ok(&c.call(
            "take_control",
            json!({"control": control, "window": "flow", "request": said}),
        ));
        assert_eq!(json!([r["was_held"], r["held_by_person"]]), json!([true, false]));
        let (tool, args) = movers(control).remove(0);
        ok(&c.call(tool, args));
    }
    for a in [
        json!({"control": "clock"}),
        json!({"control": "clock", "request": "  "}),
        json!({"control": "camera", "request": "a"}),
    ] {
        error(&c.call("take_control", a));
    }
    let journal = std::fs::read_to_string(p.dir.join(".rcfd/edits.jsonl")).unwrap_or_default();
    assert!(
        journal.contains("show me the second moment"),
        "the request is in the journal"
    );
}

/// ADR 1552 C7: two projects of the same make, one driven by the tools, one by the commands.
#[test]
fn c7_the_tool_and_its_command_give_the_same_answer() {
    let (t, k) = (proj("c7t"), proj("c7c"));
    let mut m = client(&t);
    let _other = client(&k);
    let dir = d(&k.dir);
    let same = |v: &Value, p: &Proj| {
        let mut v: Value = serde_json::from_str(&v.to_string().replace(&p.run, "RUN")).unwrap();
        v.as_object_mut().unwrap().remove("hash");
        v
    };
    let calls: [(&str, &str, Value, &[&str]); 9] = [
        (
            "seek",
            "window-seek",
            json!({"to": {"time": 0.7}}),
            &["--to", "{\"time\": 0.7}"],
        ),
        (
            "seek",
            "window-seek",
            json!({"to": {"monitor": "lift", "extreme": "max"}}),
            &["--to", "{\"monitor\": \"lift\", \"extreme\": \"max\"}"],
        ),
        (
            "seek",
            "window-seek",
            json!({"to": {"snapshot": 7}}),
            &["--to", "{\"snapshot\": 7}"],
        ),
        (
            "seek",
            "window-seek",
            json!({"window": "flow", "to": {"probe": "mid"}}),
            &["--window", "flow", "--to", "{\"probe\": \"mid\"}"],
        ),
        (
            "play",
            "window-play",
            json!({"seconds": 500, "loop": true, "from": {"event": "first"}}),
            &["--seconds", "500", "--loop", "on", "--from", "{\"event\": \"first\"}"],
        ),
        ("play", "window-play", json!({"do": "pause"}), &["--do", "pause"]),
        (
            "play",
            "window-play",
            json!({"speed": 0.01, "to": {"step": 30}, "from": {"step": 10}}),
            &["--speed", "0.01", "--to", "{\"step\": 30}", "--from", "{\"step\": 10}"],
        ),
        ("play", "window-play", json!({"do": "live"}), &["--do", "live"]),
        (
            "take_control",
            "window-control",
            json!({"control": "clock", "request": "go on"}),
            &["clock", "--request", "go on"],
        ),
    ];
    for (tool, command, args, flags) in calls {
        let r = m.call(tool, args);
        let mut a = vec![command, dir.as_str()];
        a.extend(flags);
        let (code, v) = cli(&a);
        eprintln!("C7 {tool}: exit {code}, {v}");
        if r["isError"] == true {
            let e = error(&r);
            assert_eq!(code, 1);
            assert_eq!(
                same(&json!({"c": e["code"], "m": e["message"], "d": e["data"]}), &t),
                same(&json!({"c": v["code"], "m": v["message"], "d": v["data"]}), &k)
            );
        } else {
            assert_eq!(code, 0, "{v}");
            assert_eq!(same(&ok(&r), &t), same(&v, &k));
        }
    }
    for bad in [
        &["window-control", dir.as_str(), "clock"][..],
        &["window-control", dir.as_str(), "clock", "--take", "--give"],
        &["window-play", dir.as_str(), "--loop", "maybe"],
        &["window-seek", dir.as_str()],
    ] {
        assert_eq!(cli(bad).0, 2, "{bad:?}");
    }
}
