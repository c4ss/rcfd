//! F-1532 (ADR 1637): a window that shows a run while it computes, through the `rcfd-mcp` and `rcfd` binaries over runs whose
//! files are written here as the runner writes them, so that every time and state is known. L1: the values and points are
//! those of the lines. L2: a file that grows, has half a line or becomes shorter. L3, L4: the time so far and the time left
//! by hand, and when there is none. L5: the words. L6: refusals. L7: the life of the window. L8: tool and command line. L9:
//! the clock of the other windows.

mod common;

use common::Mcp;
use rcfd_mesh::gen::{box_mesh, Grading};
use rcfd_project::Project;
use rcfd_tsstore::{Location, Precision, WriteOptions, Writer};
use serde_json::{json, Value};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

struct Proj {
    dir: PathBuf,
    /// The Studio's reading server, which makes the project open in a Studio.
    _studio: Mcp,
}

fn d(dir: &Path) -> String {
    dir.display().to_string()
}

fn proj(tag: &str) -> Proj {
    let dir = common::project(&format!("f1532-{tag}"));
    let steady = common::cavity(12, 400).replace("tolerance_p = 1e-14", "tolerance_p = 1e-9");
    // five watched values, one more than a window shows by itself
    let more: String = ["b", "c", "d", "e"]
        .iter()
        .map(|n| format!("[reports.{n}]\ntype = \"volume_average\"\nfield = \"p\"\n"))
        .collect();
    std::fs::write(dir.join("cases/steady.toml"), steady + &more).unwrap();
    let timed = common::cavity(12, 400)
        .replace("\"simplec\"", "\"piso\"")
        .replace("max_iterations = 400", "dt = 0.01\nend_time = 2.0");
    std::fs::write(dir.join("cases/timed.toml"), timed).unwrap();
    let mut studio = Mcp::start(&["--project", &d(&dir), "--client", "studio", "--read-only", "--canvas"]);
    studio.request("tools/list", json!({}));
    Proj { dir, _studio: studio }
}

/// `2026-12-27T10:00:00.000Z` and `s` seconds, below one hour.
fn at(s: f64) -> String {
    let ms = (s * 1e3).round() as u64;
    format!(
        "2026-12-27T10:{:02}:{:02}.{:03}Z",
        ms / 60_000,
        ms / 1000 % 60,
        ms % 1000
    )
}

struct Run {
    id: String,
    dir: PathBuf,
}

impl Run {
    fn new(p: &Proj, case: &str, settings: Value) -> Run {
        let id = Project::open(&p.dir)
            .unwrap()
            .create_run(case, None, "test", settings)
            .unwrap()
            .id;
        let dir = p.dir.join("runs").join(&id);
        Run { id, dir }
    }

    fn append(&self, file: &str, text: &str) {
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.dir.join(file))
            .unwrap();
        f.write_all(text.as_bytes()).unwrap();
    }

    fn event(&self, s: f64, mut v: Value) {
        v["t"] = json!(at(s));
        self.append("events.jsonl", &format!("{v}\n"));
    }

    fn start(&self, s: f64, steady: bool) {
        let start = json!({"event": "start", "seq": 1, "cells": 144, "steady": steady});
        self.event(
            s,
            json!({"kind": "solver", "event": "solver", "solver_seq": 1, "solver": start}),
        );
    }

    fn state(&self, s: f64, to: &str) {
        self.event(
            s,
            json!({"kind": "state", "event": "state", "to": to, "state": to, "reason": ""}),
        );
    }

    fn status(&self, state: &str, updated: f64, reason: Option<&str>) {
        let mut v = json!({"state": state, "step": 0, "time": 0.0, "pid": null, "updated": at(updated)});
        if let Some(r) = reason {
            v["reason"] = json!(r);
        }
        std::fs::write(self.dir.join("status.json"), v.to_string()).unwrap();
    }

    fn finish(&self, finish: Value) {
        std::fs::write(
            self.dir.join("metrics.json"),
            json!({ "solver_finish": finish }).to_string(),
        )
        .unwrap();
    }

    /// The line of `step`; the numbers have no short decimal form, so that a rounded one would be seen.
    fn line(&self, step: u64, dt: f64) {
        let x = step as f64;
        let v = json!({"step": step, "time": x * dt,
            "residuals": {"u": 1.0 / (3.0 * x), "p": 1.0 / (7.0 * x), "continuity": 1e-3 / (11.0 * x)},
            "monitors": {"lid_drag": (x / 9.0).sin() / 3.0, "e": 5.0 + 1.0 / x}});
        self.append("residuals.jsonl", &format!("{v}\n"));
    }

    fn lines(&self) -> Vec<Value> {
        let text = std::fs::read_to_string(self.dir.join("residuals.jsonl")).unwrap();
        text.lines().map(|l| serde_json::from_str(l).unwrap()).collect()
    }
}

