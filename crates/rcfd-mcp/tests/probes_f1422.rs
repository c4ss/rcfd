//! ADR 1543 (F-1422): probes in the scene of a window and values at places, through the `rcfd-mcp` and `rcfd` binaries over
//! a project with a stored run of three snapshots on one box of 2 x 1 x 1 m and a uniform flow along x. P1: values at
//! points and along a line are the numbers stored. P2: a history is what one call for each snapshot gives. P3: each tool
//! and its command give the same answer. P4: a place on a patch. P5: a probe outside the mesh is refused with the nearest
//! place inside, which is then taken. P6: a wrong value is refused at its key and changes nothing. P7: a probe as a monitor
//! of the case, which the next run records. P8: a run that stores more is shown without a write.

mod common;

use common::Mcp;
use rcfd_mesh::gen::{box_mesh, Grading};
use rcfd_mesh::Mesh;
use rcfd_tsstore::{Location, Precision, WriteOptions, Writer};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::Command;

/// The box (m) and its cells.
const L: [f64; 3] = [2.0, 1.0, 1.0];
const N: [usize; 3] = [8, 4, 4];

fn mesh() -> Mesh {
    box_mesh(N, L, [Grading::Uniform; 3]).unwrap()
}

/// The pressure stored in snapshot `i` at `c`: digits that no rounding hides.
fn p_at(c: [f64; 3], i: u64) -> f64 {
    100.0 * c[0] + 10.0 * c[1] + c[2] + (i as f64) / 3.0
}

fn snapshot(w: &mut Writer, mesh: &Mesh, i: u64) {
    let mut s = w.snapshot(10 * (i + 1), 0.0).unwrap();
    let all = |f: &dyn Fn([f64; 3]) -> f64| mesh.cell_centres().iter().map(|c| f(*c)).collect::<Vec<f64>>();
    for (name, unit, v) in [
        ("p", "Pa", all(&|c| p_at(c, i))),
        ("ux", "m/s", all(&|_| 3.0)),
        ("uy", "m/s", all(&|_| 0.0)),
        ("uz", "m/s", all(&|_| 0.0)),
    ] {
        s.field(name, unit, Location::Cell, &v, Precision::F64).unwrap();
    }
    s.commit().unwrap();
}

struct Proj {
    dir: PathBuf,
    run: String,
    /// The store, still open: its run computes on.
    store: Writer,
    /// The Studio's reading server, which makes the project open in a Studio.
    studio: Mcp,
}

fn proj(tag: &str) -> Proj {
    let dir = common::project(&format!("f1422-{tag}"));
    let p = rcfd_project::Project::open(&dir).unwrap();
    let run = p.create_run("cases/cavity.toml", None, "test", json!({})).unwrap().id;
    let mesh = mesh();
    let at = dir.join("runs").join(&run).join("fields");
    let mut store = Writer::create(&at, &mesh, WriteOptions::default()).unwrap();
    (0..3).for_each(|i| snapshot(&mut store, &mesh, i));
    let mut studio = Mcp::start(&["--project", &d(&dir), "--client", "studio", "--read-only", "--canvas"]);
    studio.request("tools/list", json!({}));
    Proj {
        dir,
        run,
        store,
        studio,
    }
}

fn d(dir: &Path) -> String {
    dir.display().to_string()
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

/// `rcfd project <args>`: exit code and the JSON it printed (stdout, or stderr for a refusal).
fn cli(args: &[&str]) -> (i32, Value) {
    let rcfd = common::binaries().with_file_name(format!("rcfd{}", std::env::consts::EXE_SUFFIX));
    let o = Command::new(rcfd).arg("project").args(args).output().unwrap();
    let code = o.status.code().unwrap();
    let text = String::from_utf8(if code == 0 { o.stdout } else { o.stderr }).unwrap();
    (code, serde_json::from_str(&text).unwrap_or(json!(text)))
}

/// Opens window `flow` with the box coloured by pressure.
fn open(p: &Proj, c: &mut Mcp) {
    let scene = json!({"version": 1, "run": p.run, "objects": {"box": {"show": "surface", "field": "p"}}});
    ok(&c.call(
        "open_window",
        json!({"window": "flow", "scene": scene, "place": "right"}),
    ));
}

fn window(c: &mut Mcp, name: &str) -> Value {
    let l = ok(&c.call("list_windows", json!({})));
    let w = l["windows"].as_array().unwrap().iter().find(|w| w["name"] == name);
    w.unwrap_or_else(|| panic!("no window {name}: {l}")).clone()
}

/// Every file of the windows and the cases, with its bytes.
fn files(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut out: Vec<_> = [".rcfd/windows", "cases"]
        .iter()
        .flat_map(|f| std::fs::read_dir(dir.join(f)).into_iter().flatten().flatten())
        .map(|f| (f.path(), std::fs::read(f.path()).unwrap()))
        .collect();
    out.sort();
    out
}

/// The cell of a point of the uniform box, by its centre.
fn cell_by_hand(m: &Mesh, q: [f64; 3]) -> usize {
    let h = [0, 1, 2].map(|k| L[k] / N[k] as f64);
    let want = [0, 1, 2].map(|k| ((q[k] / h[k]).floor().min(N[k] as f64 - 1.0) + 0.5) * h[k]);
    let near = |c: &[f64; 3]| (0..3).all(|k| (c[k] - want[k]).abs() < 1e-9);
    m.cell_centres().iter().position(near).unwrap()
}

fn vector(v: &Value) -> [f64; 3] {
    [0, 1, 2].map(|k| v[k].as_f64().unwrap())
}

fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f64>().sqrt()
}

/// ADR 1543 P1.
#[test]
fn p1_values_at_points_and_along_a_line_are_the_numbers_stored() {
    let p = proj("p1");
    let mut c = client(&p.dir);
    let m = mesh();
    let points = [[0.1, 0.1, 0.1], [1.3, 0.6, 0.9], [1.99, 0.99, 0.01], [3.0, 0.5, 0.5]];
    let tool = |more: Value| {
        let mut a = json!({"run": p.run, "field": "p"});
        a.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        a
    };
    let r = ok(&c.call("sample_field", tool(json!({"points": points, "snapshot": 1}))));
    eprintln!("P1: {r}");
    let head = json!([
        r["run"],
        r["field"],
        r["unit"],
        r["snapshot"],
        r["snapshots"],
        r["step"],
        r["time"],
        r["outside"]
    ]);
    assert_eq!(head, json!([p.run, "p", "Pa", 1, 3, 20, 0.0, 1]));
    for (q, s) in points.iter().zip(r["samples"].as_array().unwrap()) {
        assert_eq!(s["point"], json!(q));
        if q[0] > L[0] {
            assert!(s["cell"].is_null() && s["value"].is_null(), "{s}");
            assert!(distance(vector(&s["nearest"]), [2.0, 0.5, 0.5]) < 1e-5 * L[0], "{s}");
            continue;
        }
        let cell = cell_by_hand(&m, *q);
        assert_eq!(s["cell"], json!(cell), "{s}");
        let want = p_at(m.cell_centres()[cell], 1);
        assert_eq!(s["value"].as_f64().unwrap().to_bits(), want.to_bits(), "{s}");
    }
    let line = json!({"from": [-0.5, 0.3, 0.3], "to": [2.0, 0.3, 0.3], "n": 11});
    let r = ok(&c.call("sample_field", tool(json!({"line": line}))));
    let samples = r["samples"].as_array().unwrap();
    assert_eq!(
        (samples.len(), &r["snapshot"], &r["outside"]),
        (11, &json!(2), &json!(2))
    );
    for (i, s) in samples.iter().enumerate() {
        let q = vector(&s["point"]);
        assert!(
            (q[0] + 0.5 - 0.25 * i as f64).abs() < 1e-12 && (s["s"].as_f64().unwrap() - 0.25 * i as f64).abs() < 1e-12
        );
        let Some(cell) = s["cell"].as_u64() else {
            assert!(i < 2 && s["value"].is_null(), "{s}");
            continue;
        };
        let want = m.cell_centres()[cell as usize];
        // a point of the line stands on a face between two cells: either holds it
        assert!(
            (want[0] - q[0]).abs() <= 0.125 + 1e-9 && (want[1] - 0.375).abs() < 1e-9,
            "{s}"
        );
        assert_eq!(s["value"].as_f64().unwrap().to_bits(), p_at(want, 2).to_bits(), "{s}");
    }
    let r = ok(&c.call(
        "sample_field",
        json!({"run": p.run, "field": "speed", "points": [[1, 0.5, 0.5]]}),
    ));
    assert_eq!((&r["samples"][0]["value"], &r["unit"]), (&json!(3.0), &json!("m/s")));
    // the command
    let list = json!(points).to_string();
    let (code, v) = cli(&["sample", &d(&p.dir), &p.run, "p", "--points", &list, "--snapshot", "1"]);
    assert_eq!(code, 0, "{v}");
    assert_eq!(
        v,
        ok(&c.call("sample_field", tool(json!({"points": points, "snapshot": 1}))))
    );
}