fn client(dir: &Path) -> Mcp {
    Mcp::start(&["--project", &d(dir)])
}

fn ok(r: &Value) -> Value {
    common::ok(r)
}

fn error(r: &Value) -> Value {
    assert_eq!(r["isError"], true, "{r}");
    r["structuredContent"]["error"].clone()
}

fn progress(run: &str) -> Value {
    json!({"version": 1, "chart": {"of": "progress", "run": run}})
}

fn open(c: &mut Mcp, window: &str, run: &str) {
    ok(&c.call("open_window", json!({"window": window, "scene": progress(run)})));
}

fn window(c: &mut Mcp, name: &str) -> Value {
    let v = ok(&c.call("list_windows", json!({})));
    let all = v["windows"].as_array().unwrap();
    all.iter().find(|w| w["name"] == name).unwrap().clone()
}

/// The points of the chart in window `name`.
fn points(c: &mut Mcp, name: &str) -> Value {
    ok(&c.call(
        "sample_field",
        json!({"window": name, "history": true, "max_points": 1000}),
    ))["chart"]
        .clone()
}

fn plot<'a>(chart: &'a Value, name: &str) -> &'a Value {
    let all = chart["plots"].as_array().unwrap();
    all.iter()
        .find(|p| p["name"] == name)
        .unwrap_or_else(|| panic!("no plot {name}: {chart}"))
}

fn names(list: &Value) -> Vec<&str> {
    let all = list.as_array().unwrap().iter();
    all.map(|s| s["name"].as_str().unwrap()).collect()
}

fn near(a: &Value, b: f64, what: &str) {
    let a = a.as_f64().unwrap_or_else(|| panic!("{what}: {a}"));
    assert!((a - b).abs() <= 1e-12 * b.abs(), "{what}: {a} and {b}");
}