/// ADR 1543 P2.
#[test]
fn p2_a_history_is_what_one_call_for_each_snapshot_gives() {
    let p = proj("p2");
    let mut c = client(&p.dir);
    let q = json!([[0.6, 0.6, 0.6]]);
    for last in [2, 1] {
        let r = ok(&c.call(
            "sample_field",
            json!({"run": p.run, "field": "p", "points": q, "snapshot": last, "history": true}),
        ));
        let h = &r["samples"][0]["history"];
        eprintln!("P2: {h}");
        let one = |i: usize| ok(&c_one(&p, &q, i))["samples"][0]["value"].clone();
        let want: Vec<Value> = (0..=last).map(one).collect();
        assert_eq!(h["value"], json!(want));
        assert_eq!(h["step"], json!((0..=last).map(|i| 10 * (i + 1)).collect::<Vec<_>>()));
        assert_eq!((&h["x"], &h["of"]), (&json!("step"), &json!(last + 1)));
        assert_eq!(h["value"][last], r["samples"][0]["value"]);
    }
    let e = c.call("sample_field", json!({"run": p.run, "points": q}));
    assert_eq!(
        error(&e)["data"]["errors"][0]["possible"],
        json!(["p", "ux", "uy", "uz", "speed"])
    );
}

fn c_one(p: &Proj, q: &Value, i: usize) -> Value {
    client(&p.dir).call(
        "sample_field",
        json!({"run": p.run, "field": "p", "points": q, "snapshot": i}),
    )
}

/// ADR 1543 P3: two projects of the same make, one driven by the tools, one by the commands.
#[test]
fn p3_the_tool_and_its_command_give_the_same_answer() {
    let (t, c) = (proj("p3t"), proj("p3c"));
    let mut m = client(&t.dir);
    let mut other = client(&c.dir);
    open(&t, &mut m);
    open(&c, &mut other);
    let dir = d(&c.dir);
    let same = |v: &Value, p: &Proj| {
        let mut v: Value = serde_json::from_str(&v.to_string().replace(&p.run, "RUN")).unwrap();
        v.as_object_mut().unwrap().remove("hash");
        v
    };
    for (probe, set) in [
        ("nose", json!({"field": "p", "patch": "xmin", "side": "-x"})),
        (
            "wake",
            json!({"field": "speed", "at": [1.9, 0.5, 0.5], "curve": "times"}),
        ),
        ("wake", json!({"field": "p", "reason": "the same field as the other"})),
        ("wake", json!({"at": [2.5, 0.5, 0.5]})),
        ("nose", json!({"remove": true})),
        ("nose", json!({"remove": true})),
    ] {
        let mut args = set.clone();
        args["window"] = json!("flow");
        args["probe"] = json!(probe);
        let r = m.call("place_probe", args);
        let set = set.to_string();
        let command = if set.contains("remove") {
            vec!["window-probe", &dir, "flow", probe, "--remove"]
        } else {
            vec!["window-probe", &dir, "flow", probe, "--set", &set]
        };
        let (code, v) = cli(&command);
        eprintln!("P3 {probe}: exit {code}, {v}");
        let failed = r["isError"] == true;
        assert_eq!(code, i32::from(failed), "{v}");
        if failed {
            let e = error(&r);
            assert_eq!(
                json!([e["code"], e["message"], e["data"]]),
                json!([v["code"], v["message"], v["data"]])
            );
        } else {
            assert_eq!(same(&ok(&r), &t), same(&v, &c));
        }
    }
    let r = ok(&m.call("sample_field", json!({"window": "times", "history": true})));
    let (code, v) = cli(&["sample", &dir, "--window", "times", "--history"]);
    assert_eq!(code, 0, "{v}");
    assert_eq!(same(&r, &t), same(&v, &c));
    assert_eq!(r["probes"]["wake"]["history"]["of"], 3);
}

/// ADR 1543 P4.
#[test]
fn p4_a_place_on_a_patch() {
    let p = proj("p4");
    let mut c = client(&p.dir);
    open(&p, &mut c);
    let m = mesh();
    // the faces whose centre is nearest to the middle of a side of 4 x 4 or 8 x 4 faces are four, at 1/8 from it
    for (patch, place, x) in [
        ("xmin", json!({"side": "upstream"}), [Some(0.0), None, None]),
        ("xmax", json!({"side": "downstream"}), [Some(2.0), None, None]),
        ("ymin", json!({"side": "above"}), [None, Some(0.0), Some(0.875)]),
        ("zmax", json!({"side": "x"}), [Some(1.875), None, Some(1.0)]),
        (
            "zmax",
            json!({"near": [0.3, 0.9, 5.0]}),
            [Some(0.375), Some(0.875), Some(1.0)],
        ),
    ] {
        let mut a = json!({"window": "flow", "probe": "on", "field": "p", "patch": patch});
        a.as_object_mut().unwrap().extend(place.as_object().unwrap().clone());
        let r = ok(&c.call("place_probe", a));
        eprintln!("P4 {patch} {place}: {} cell {}", r["point"], r["cell"]);
        let q = vector(&r["point"]);
        for k in 0..3 {
            let off = match x[k] {
                Some(x) => q[k] - x,
                // in the middle of the side
                None => (q[k] - 0.5 * L[k]).abs() - 0.125,
            };
            assert!(off.abs() <= 1e-12 * L[0], "{patch} {place}: {q:?}");
        }
        assert_eq!(r["cell"], json!(cell_by_hand(&m, q)));
        assert_eq!(
            r["value"],
            json!(p_at(m.cell_centres()[r["cell"].as_u64().unwrap() as usize], 2))
        );
    }
}

/// ADR 1543 P5.
#[test]
fn p5_a_probe_outside_the_mesh_is_refused_with_the_nearest_place_inside() {
    let p = proj("p5");
    let mut c = client(&p.dir);
    open(&p, &mut c);
    for (at, near) in [
        ([2.7, 0.4, 0.3], [2.0, 0.4, 0.3]),
        ([-0.2, -0.3, 0.6], [0.0, 0.0, 0.6]),
        ([2.1, 1.1, 1.4], [2.0, 1.0, 1.0]),
    ] {
        let before = files(&p.dir);
        let mut a = json!({"window": "flow", "probe": "far", "field": "p", "at": at});
        let e = error(&c.call("place_probe", a.clone()));
        eprintln!("P5: {}", e["message"]);
        let first = &e["data"]["errors"][0];
        assert_eq!(
            (&e["code"], &first["key"]),
            (&json!(1003), &json!("probes.far.at")),
            "{e}"
        );
        assert_eq!(files(&p.dir), before, "a file changed");
        let got = vector(&first["possible"]["nearest"]);
        assert!(distance(got, near) <= 1e-5 * L[0], "{got:?} for {near:?}");
        assert!((0..3).all(|k| got[k] > 0.0 && got[k] < L[k]), "{got:?} is not inside");
        let far = first["possible"]["distance"].as_f64().unwrap();
        assert!((far - distance(at, near)).abs() <= 1e-5 * L[0], "{far}");
        a["at"] = first["possible"]["nearest"].clone();
        a["probe"] = json!("near");
        let r = ok(&c.call("place_probe", a));
        assert_eq!(r["cell"], json!(cell_by_hand(&mesh(), near)), "{r}");
    }
}