#[test]
fn l1_the_values_are_those_of_the_lines() {
    let p = proj("values");
    let mut c = client(&p.dir);
    for (name, case, dt) in [
        ("steady", "cases/steady.toml", 0.0),
        ("timed", "cases/timed.toml", 0.01),
    ] {
        let r = Run::new(&p, case, json!({}));
        r.start(0.0, dt == 0.0);
        for s in 1..=60 {
            r.line(s, dt);
        }
        r.status("running", 30.0, None);
        let mut scene = progress(&r.id);
        scene["chart"]["watch"] = json!(["lid_drag"]);
        ok(&c.call("open_window", json!({"window": name, "scene": scene})));
        let rows = r.lines();
        let last = rows.last().unwrap();
        let x = |v: &Value| {
            if dt == 0.0 {
                v["step"].as_f64()
            } else {
                v["time"].as_f64()
            }
        };
        let seen = window(&mut c, name)["chart"].clone();
        let whole = points(&mut c, name);
        assert_eq!(seen["x"]["name"], if dt == 0.0 { "iteration" } else { "time" });
        assert_eq!(seen["x"]["unit"], if dt == 0.0 { "" } else { "s" });
        assert_eq!((&seen["of"], &seen["run"]), (&json!("progress"), &json!(r.id)));
        assert_eq!(seen["step"], 60, "{seen}");
        assert_eq!(seen["time"], if dt == 0.0 { Value::Null } else { last["time"].clone() });
        let mut series = 0;
        for (plot_name, group) in [("residuals", "residuals"), ("lid_drag", "monitors")] {
            let (now, all) = (plot(&seen, plot_name), plot(&whole, plot_name));
            assert_eq!(now["log"], group == "residuals");
            for (s, w) in now["series"]
                .as_array()
                .unwrap()
                .iter()
                .zip(all["series"].as_array().unwrap())
            {
                let n = s["name"].as_str().unwrap();
                series += 1;
                assert!(s.get("points").is_none(), "a list gives no points: {s}");
                assert_eq!(
                    s["value"].as_f64().unwrap().to_bits(),
                    last[group][n].as_f64().unwrap().to_bits()
                );
                assert_eq!(s["x"].as_f64(), x(last));
                assert_eq!((&s["name"], &s["value"], &s["x"]), (&w["name"], &w["value"], &w["x"]));
                assert_eq!(w["points"]["of"], 60);
                for (i, row) in rows.iter().enumerate() {
                    assert_eq!(w["points"]["x"][i].as_f64(), x(row), "{name} {n} {i}");
                    assert_eq!(w["points"]["y"][i], row[group][n], "{name} {n} {i}");
                }
            }
        }
        assert_eq!(series, 4);
        assert_eq!(names(&plot(&seen, "residuals")["series"]), ["continuity", "p", "u"]);
        assert_eq!(
            (&plot(&seen, "residuals")["unit"], &plot(&seen, "lid_drag")["unit"]),
            (&json!(""), &json!("N"))
        );
        // the targets are limits of a steady run only
        let limits = &plot(&seen, "residuals")["limits"];
        if dt == 0.0 {
            assert_eq!(
                *limits,
                json!([{"name": "target of u", "value": 1e-14}, {"name": "target of p", "value": 1e-9}])
            );
            assert_eq!(seen["left_out"], json!(["b", "c", "d", "e"]));
            open(&mut c, name, &r.id);
            let seen = window(&mut c, name)["chart"].clone();
            // five watched values: the first four, and the name of the other; one that is not recorded yet has no value
            assert_eq!(names(&seen["plots"]), ["residuals", "b", "c", "d", "e"]);
            assert_eq!(seen["left_out"], json!(["lid_drag"]));
            assert_eq!(
                plot(&seen, "b")["series"],
                json!([{"name": "b", "x": null, "value": null}])
            );
            assert_eq!(plot(&seen, "b")["unit"], Value::Null);
        } else {
            assert_eq!(*limits, json!([]));
        }
    }
    // thinned: the first, the last and the extremes stay
    let r = Run::new(&p, "cases/steady.toml", json!({}));
    for s in 1..=5000 {
        r.line(s, 0.0);
    }
    open(&mut c, "steady", &r.id);
    let v = points(&mut c, "steady");
    let u = &plot(&v, "residuals")["series"][2]["points"];
    let (x, n) = (u["x"].as_array().unwrap(), u["y"].as_array().unwrap().len());
    assert!(x.len() == n && n <= 1000 && n > 500, "{n}");
    assert_eq!(
        (&u["of"], &x[0], &x[n - 1]),
        (&json!(5000), &json!(1.0), &json!(5000.0))
    );
}

#[test]
fn l2_a_file_that_grows_is_read_as_a_fresh_engine_reads_it() {
    let p = proj("grows");
    let mut c = client(&p.dir);
    let r = Run::new(&p, "cases/steady.toml", json!({}));
    r.status("running", 10.0, None);
    open(&mut c, "w", &r.id);
    let same = |c: &mut Mcp, step: Value, what: &str| {
        let mut fresh = client(&p.dir);
        let (a, b) = (points(c, "w"), points(&mut fresh, "w"));
        assert_eq!(a["step"], step, "{what}");
        assert_eq!(a, b, "{what}");
    };
    same(&mut c, Value::Null, "no line");
    for s in 1..=20 {
        r.line(s, 0.0);
    }
    same(&mut c, json!(20), "20 lines");
    r.line(21, 0.0);
    same(&mut c, json!(21), "one more");
    // the runner is in the middle of a line
    let whole = std::fs::read(r.dir.join("residuals.jsonl")).unwrap();
    r.line(22, 0.0);
    let more = std::fs::read(r.dir.join("residuals.jsonl")).unwrap();
    let cut = whole.len() + (more.len() - whole.len()) / 2;
    std::fs::write(r.dir.join("residuals.jsonl"), &more[..cut]).unwrap();
    same(&mut c, json!(21), "half a line");
    std::fs::write(r.dir.join("residuals.jsonl"), &more).unwrap();
    same(&mut c, json!(22), "the other half");
    std::fs::write(
        r.dir.join("residuals.jsonl"),
        &whole[..whole.iter().position(|b| *b == b'\n').unwrap() + 1],
    )
    .unwrap();
    same(&mut c, json!(1), "shorter");
}