/// ADR 1543 P6.
#[test]
fn p6_a_wrong_value_is_refused_at_its_key_and_changes_nothing() {
    let p = proj("p6");
    let mut c = client(&p.dir);
    open(&p, &mut c);
    let ask = |more: Value| {
        let mut a = json!({"window": "flow", "probe": "a", "field": "p", "at": [1, 0.5, 0.5]});
        let keys = a.as_object_mut().unwrap();
        keys.extend(more.as_object().unwrap().clone());
        // null: the call does not have the key
        keys.retain(|_, v| !v.is_null());
        a
    };
    let patches = json!(["xmin", "xmax", "ymin", "ymax", "zmin", "zmax"]);
    let before = files(&p.dir);
    for (more, code, key, possible) in [
        (
            json!({"field": "T"}),
            1003,
            "field",
            json!(["p", "ux", "uy", "uz", "speed"]),
        ),
        (
            json!({"field": null}),
            1003,
            "field",
            json!(["p", "ux", "uy", "uz", "speed"]),
        ),
        (json!({"run": "r-20000101T000000-0000"}), 1003, "run", json!([p.run])),
        (
            json!({"at": null, "patch": "wing", "side": "x"}),
            1003,
            "patch",
            patches,
        ),
        (json!({"at": null, "patch": "xmin"}), 1003, "side", Value::Null),
        (json!({"at": null}), 1003, "at", Value::Null),
        (json!({"window": "none"}), 1202, "", json!(["flow"])),
    ] {
        let e = error(&c.call("place_probe", ask(more.clone())));
        eprintln!("P6: {}", e["message"]);
        assert_eq!(e["code"], code, "{more}: {e}");
        if key.is_empty() {
            assert_eq!(e["data"]["possible"], possible);
        } else {
            let first = &e["data"]["errors"][0];
            assert_eq!(first["key"], format!("probes.a.{key}"), "{e}");
            assert!(possible.is_null() || first["possible"] == possible, "{more}: {first}");
        }
    }
    // refused before the call reaches the project: a name, two places at once
    for more in [
        json!({"probe": "a b"}),
        json!({"patch": "xmin"}),
        json!({"near": [0, 0, 0]}),
        json!({"remove": true}),
        json!({"curve": "flow"}),
    ] {
        let r = c.request(
            "tools/call",
            json!({"name": "place_probe", "arguments": ask(more.clone())}),
        );
        assert!(
            r.get("error").is_some() || r["result"]["isError"] == true,
            "{more}: {r}"
        );
    }
    assert_eq!(files(&p.dir), before, "a file changed");

    // a monitor that the case refuses: lid_drag is a force there
    let e = error(&c.call("place_probe", ask(json!({"probe": "lid_drag", "monitor": true}))));
    eprintln!("P6: {}", e["message"]);
    assert_eq!(e["data"]["errors"][0]["key"], "probes.lid_drag.monitor");
    assert_eq!(files(&p.dir), before, "a file changed");

    // the fifth window, by curve
    let scene = json!({"version": 1, "run": p.run, "objects": {"box": {"show": "surface"}}});
    for n in ["w2", "w3", "w4"] {
        ok(&c.call("open_window", json!({"window": n, "scene": scene})));
    }
    let before = files(&p.dir);
    let e = error(&c.call("place_probe", ask(json!({"curve": "times", "monitor": true}))));
    assert_eq!(
        (&e["code"], &e["data"]["possible"]),
        (&json!(1004), &json!(["flow", "w2", "w3", "w4"]))
    );
    let e = error(&c.call("place_probe", ask(json!({"curve": "w2"}))));
    assert_eq!(e["code"], 1004, "a window with a scene: {e}");
    assert_eq!(files(&p.dir), before, "a file changed");

    // the 17th probe
    for i in 0..16 {
        ok(&c.call("place_probe", ask(json!({"probe": format!("n{i}")}))));
    }
    let before = files(&p.dir);
    let e = error(&c.call("place_probe", ask(json!({}))));
    assert_eq!(e["data"]["errors"][0]["possible"].as_array().unwrap().len(), 16, "{e}");
    assert_eq!(files(&p.dir), before, "a file changed");
}

/// The project whose runner ends with the test, also after a failed check: a runner that stays holds its program file, and
/// the next build cannot replace it.
struct Stop(PathBuf);

impl Drop for Stop {
    fn drop(&mut self) {
        let runner = common::binaries().with_file_name(format!("rcfd-runner{}", std::env::consts::EXE_SUFFIX));
        let _ = rcfd_runner::client::Client::new(&self.0, runner).shutdown(std::time::Duration::from_secs(20));
    }
}

/// The run of the cavity case, ended.
fn cavity_run(c: &mut Mcp) -> String {
    let run = ok(&c.call("start_run", json!({"case": "cases/cavity.toml"})))["run"]
        .as_str()
        .unwrap()
        .to_string();
    // each call returns at a change of the state
    let ended = (0..10).any(|_| ok(&c.call("wait_run", json!({"run": run, "timeout_s": 60})))["terminal"] == true);
    assert!(ended, "{run} did not end");
    run
}

/// ADR 1543 P7: the cavity is run twice, and a probe of the first run is a report of the second.
#[test]
fn p7_a_probe_as_a_monitor_is_recorded_by_the_next_run() {
    let p = proj("p7");
    let _stop = Stop(p.dir.clone());
    let mut c = client(&p.dir);
    let first = cavity_run(&mut c);
    let scene = json!({"version": 1, "run": first, "objects": {"box": {"show": "surface", "field": "p"}}});
    ok(&c.call("open_window", json!({"window": "flow", "scene": scene})));
    // the lid is the patch at the top: a place on a face, not at a centre
    let a =
        json!({"window": "flow", "probe": "under-lid", "field": "ux", "patch": "lid", "side": "x", "monitor": true});
    let since = ok(&c.call("read_feed", json!({})))["cursor"].clone();
    let r = ok(&c.call("place_probe", a.clone()));
    eprintln!("P7: {r}");
    assert_eq!(r["monitor"]["changed"], true);
    let text = std::fs::read_to_string(p.dir.join("cases/cavity.toml")).unwrap();
    let case: Value = {
        let case = rcfd_api::case::Case::parse_toml_with(&text, &p.dir.join("cases"), Some(&p.dir)).unwrap();
        case.get("reports.under-lid").unwrap()
    };
    assert!(text.contains("# a comment edit_case keeps"));
    assert_eq!(
        (&case["type"], &case["field"], &case["point"]),
        (&json!("probe"), &json!("ux"), &r["monitor"]["point"])
    );
    let at = c.call(
        "sample_field",
        json!({"run": first, "field": "ux", "points": [case["point"]]}),
    );
    assert_eq!(
        ok(&at)["samples"][0]["cell"],
        r["cell"],
        "the report's point is not in the probe's cell"
    );
    let feed = ok(&c.call("read_feed", json!({"since": since})));
    let edits = |e: &&Value| e["kind"] == "edit" && e["who"] == "edit_case";
    assert_eq!(
        feed["entries"].as_array().unwrap().iter().filter(edits).count(),
        1,
        "{feed}"
    );
    // the same again writes nothing
    let r = ok(&c.call("place_probe", a));
    assert_eq!(
        (&r["did"], &r["monitor"]["changed"]),
        (&json!("unchanged"), &json!(false))
    );

    let second = cavity_run(&mut c);
    let s = ok(&c.call(
        "sample_field",
        json!({"run": second, "field": "ux", "points": [case["point"]]}),
    ));
    let v = ok(&c.call(
        "read_residuals",
        json!({"run": second, "names": ["monitors.under-lid"], "max_points": 2000}),
    ));
    let series = &v["series"]["monitors.under-lid"];
    let column = |k: &str| {
        series[k]
            .as_array()
            .unwrap_or_else(|| panic!("{v}"))
            .iter()
            .map(|x| x.as_f64().unwrap())
    };
    let mut points = column("x").zip(column("y"));
    let recorded = points
        .find(|x| Some(x.0) == s["step"].as_f64())
        .unwrap_or_else(|| panic!("{s}: {v}"))
        .1;
    let stored = s["samples"][0]["value"].as_f64().unwrap();
    let off = (recorded / stored - 1.0).abs();
    eprintln!(
        "P7: step {}: recorded {recorded}, stored {stored}, {off:.2e} apart (limit 1e-6)",
        s["step"]
    );
    assert!(off <= 1e-6 && stored != 0.0);
}