#[test]
fn l3_l4_the_time_so_far_and_the_time_left() {
    let p = proj("left");
    let mut c = client(&p.dir);
    let mut look = |r: &Run| {
        open(&mut c, "w", &r.id);
        window(&mut c, "w")["chart"].clone()
    };
    let run = |case: &str, dt: f64, first: u64, last: u64, settings: Value| {
        let r = Run::new(&p, case, settings);
        r.start(2.0, dt == 0.0);
        for s in first..=last {
            r.line(s, dt);
        }
        r
    };
    let (steady, timed) = ("cases/steady.toml", "cases/timed.toml");
    // 100 of at most 400 in 30 s: 99 steps after the first, 300 to go
    let r = run(steady, 0.0, 1, 100, json!({}));
    r.status("running", 32.0, None);
    let v = look(&r);
    near(&v["elapsed_s"], 30.0, "steady");
    near(&v["left"]["seconds"], 30.0 * 300.0 / 99.0, "steady");
    assert_eq!(
        (&v["left"]["to"], &v["left"]["at_most"]),
        (&json!("max_iterations"), &json!(true))
    );
    // t = 0.5 s of 2 s
    let r = run(timed, 0.01, 1, 50, json!({}));
    r.status("running", 32.0, None);
    let v = look(&r);
    near(&v["left"]["seconds"], 30.0 * (2.0 - 0.5) / (0.5 - 0.01), "in time");
    assert_eq!(
        (&v["left"]["to"], &v["left"]["at_most"]),
        (&json!("end_time"), &json!(false))
    );
    // paused from 10 to 22 s, and from 25 s to 26 s: 13 s less
    let r = run(steady, 0.0, 1, 100, json!({}));
    for (s, to) in [(10.0, "paused"), (22.0, "running"), (25.0, "paused"), (26.0, "running")] {
        r.state(s, to);
    }
    r.status("running", 32.0, None);
    let v = look(&r);
    near(&v["elapsed_s"], 17.0, "paused in between");
    near(&v["left"]["seconds"], 17.0 * 300.0 / 99.0, "paused in between");
    // its own number of steps comes first, counted from where a continued run began
    let r = run(steady, 0.0, 101, 150, json!({"max_steps": 80}));
    r.status("running", 12.0, None);
    let v = look(&r);
    near(&v["left"]["seconds"], 10.0 * 30.0 / 49.0, "max_steps");
    assert_eq!(v["left"]["to"], "max_steps");
    // a continued run goes to the same end
    let r = run(steady, 0.0, 101, 150, json!({}));
    r.status("running", 12.0, None);
    near(&look(&r)["left"]["seconds"], 10.0 * 250.0 / 49.0, "continued");

    // L4: no basis. Ten steps after the first are enough, nine are not
    let r = run(steady, 0.0, 1, 10, json!({}));
    r.status("running", 12.0, None);
    assert_eq!(look(&r)["left"], Value::Null, "9 steps");
    r.line(11, 0.0);
    assert!(look(&r)["left"].is_object(), "10 steps");
    r.status("paused", 12.0, None);
    r.state(12.0, "paused");
    let v = look(&r);
    assert_eq!(v["left"], Value::Null, "paused");
    near(&v["elapsed_s"], 10.0, "paused");
    r.status("finished", 13.0, None);
    r.finish(json!({"state": "converged", "elapsed_s": 9.5}));
    let v = look(&r);
    assert_eq!(v["left"], Value::Null, "ended");
    near(&v["elapsed_s"], 9.5, "the solver's own time");
    let r = run(steady, 0.0, 1, 100, json!({}));
    r.start(20.0, true);
    r.status("running", 32.0, None);
    assert_eq!(look(&r)["left"], Value::Null, "two starts");
}