/// ADR 1543 P8: the store grows while a Studio's server that only reads is asked.
#[test]
fn p8_a_run_that_stores_more_is_shown_without_a_write() {
    let mut p = proj("p8");
    let mut c = client(&p.dir);
    open(&p, &mut c);
    ok(&c.call(
        "place_probe",
        json!({"window": "flow", "probe": "mid", "field": "p", "at": [1.1, 0.6, 0.6], "curve": "times"}),
    ));
    let mut cursor = ok(&p.studio.call("read_feed", json!({})))["cursor"].clone();
    let before = files(&p.dir);
    let m = mesh();
    let value = |i| p_at(m.cell_centres()[cell_by_hand(&m, [1.1, 0.6, 0.6])], i);
    let first = window(&mut p.studio, "flow");
    assert_eq!(
        (&first["draw"]["box"]["snapshot"], &first["probes"]["mid"]["value"]),
        (&json!(2), &json!(value(2)))
    );
    for i in 3..5 {
        snapshot(&mut p.store, &m, i);
        let f = ok(&p.studio.call("read_feed", json!({"since": cursor})));
        eprintln!("P8: {f}");
        assert_eq!(f["grown"], json!([p.run]));
        cursor = f["cursor"].clone();
        assert!(ok(&p.studio.call("read_feed", json!({"since": cursor})))
            .get("grown")
            .is_none());
        let w = window(&mut p.studio, "flow");
        let (d, q) = (&w["draw"]["box"], &w["probes"]["mid"]);
        assert_eq!(
            json!([d["snapshot"], q["snapshot"], q["step"]]),
            json!([i, i, 10 * (i + 1)])
        );
        assert_eq!(q["value"], json!(value(i)));
        let low = m
            .cell_centres()
            .iter()
            .map(|c| p_at(*c, i))
            .fold(f64::INFINITY, f64::min);
        assert_eq!(d["range"][0], json!(low));
        assert_eq!(w["view"], first["view"]);
        let r = ok(&p
            .studio
            .call("sample_field", json!({"window": "times", "history": true})));
        assert_eq!(
            r["probes"]["mid"]["history"]["value"],
            json!((0..=i).map(value).collect::<Vec<_>>())
        );
    }
    assert_eq!(files(&p.dir), before, "a file changed");
}

/// ADR 1543 D3, D4: a window of curves is a window like any other, and a new scene takes its probes along.
#[test]
fn a_window_of_curves_and_probes_in_another_scene() {
    let p = proj("d4");
    let mut c = client(&p.dir);
    open(&p, &mut c);
    let r = ok(&c.call(
        "place_probe",
        json!({"window": "flow", "probe": "mid", "field": "p", "at": [1.1, 0.6, 0.6], "curve": "times"}),
    ));
    // the other side of the screen
    assert_eq!(
        json!([r["curve"]["did"], r["curve"]["place"], r["open"]]),
        json!(["opened", "left", ["flow", "times"]])
    );
    assert_eq!(window(&mut c, "times")["curve"], json!({"of": "flow"}));
    let e = error(&c.call("change_scene", json!({"window": "times", "camera": {"from": "x"}})));
    assert_eq!(e["code"], 1004);
    let e = error(&c.call(
        "place_probe",
        json!({"window": "times", "probe": "b", "field": "p", "at": [1, 0.5, 0.5]}),
    ));
    assert_eq!(e["code"], 1004);
    ok(&c.call("change_scene", json!({"window": "times", "place": "bottom-left"})));
    ok(&c.call("close_window", json!({"window": "times"})));
    ok(&c.call("open_window", json!({"window": "times"})));
    let w = window(&mut c, "times");
    assert_eq!(
        json!([w["open"], w["place"], w["curve"]["of"]]),
        json!([true, "bottom-left", "flow"])
    );

    // another run with another box: the probe has no place there
    let small = box_mesh([4, 4, 4], [1.0, 1.0, 1.0], [Grading::Uniform; 3]).unwrap();
    let run = rcfd_project::Project::open(&p.dir).unwrap();
    let run = run.create_run("cases/cavity.toml", None, "test", json!({})).unwrap().id;
    let mut store = Writer::create(
        &p.dir.join("runs").join(&run).join("fields"),
        &small,
        WriteOptions::default(),
    )
    .unwrap();
    snapshot(&mut store, &small, 0);
    ok(&c.call(
        "place_probe",
        json!({"window": "flow", "probe": "low", "field": "p", "at": [0.1, 0.1, 0.1]}),
    ));
    let scene = json!({"version": 1, "run": run, "objects": {"box": {"show": "surface"}}});
    let r = ok(&c.call("open_window", json!({"window": "flow", "scene": scene})));
    let gone = r["probes_gone"].as_object().unwrap();
    assert!(
        gone.len() == 1 && gone["mid"].as_str().unwrap().contains("outside the mesh"),
        "{r}"
    );
    let q = window(&mut c, "flow")["probes"].clone();
    assert_eq!((q.as_object().unwrap().len(), &q["low"]["run"]), (1, &json!(run)));
}