#[test]
fn l5_the_words() {
    let p = proj("words");
    let mut c = client(&p.dir);
    let mut look = |r: &Run| {
        open(&mut c, "w", &r.id);
        let v = ok(&c.call("list_windows", json!({})));
        let chart = v["windows"][0]["chart"].clone();
        (chart, v["value_states"][&r.id].clone())
    };
    let run = |last: u64| {
        let r = Run::new(&p, "cases/steady.toml", json!({}));
        r.start(0.0, true);
        (1..=last).for_each(|s| r.line(s, 0.0));
        r
    };
    let r = Run::new(&p, "cases/steady.toml", json!({}));
    r.status("queued", 0.0, None);
    let (v, _) = look(&r);
    assert_eq!(
        (&v["state"], &v["says"]),
        (&json!("queued"), &json!("Waiting to start."))
    );
    assert_eq!(v["unusual"], json!([]));

    let r = run(101);
    r.status("running", 100.0, None);
    let (v, worth) = look(&r);
    let running = "Running: iteration 101 of at most 400, 1 min 40 s so far, at most about 4 min 59 s left.";
    assert_eq!(v["says"], running);
    assert_eq!(worth["state"], "running");
    r.status("paused", 100.0, None);
    assert_eq!(
        look(&r).0["says"],
        "Paused: iteration 101 of at most 400, 1 min 40 s so far."
    );

    // a run that ran away says so while it still computes, in the solver's words
    let warning = "The turbulence left its range at iteration 3. More of it.";
    let w = json!({"event": "warning", "kind": "turbulence_range", "message": warning});
    r.event(
        50.0,
        json!({"kind": "solver", "event": "solver", "solver_seq": 2, "solver": w}),
    );
    r.status("running", 100.0, None);
    let (v, worth) = look(&r);
    assert_eq!(worth["state"], "ran_away");
    assert_eq!(v["says"], format!("{running} {}", worth["says"].as_str().unwrap()));
    assert_eq!(v["unusual"], json!([worth["notices"][0]["says"]]));
    assert_eq!(v["unusual"][0], "The turbulence left its range at iteration 3");

    for (solver, state) in [("converged", "own_rule_met"), ("not_converged", "own_rule_not_met")] {
        let r = run(101);
        r.status("finished", 100.0, None);
        r.finish(json!({"state": solver, "elapsed_s": 90.0}));
        let (v, worth) = look(&r);
        assert_eq!(worth["state"], state);
        let says = format!(
            "Ended: iteration 101 of at most 400, 1 min 30 s in all. {}",
            worth["says"].as_str().unwrap()
        );
        assert_eq!(v["says"], says);
        assert_eq!(v["unusual"], json!([]));
    }
    let r = run(3);
    let reason = "the residuals are not finite";
    r.status("failed", 4.0, Some(reason));
    r.finish(json!({"state": "diverged", "elapsed_s": 4.0}));
    let (v, worth) = look(&r);
    assert_eq!(worth["state"], "ran_away");
    assert!(
        v["says"]
            .as_str()
            .unwrap()
            .starts_with("Failed: iteration 3 of at most 400, 4 s in all. "),
        "{v}"
    );
    assert_eq!(v["unusual"], json!([reason]));
}

#[test]
fn l6_a_wrong_value_is_refused_at_its_key() {
    let p = proj("refused");
    let mut c = client(&p.dir);
    let r = Run::new(&p, "cases/steady.toml", json!({}));
    let id = &r.id;
    let all = json!(["b", "c", "d", "e", "lid_drag"]);
    let chart = |v: Value| json!({"version": 1, "chart": v});
    let nine: Vec<String> = (0..9).map(|k| format!("n{k}")).collect();
    let cases = [
        (
            chart(json!({"of": "progress", "run": "r-1"})),
            "scene.chart.run",
            json!([id]),
        ),
        (chart(json!({"of": "progress"})), "scene.chart.run", json!([id])),
        (
            chart(json!({"of": "torque", "run": id})),
            "scene.chart.of",
            json!(["progress"]),
        ),
        (
            chart(json!({"of": "progress", "run": id, "field": "p"})),
            "scene.chart.field",
            json!(["of", "run", "watch"]),
        ),
        (
            chart(json!({"of": "progress", "run": id, "watch": ["b", "lift"]})),
            "scene.chart.watch[1]",
            all.clone(),
        ),
        (
            chart(json!({"of": "progress", "run": id, "watch": ["b", "b"]})),
            "scene.chart.watch[1]",
            Value::Null,
        ),
        (
            chart(json!({"of": "progress", "run": id, "watch": []})),
            "scene.chart.watch",
            all.clone(),
        ),
        (
            chart(json!({"of": "progress", "run": id, "watch": nine})),
            "scene.chart.watch",
            all.clone(),
        ),
        (chart(json!("progress")), "scene.chart", json!(["of", "run", "watch"])),
        (
            json!({"version": 2, "chart": {"of": "progress", "run": id}}),
            "scene.version",
            json!([1]),
        ),
        (
            json!({"version": 1, "chart": {"of": "progress", "run": id}, "camera": {}}),
            "scene.camera",
            json!(["version", "chart"]),
        ),
        (
            json!({"version": 1, "chart": {"of": "progress", "run": id}, "objects": {"a": {"show": "surface"}}}),
            "scene.objects",
            json!(["version", "chart"]),
        ),
    ];
    for (scene, key, possible) in cases {
        let e = error(&c.call("open_window", json!({"window": "w", "scene": scene})));
        assert_eq!(e["code"], 1003, "{key}: {e}");
        let first = &e["data"]["errors"][0];
        assert_eq!(first["key"], key, "{e}");
        assert_eq!(first.get("possible").cloned().unwrap_or(Value::Null), possible, "{key}");
    }
    assert!(!p.dir.join(".rcfd/windows/w.json").exists());
    // the names it may have
    let mut scene = progress(id);
    scene["chart"]["watch"] = json!(["lid_drag", "b"]);
    ok(&c.call("open_window", json!({"window": "w", "scene": scene})));
    let v = window(&mut c, "w")["chart"].clone();
    assert_eq!(names(&v["plots"]), ["residuals", "lid_drag", "b"]);
    assert_eq!(v["left_out"], json!(["c", "d", "e"]));
}

/// A run with one stored snapshot of `p`.
fn stored(p: &Proj) -> Run {
    let r = Run::new(p, "cases/steady.toml", json!({}));
    let mesh = box_mesh([4, 2, 2], [2.0, 1.0, 1.0], [Grading::Uniform; 3]).unwrap();
    let mut w = Writer::create(&r.dir.join("fields"), &mesh, WriteOptions::default()).unwrap();
    for step in 1..=3 {
        let mut s = w.snapshot(step, 0.0).unwrap();
        let v: Vec<f64> = mesh.cell_centres().iter().map(|c| c[0]).collect();
        s.field("p", "Pa", Location::Cell, &v, Precision::F64).unwrap();
        s.commit().unwrap();
    }
    w.finish().unwrap();
    r
}

#[test]
fn l7_the_life_of_the_window() {
    let p = proj("life");
    let mut c = client(&p.dir);
    let r = stored(&p);
    let picture = json!({"version": 1, "run": r.id, "objects": {"box": {"show": "surface", "field": "p"}}});
    for n in ["a", "b", "c", "d"] {
        open(&mut c, n, &r.id);
    }
    let e = error(&c.call("open_window", json!({"window": "e", "scene": progress(&r.id)})));
    assert_eq!(
        (&e["code"], &e["data"]["possible"]),
        (&json!(1004), &json!(["a", "b", "c", "d"]))
    );
    let (dir, rcfd) = (
        d(&p.dir),
        common::binaries().with_file_name(format!("rcfd{}", std::env::consts::EXE_SUFFIX)),
    );
    let pin = |more: &[&str]| {
        let o = Command::new(&rcfd)
            .args(["project", "window-pin", &dir, "a"])
            .args(more)
            .output()
            .unwrap();
        assert!(o.status.success(), "{o:?}");
    };
    pin(&[]);
    assert_eq!(error(&c.call("close_window", json!({"window": "a"})))["code"], 1004);
    pin(&["--off"]);
    ok(&c.call("close_window", json!({"window": "a"})));
    assert!(
        window(&mut c, "a").get("chart").is_none(),
        "a closed window reads nothing"
    );
    assert_eq!(ok(&c.call("open_window", json!({"window": "a"})))["did"], "reopened");
    assert_eq!(window(&mut c, "a")["chart"]["run"], json!(r.id));

    // only its place is changed, and no probe stands in it
    for args in [
        json!({"window": "a", "object": "box", "set": {"show": "surface"}}),
        json!({"window": "a", "camera": {"from": "x"}}),
    ] {
        assert_eq!(error(&c.call("change_scene", args))["code"], 1004);
    }
    assert_eq!(
        ok(&c.call("change_scene", json!({"window": "a", "place": "left"})))["changed"],
        json!(["place"])
    );
    let probe = json!({"window": "a", "probe": "nose", "field": "p", "at": [0.1, 0.1, 0.1]});
    assert_eq!(error(&c.call("place_probe", probe.clone()))["code"], 1004);

    // a picture in its place, with a probe that has a run of its own, and back: the probe is gone and said to be
    ok(&c.call("open_window", json!({"window": "a", "scene": picture})));
    assert!(window(&mut c, "a").get("chart").is_none());
    let mut own = probe;
    own["run"] = json!(r.id);
    ok(&c.call("place_probe", own));
    let back = ok(&c.call("open_window", json!({"window": "a", "scene": progress(&r.id)})));
    assert!(back["probes_gone"]["nose"].is_string(), "{back}");
    let w = window(&mut c, "a");
    assert!(w["chart"].is_object() && w.get("probes").is_none(), "{w}");
    // the scene as the list gives it is taken again
    let again = ok(&c.call("open_window", json!({"window": "a", "scene": w["scene"]})));
    assert_eq!(again["did"], "reused");

    // the run is gone: the open window says so, and a closed one does not come back
    ok(&c.call("close_window", json!({"window": "a"})));
    std::fs::remove_dir_all(&r.dir).unwrap();
    let e = error(&c.call("open_window", json!({"window": "a"})));
    assert_eq!(
        (&e["code"], &e["data"]["errors"][0]["key"]),
        (&json!(1003), &json!("scene.chart.run"))
    );
    let b = window(&mut c, "b")["chart"].clone();
    assert!(b["error"].is_string() && b.get("plots").is_none(), "{b}");
}

#[test]
fn l8_the_tool_and_its_command_give_the_same_answer() {
    let p = proj("command");
    let mut c = client(&p.dir);
    let r = Run::new(&p, "cases/steady.toml", json!({}));
    r.start(0.0, true);
    (1..=40).for_each(|s| r.line(s, 0.0));
    r.status("running", 20.0, None);
    let (dir, rcfd) = (
        d(&p.dir),
        common::binaries().with_file_name(format!("rcfd{}", std::env::consts::EXE_SUFFIX)),
    );
    let cli = |args: &[&str]| -> Value {
        let o = Command::new(&rcfd).arg("project").args(args).output().unwrap();
        assert!(o.status.success(), "{o:?}");
        serde_json::from_slice(&o.stdout).unwrap()
    };
    let scene = progress(&r.id).to_string();
    let opened = cli(&["window-open", &dir, "by-command", "--scene", &scene]);
    let by_tool = ok(&c.call("open_window", json!({"window": "by-command"})));
    assert_eq!((&opened["did"], &by_tool["did"]), (&json!("opened"), &json!("reused")));
    assert_eq!(
        cli(&["window-list", &dir])["windows"],
        ok(&c.call("list_windows", json!({})))["windows"]
    );
    let points = cli(&[
        "sample",
        &dir,
        "--window",
        "by-command",
        "--history",
        "--max-points",
        "1000",
    ]);
    let args = json!({"window": "by-command", "history": true, "max_points": 1000});
    let mut tool = ok(&c.call("sample_field", args));
    // the record of the run is there in both
    assert_eq!(tool["value_states"][&r.id]["state"], "running");
    tool.as_object_mut().unwrap().remove("value_states");
    let mut points = points;
    points.as_object_mut().unwrap().remove("value_states");
    assert_eq!(points, tool);
}

#[test]
fn l9_the_clock_of_the_other_windows_does_not_see_a_chart() {
    let p = proj("clock");
    let mut c = client(&p.dir);
    let (shown, other) = (stored(&p), stored(&p));
    let picture = json!({"version": 1, "run": shown.id, "objects": {"box": {"show": "surface", "field": "p"}}});
    ok(&c.call("open_window", json!({"window": "picture", "scene": picture})));
    let before = ok(&c.call("list_windows", json!({})));
    assert_eq!(before["stage"]["clock"]["run"], json!(shown.id));
    // its name comes first, so that a clock that took any run would take this one
    open(&mut c, "a", &other.id);
    let after = ok(&c.call("list_windows", json!({})));
    assert_eq!(after["stage"], before["stage"]);
    assert_eq!(after["windows"][1]["draw"], before["windows"][0]["draw"]);
}
