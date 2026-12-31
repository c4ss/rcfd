//! ADR 1682 (F-1597), checks G1 to G14 and the switch of D7: what is read at a place leaves a small record that the windows show, and means over
//! sections and patches, through the `rcfd-mcp` and `rcfd` binaries. The stored fields are formulas on a uniform box, so
//! every mean and flow is worked out here by hand.

mod common;

use common::Mcp;
use rcfd_mesh::gen::{annulus_3d, box_mesh, Grading};
use rcfd_mesh::Mesh;
use rcfd_tsstore::{Location, Precision, WriteOptions, Writer};
use rcfd_workspace::windows::readings::{newest, readings, KEPT, MAX_BYTES, READINGS};
use rcfd_workspace::Workspace;
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

/// The density of the case.
const RHO: f64 = 1.25;

/// Name, unit and formula of a stored field.
type Field = (&'static str, &'static str, fn([f64; 3]) -> f64);

struct Proj {
    dir: PathBuf,
    run: String,
}

fn d(dir: &Path) -> String {
    dir.display().to_string()
}

fn ok(r: &Value) -> Value {
    common::ok(r)
}

fn error(r: &Value) -> Value {
    assert_eq!(r["isError"], true, "{r}");
    r["structuredContent"]["error"].clone()
}

/// A project whose run stored `fields` on `mesh` at the steps 10, 20 and 30.
fn proj(tag: &str, mesh: &Mesh, fields: &[Field]) -> Proj {
    let dir = common::project(&format!("f1597-{tag}"));
    let case = common::cavity(12, 30).replace("nu = 0.01", &format!("rho = {RHO}\nnu = 0.01"));
    let reports = "[reports.through]\ntype = \"mass_flow\"\npatch = \"xmax\"\n[reports.mixed]\ntype = \"mass_weighted_average\"\npatch = \"xmax\"\nfield = \"p\"\n";
    std::fs::write(dir.join("cases/cavity.toml"), case + reports).unwrap();
    let p = rcfd_project::Project::open(&dir).unwrap();
    let run = p.create_run("cases/cavity.toml", None, "test", json!({})).unwrap().id;
    let at = dir.join("runs").join(&run);
    let mut w = Writer::create(&at.join("fields"), mesh, WriteOptions::default()).unwrap();
    for i in 1..=3 {
        let mut s = w.snapshot(10 * i, 0.0).unwrap();
        for (name, unit, f) in fields {
            let v: Vec<f64> = mesh.cell_centres().iter().map(|c| f(*c)).collect();
            s.field(name, unit, Location::Cell, &v, Precision::F64).unwrap();
        }
        s.commit().unwrap();
    }
    w.finish().unwrap();
    // the reports have a line at the steps 20 and 30 only
    let line = |step: u64| {
        let of = step as f64;
        json!({"step": step, "time": 0.0, "residuals": {}, "monitors": {"through": of / 7.0, "mixed": of / 11.0}})
            .to_string()
            + "\n"
    };
    std::fs::write(at.join("residuals.jsonl"), line(20) + &line(30)).unwrap();
    Proj { dir, run }
}

/// Layers along x of a box of 2 x 1 x 1 m, p = 10, 20, ... in them, and a uniform flow of 2 m/s.
fn layers(tag: &str) -> Proj {
    let mesh = box_mesh([8, 4, 4], [2.0, 1.0, 1.0], [Grading::Uniform; 3]).unwrap();
    let p = |c: [f64; 3]| 10.0 * ((c[0] / 0.25).floor() + 1.0);
    proj(
        tag,
        &mesh,
        &[
            ("p", "Pa", p),
            ("ux", "m/s", |_| 2.0),
            ("uy", "m/s", |_| 0.0),
            ("uz", "m/s", |_| 0.0),
        ],
    )
}

fn client(dir: &Path) -> Mcp {
    Mcp::start(&["--project", &d(dir)])
}

/// The Studio's reading server, which makes the project open in a Studio.
fn studio(dir: &Path) -> Mcp {
    let mut c = Mcp::start(&["--project", &d(dir), "--client", "studio", "--read-only", "--canvas"]);
    c.request("tools/list", json!({}));
    c
}

/// `rcfd project <args>`: exit code and the JSON it printed (stdout, or stderr for a refusal).
fn cli(args: &[&str]) -> (i32, Value) {
    let rcfd = common::binaries().with_file_name(format!("rcfd{}", std::env::consts::EXE_SUFFIX));
    let o = Command::new(rcfd).arg("project").args(args).output().unwrap();
    let code = o.status.code().unwrap();
    let text = String::from_utf8(if code == 0 { o.stdout } else { o.stderr }).unwrap();
    (code, serde_json::from_str(&text).unwrap_or(json!(text)))
}

/// Opens window `name` with the boundary of `run`.
fn open(c: &mut Mcp, name: &str, run: &str) {
    let scene = json!({"version": 1, "run": run, "objects": {"box": {"show": "surface", "field": "p"}}});
    ok(&c.call("open_window", json!({"window": name, "scene": scene})));
}

fn with(run: &str, more: Value) -> Value {
    let mut a = json!({"run": run, "field": "p"});
    a.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
    a
}

/// The records' files with their bytes, by number.
fn files(dir: &Path) -> Vec<(u64, Vec<u8>)> {
    let mut all: Vec<_> = std::fs::read_dir(dir.join(READINGS))
        .into_iter()
        .flatten()
        .flatten()
        .map(|f| {
            let n = f.file_name().into_string().unwrap();
            (
                n.strip_suffix(".json").unwrap().parse().unwrap(),
                std::fs::read(f.path()).unwrap(),
            )
        })
        .collect();
    all.sort();
    all
}

fn near(a: &Value, b: f64, what: &str) {
    let a = a.as_f64().unwrap_or_else(|| panic!("{what}: no number"));
    assert!((a - b).abs() <= 1e-12 * b.abs().max(1.0), "{what}: {a} and by hand {b}");
}

fn first_key(e: &Value) -> String {
    e["data"]["errors"][0]["key"].as_str().unwrap_or_default().to_string()
}

/// A record without what tells two equal calls apart.
fn same(r: &Value) -> Value {
    let mut r = r.clone();
    for k in ["n", "at", "client", "reason"] {
        r.as_object_mut().unwrap().remove(k);
    }
    r
}

#[test]
fn g1_g2_every_reading_leaves_one_record_with_the_values_of_the_answer() {
    let p = layers("g1");
    let _studio = studio(&p.dir);
    let mut c = client(&p.dir);
    open(&mut c, "flow", &p.run);
    let points = json!([[0.3, 0.5, 0.5], [9.0, 0.0, 0.0]]);
    let line = json!({"from": [0.1, 0.5, 0.5], "to": [1.9, 0.5, 0.5], "n": 5});
    let plane = json!({"from": [0.3, 0.5, 0.5], "to": [1.3, 0.5, 0.5], "n": 3, "mean": "plane"});
    let patch = json!({"patch": "xmax"});
    let dir = d(&p.dir);
    for (what, key, v) in [
        ("points", "points", &points),
        ("line", "line", &line),
        ("plane", "line", &plane),
        ("patch", "line", &patch),
    ] {
        let mut args = with(&p.run, json!({}));
        args[key] = v.clone();
        let a = ok(&c.call("sample_field", args));
        assert_eq!(a["windows"], json!(["flow"]), "{a}");
        assert!(a.get("kept").is_none(), "{a}");
        let by_tool = readings(&p.dir).pop().unwrap();
        assert_eq!(
            (&by_tool["what"], &by_tool["by"], &by_tool["client"]),
            (&json!(what), &json!("sample_field"), &json!("mcp"))
        );
        for k in ["run", "field", "unit", "snapshot", "step", "time"] {
            assert_eq!(by_tool[k], a[k], "{what}.{k}");
        }
        let kept = by_tool["samples"].as_array().unwrap();
        assert_eq!(kept.len(), a["samples"].as_array().unwrap().len());
        for (kept, given) in kept.iter().zip(a["samples"].as_array().unwrap()) {
            for (k, v) in kept.as_object().unwrap() {
                assert_eq!(*v, given[k], "{what}.{k}");
            }
        }
        let text = v.to_string();
        let flag = format!("--{key}");
        let why = "to see where the pressure falls";
        let (code, b) = cli(&["sample", &dir, &p.run, "p", &flag, &text, "--reason", why]);
        assert_eq!(code, 0, "{b}");
        let mut a = a;
        a.as_object_mut().unwrap().remove("value_state");
        let mut b = b;
        b.as_object_mut().unwrap().remove("value_state");
        assert_eq!(a, b, "{what}: tool and command");
        let by_command = readings(&p.dir).pop().unwrap();
        assert_eq!(by_command["reason"], why);
        assert_eq!(same(&by_tool), same(&by_command));
    }
    assert_eq!(files(&p.dir).len(), 8);

    let probe = |at: [f64; 3]| json!({"window": "flow", "probe": "a", "field": "p", "at": at, "reason": "the inlet"});
    for (i, at) in [[0.3, 0.5, 0.5], [1.3, 0.5, 0.5]].into_iter().enumerate() {
        let a = ok(&c.call("place_probe", probe(at)));
        let r = readings(&p.dir).pop().unwrap();
        assert_eq!(files(&p.dir).len(), 9 + i);
        assert_eq!(
            json!([
                r["what"],
                r["window"],
                r["probe"],
                r["reason"],
                r["samples"][0]["value"]
            ]),
            json!(["probe", "flow", "a", "the inlet", a["value"]])
        );
    }
    // G2: what is on the screen already is no reading
    ok(&c.call("place_probe", probe([1.3, 0.5, 0.5])));
    ok(&c.call("sample_field", json!({"window": "flow"})));
    ok(&c.call("sample_field", json!({"window": "flow", "history": true})));
    let chart = json!({"version": 1, "chart": {"of": "progress", "run": p.run}});
    ok(&c.call("open_window", json!({"window": "course", "scene": chart})));
    ok(&c.call("sample_field", json!({"window": "course"})));
    ok(&c.call("place_probe", json!({"window": "flow", "probe": "a", "remove": true})));
    assert_eq!(files(&p.dir).len(), 10);
}

#[test]
fn g3_two_writers_at_once_lose_none_and_the_newest_fifty_stay() {
    let p = layers("g3");
    std::fs::create_dir_all(p.dir.join(".rcfd/windows")).unwrap();
    let both = |each: usize| {
        std::thread::scope(|s| {
            for who in 0..2 {
                let p = &p;
                s.spawn(move || {
                    let mut c = client(&p.dir);
                    for i in 0..each {
                        let x = 0.01 + 0.001 * i as f64 + 0.5 * who as f64;
                        let a = ok(&c.call("sample_field", with(&p.run, json!({"points": [[x, 0.5, 0.5]]}))));
                        assert!(a.get("kept").is_none(), "{a}");
                    }
                });
            }
        });
    };
    both(20);
    let of: Vec<u64> = files(&p.dir).iter().map(|f| f.0).collect();
    assert_eq!(of, (1..=40).collect::<Vec<_>>());
    let mut places: Vec<String> = readings(&p.dir)
        .iter()
        .map(|r| r["samples"][0]["point"].to_string())
        .collect();
    places.sort();
    places.dedup();
    assert_eq!(places.len(), 40, "each call has its own record");
    both(40);
    let all = files(&p.dir);
    let of: Vec<u64> = all.iter().map(|f| f.0).collect();
    assert_eq!(of, (71..=120).collect::<Vec<_>>());
    assert_eq!(of.len(), KEPT);

    // the largest there can be: every place of a line, and the outlines of fifty sections
    let mut c = client(&p.dir);
    let line = |more: Value| {
        let mut l =
            json!({"from": [0.0001, 0.51234567891, 0.51234567891], "to": [1.9999, 0.52345678912, 0.52345678912]});
        l.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        with(&p.run, json!({ "line": l }))
    };
    ok(&c.call("sample_field", line(json!({"n": 200}))));
    ok(&c.call("sample_field", line(json!({"n": 50, "mean": "plane"}))));
    for (n, bytes) in files(&p.dir) {
        assert!(bytes.len() <= MAX_BYTES, "{n}: {} bytes", bytes.len());
    }
    let last = readings(&p.dir).pop().unwrap();
    let sections = last["outlines"].as_array().unwrap();
    assert_eq!(sections.len(), 50);
    assert!(sections.iter().all(|s| s[0].as_array().unwrap().len() >= 4));
}

#[test]
fn g4_a_reading_that_cannot_be_kept_gives_the_same_values() {
    let p = layers("g4");
    let ask = with(&p.run, json!({"points": [[0.3, 0.5, 0.5]]}));
    let mut c = client(&p.dir);
    // nobody has ever had a window here
    let a = ok(&c.call("sample_field", ask.clone()));
    assert_eq!((&a["windows"], a.get("kept")), (&json!([]), None));
    assert!(!p.dir.join(".rcfd/readings").exists());

    let _studio = studio(&p.dir);
    open(&mut c, "flow", &p.run);
    let kept = ok(&c.call("sample_field", ask.clone()));
    assert_eq!(files(&p.dir).len(), 1);
    let bare = |v: &Value| {
        let mut v = v.clone();
        v.as_object_mut().unwrap().remove("kept");
        v
    };
    let mut reader = Mcp::start(&["--project", &d(&p.dir), "--read-only"]);
    let a = ok(&reader.call("sample_field", ask.clone()));
    assert_eq!((&a["kept"], bare(&a)), (&json!(false), kept.clone()));
    assert_eq!(files(&p.dir).len(), 1, "a server that writes nothing leaves no trace");

    std::fs::remove_dir_all(p.dir.join(READINGS)).unwrap();
    std::fs::write(p.dir.join(READINGS), "in the way").unwrap();
    let a = ok(&c.call("sample_field", ask));
    assert_eq!((&a["kept"], bare(&a)), (&json!(false), kept));
    assert_eq!(std::fs::read_to_string(p.dir.join(READINGS)).unwrap(), "in the way");
}

#[test]
fn g5_a_record_takes_little_time() {
    let p = layers("g5");
    let _studio = studio(&p.dir);
    let mut writer = client(&p.dir);
    open(&mut writer, "flow", &p.run);
    let mut reader = Mcp::start(&["--project", &d(&p.dir), "--read-only"]);
    let points: Vec<[f64; 3]> = (0..200).map(|i| [0.005 + 0.0099 * i as f64, 0.3, 0.3]).collect();
    let ask = with(&p.run, json!({ "points": points }));
    for _ in 0..KEPT {
        ok(&writer.call("sample_field", ask.clone()));
        ok(&reader.call("sample_field", ask.clone()));
    }
    assert_eq!(files(&p.dir).len(), KEPT);
    let median = |c: &mut Mcp| {
        let mut t: Vec<f64> = (0..21)
            .map(|_| {
                let from = Instant::now();
                ok(&c.call("sample_field", ask.clone()));
                from.elapsed().as_secs_f64() * 1e3
            })
            .collect();
        t.sort_by(f64::total_cmp);
        t[10]
    };
    let (without, kept) = (median(&mut reader), median(&mut writer));
    println!("G5: {without:.1} ms without a record, {kept:.1} ms with one");
    assert!(kept - without <= 100.0, "{kept} ms and {without} ms");
}

#[test]
fn g6_the_answer_says_who_sees_it() {
    let p = layers("g6");
    let other = {
        let project = rcfd_project::Project::open(&p.dir).unwrap();
        let id = project
            .create_run("cases/cavity.toml", None, "test", json!({}))
            .unwrap()
            .id;
        let mesh = box_mesh([2, 2, 2], [1.0; 3], [Grading::Uniform; 3]).unwrap();
        let at = p.dir.join("runs").join(&id).join("fields");
        let mut w = Writer::create(&at, &mesh, WriteOptions::default()).unwrap();
        let mut s = w.snapshot(1, 0.0).unwrap();
        s.field("p", "Pa", Location::Cell, &[1.0; 8], Precision::F64).unwrap();
        s.commit().unwrap();
        w.finish().unwrap();
        id
    };
    let mut c = client(&p.dir);
    let ask = with(&p.run, json!({"points": [[0.3, 0.5, 0.5]]}));
    let look = |c: &mut Mcp| {
        let a = ok(&c.call("sample_field", ask.clone()));
        json!([a["windows"], a["followed"]])
    };
    let mut screen = studio(&p.dir);
    assert_eq!(look(&mut c), json!([[], null]), "no window");
    open(&mut c, "other", &other);
    assert_eq!(look(&mut c), json!([[], null]), "a window of another run");
    open(&mut c, "flow", &p.run);
    assert_eq!(look(&mut c), json!([["flow"], true]));
    let dir = d(&p.dir);
    let (code, v) = cli(&["window-control", &dir, "camera", "--window", "flow", "--take"]);
    assert_eq!(code, 0, "{v}");
    assert_eq!(look(&mut c), json!([["flow"], false]), "the person holds the camera");
    let (code, v) = cli(&["window-control", &dir, "camera", "--window", "flow", "--give"]);
    assert_eq!(code, 0, "{v}");
    assert_eq!(look(&mut c), json!([["flow"], true]));
    // the person has switched following off
    let stage = p.dir.join(".rcfd/stage.json");
    let mut s: Value = serde_json::from_slice(&std::fs::read(&stage).unwrap()).unwrap();
    s["follow"] = json!(false);
    std::fs::write(&stage, s.to_string()).unwrap();
    assert_eq!(look(&mut c), json!([["flow"], false]));
    // open in the project, and no Studio shows it
    screen.request("tools/list", json!({}));
    drop(screen);
    assert_eq!(look(&mut c), json!([[], null]), "no Studio");
}

#[test]
fn g7_the_sections_of_a_uniform_flow() {
    let p = layers("g7");
    let mut c = client(&p.dir);
    // the second plane lies between two layers and takes one of them whole, the last is beyond the box
    let line = json!({"from": [0.3, 0.5, 0.5], "to": [2.4, 0.5, 0.5], "n": 4, "mean": "plane"});
    let a = ok(&c.call("sample_field", with(&p.run, json!({ "line": line }))));
    assert_eq!((&a["outside"], &a["from"]), (&json!(1), &json!("cells")), "{a}");
    for (k, want) in [20.0, 50.0, 70.0].into_iter().enumerate() {
        let s = &a["samples"][k];
        let below = k == 1 && s["min"].as_f64() < Some(45.0);
        let want = if below { 40.0 } else { want };
        near(&s["point"][0], 0.3 + 0.7 * k as f64, "place");
        assert_eq!(s["parts"], 1, "{s}");
        near(&s["area"], 1.0, "area");
        for key in ["mean", "mean_mass", "rms", "min", "max"] {
            near(&s[key], want, key);
        }
        near(&s["flow"]["out"], 2.0, "flow");
        near(&s["flow"]["back"], 0.0, "flow back");
        near(&s["mass_flow"]["out"], 2.0 * RHO, "mass flow");
    }
    assert_eq!(a["samples"][3]["parts"], 0);
    assert!(a["samples"][3].get("mean").is_none(), "{a}");
    // the other way round the flow comes back
    let line = json!({"from": [0.6, 0.5, 0.5], "to": [0.3, 0.5, 0.5], "n": 2, "mean": "plane"});
    let a = ok(&c.call("sample_field", with(&p.run, json!({ "line": line }))));
    near(&a["samples"][0]["flow"]["back"], 2.0, "flow back");
    near(&a["samples"][0]["flow"]["out"], 0.0, "flow");
    // the square of rms of speed gives the moving pressure
    let mut ask = with(&p.run, json!({ "line": {"patch": "xmax"} }));
    ask["field"] = json!("speed");
    near(
        &ok(&c.call("sample_field", ask))["samples"][0]["rms"],
        2.0,
        "rms of speed",
    );
}

/// The column (0 to 3) along y and the layer (0 to 2) along z of a place in the box of 2 x 1 x 1 m.
fn place(c: [f64; 3]) -> (usize, usize) {
    ((c[1] * 4.0) as usize, (c[2] * 3.0) as usize)
}

fn both_ways(c: [f64; 3]) -> f64 {
    let (j, k) = place(c);
    [3.0, -1.0, 2.0, -0.5][j] * (1.0 + k as f64)
}

fn balanced(c: [f64; 3]) -> f64 {
    [3.0, -1.0, -3.0, 1.0][place(c).0]
}

fn uneven(c: [f64; 3]) -> f64 {
    let (j, k) = place(c);
    1.0 + j as f64 + 10.0 * k as f64
}

#[test]
fn g8_a_section_with_flow_both_ways() {
    let mesh = box_mesh([2, 4, 3], [2.0, 1.0, 1.0], [Grading::Uniform; 3]).unwrap();
    let line = json!({"from": [0.5, 0.5, 0.5], "to": [1.5, 0.5, 0.5], "n": 2, "mean": "plane"});
    // by hand over the twelve faces of the section, each of 1/12 m2
    let cells: Vec<[f64; 3]> = (0..12)
        .map(|i| [0.5, (i % 4) as f64 / 4.0 + 0.125, (i / 4) as f64 / 3.0 + 1.0 / 6.0])
        .collect();
    let sum = |f: &dyn Fn([f64; 3]) -> f64| cells.iter().map(|c| f(*c)).sum::<f64>() / 12.0;
    for (tag, u) in [("both", both_ways as fn([f64; 3]) -> f64), ("even", balanced)] {
        let p = proj(
            &format!("g8-{tag}"),
            &mesh,
            &[
                ("p", "Pa", uneven),
                ("ux", "m/s", u),
                ("uy", "m/s", |_| 7.0),
                ("uz", "m/s", |_| 0.0),
            ],
        );
        let a = ok(&client(&p.dir).call("sample_field", with(&p.run, json!({"line": line.clone()}))));
        for s in a["samples"].as_array().unwrap() {
            near(&s["area"], 1.0, "area");
            near(&s["mean"], sum(&uneven), "mean");
            near(&s["rms"], sum(&|c| uneven(c).powi(2)).sqrt(), "rms");
            near(&s["flow"]["out"], sum(&|c| u(c).max(0.0)), "out");
            near(&s["flow"]["back"], sum(&|c| (-u(c)).max(0.0)), "back");
            near(&s["mass_flow"]["back"], RHO * sum(&|c| (-u(c)).max(0.0)), "mass back");
            if tag == "both" {
                near(&s["mean_mass"], sum(&|c| u(c) * uneven(c)) / sum(&u), "mass weighted");
            } else {
                assert!(s["mean_mass"].is_null(), "no net flow: {s}");
            }
        }
    }
}

#[test]
fn g9_the_part_nearest_to_the_place_and_a_ring() {
    const TURN: usize = 24;
    let (r, big) = (0.25, 1.0);
    let mesh = annulus_3d(TURN, 4, 6, r, big, 2.0, 0.0, Grading::Uniform).unwrap();
    let side = |c: [f64; 3]| if c[0] > 0.0 { 1.0 } else { 5.0 };
    let p = proj(
        "g9",
        &mesh,
        &[
            ("p", "Pa", side),
            ("ux", "m/s", |_| 0.0),
            ("uy", "m/s", |_| 0.0),
            ("uz", "m/s", |_| 1.5),
        ],
    );
    let mut c = client(&p.dir);
    let mut of = |line: Value| ok(&c.call("sample_field", with(&p.run, json!({ "line": line }))))["samples"].clone();
    // along the axis, whose places are in the hole: rings, polygons of 24 sides
    let s = of(json!({"from": [0.0, 0.0, 0.5], "to": [0.0, 0.0, 1.1], "n": 2, "mean": "plane"}));
    let turn = 2.0 * std::f64::consts::PI / TURN as f64;
    let ring = 0.5 * TURN as f64 * turn.sin() * (big * big - r * r);
    for s in s.as_array().unwrap() {
        assert_eq!(s["parts"], 1, "{s}");
        near(&s["area"], ring, "the ring");
        near(&s["flow"]["out"], 1.5 * ring, "its flow");
    }
    // across the axis: a rectangle on either side, and the place is in one of them
    for (x, want) in [(0.6, 1.0), (-0.6, 5.0)] {
        let s = of(json!({"from": [x, 0.0, 1.0], "to": [x, 0.1, 1.0], "n": 2, "mean": "plane"}));
        let s = &s[0];
        assert_eq!(s["parts"], 2, "{s}");
        near(&s["area"], 2.0 * (big - r), "one rectangle");
        near(&s["mean"], want, "its side");
        near(&s["max"], want, "nothing of the other");
    }
}

#[test]
fn g10_a_patch_and_the_reports_of_the_run() {
    let p = layers("g10");
    let mut c = client(&p.dir);
    let mut of = |patch: &str, field: &str, step: u64| {
        let ask = json!({"run": p.run, "field": field, "line": {"patch": patch}, "step": step});
        ok(&c.call("sample_field", ask))["samples"][0].clone()
    };
    let s = of("xmax", "p", 20);
    near(&s["area"], 1.0, "area");
    for key in ["mean", "rms", "min", "max"] {
        near(&s[key], 80.0, key);
    }
    assert_eq!(
        json!([
            s["report"]["name"],
            s["report"]["value"],
            s["report"]["unit"],
            s["report_mean"]["value"]
        ]),
        json!(["through", 20.0 / 7.0, "kg/s", 20.0 / 11.0])
    );
    assert_eq!(of("xmax", "p", 30)["report"]["value"], json!(30.0 / 7.0));
    assert!(
        of("xmax", "speed", 30).get("report_mean").is_none(),
        "a report of another field"
    );
    for (patch, step) in [("xmax", 10), ("ymin", 20)] {
        let s = of(patch, "p", step);
        assert!(
            s.get("report").is_none() && s.get("report_mean").is_none() && s.get("flow").is_none(),
            "{s}"
        );
    }
    // a wall along the layers has them all
    let s = of("ymin", "p", 20);
    near(&s["area"], 2.0, "area");
    near(&s["mean"], 45.0, "mean");
    near(&s["min"], 10.0, "min");
}

#[test]
fn g11_a_wrong_call_is_refused_at_its_key_and_leaves_nothing() {
    let p = layers("g11");
    std::fs::create_dir_all(p.dir.join(".rcfd/windows")).unwrap();
    let mut c = client(&p.dir);
    let (a, b) = ([0.3, 0.5, 0.5], [1.3, 0.5, 0.5]);
    for (line, more, key) in [
        (
            json!({"from": a, "to": b, "n": 3, "mean": "box"}),
            json!({}),
            "line.mean",
        ),
        (
            json!({"from": a, "to": b, "n": 51, "mean": "plane"}),
            json!({}),
            "line.n",
        ),
        (
            json!({"from": a, "to": b, "n": 1, "mean": "plane"}),
            json!({}),
            "line.n",
        ),
        (
            json!({"from": a, "to": a, "n": 3, "mean": "plane"}),
            json!({}),
            "line.to",
        ),
        (
            json!({"from": [0, 0], "to": b, "n": 3, "mean": "plane"}),
            json!({}),
            "line.from",
        ),
        (
            json!({"from": a, "to": b, "n": 3, "mean": "plane"}),
            json!({"history": true}),
            "history",
        ),
        (json!({"patch": "xmax", "from": a}), json!({}), "line.from"),
        (json!({"patch": "nowhere"}), json!({}), "line.patch"),
        (json!({"patch": 3}), json!({}), "line.patch"),
    ] {
        let mut ask = with(&p.run, more);
        ask["line"] = line;
        let e = error(&c.call("sample_field", ask.clone()));
        assert_eq!((&e["code"], first_key(&e).as_str()), (&json!(1003), key), "{ask}: {e}");
    }
    let e = error(&c.call("sample_field", with(&p.run, json!({"line": {"patch": "nowhere"}}))));
    let possible = e["data"]["errors"][0]["possible"].as_array().unwrap();
    assert!(possible.contains(&json!("xmax")), "{e}");
    assert!(!p.dir.join(READINGS).exists());
}

#[test]
fn g12_a_record_from_elsewhere_is_not_believed() {
    let p = layers("g12");
    std::fs::create_dir_all(p.dir.join(".rcfd/windows")).unwrap();
    let mut c = client(&p.dir);
    ok(&c.call("sample_field", with(&p.run, json!({"points": [[0.3, 0.5, 0.5]]}))));
    let (n, good) = files(&p.dir).pop().unwrap();
    assert_eq!(n, 1);
    let good: Map<String, Value> = serde_json::from_slice(&good).unwrap();
    let put = |n: usize, text: &str| std::fs::write(p.dir.join(READINGS).join(format!("{n}.json")), text).unwrap();
    let changed = |k: &str, v: Value| {
        let mut o = good.clone();
        o.insert(k.into(), v);
        Value::Object(o).to_string()
    };
    let bad = [
        changed("href", json!("file:///c:/")),
        changed("samples", json!([{"point": [0, 0, 0], "value": 1, "html": "<b>"}])),
        changed("samples", json!([{"point": [0, 0], "value": 1}])),
        changed("samples", json!([{"point": [0, 0, 0], "value": "1"}])),
        changed("samples", json!([])),
        changed("samples", json!(vec![json!({"value": 1}); 201])),
        changed("outlines", json!([[[[0, 0, null]]]])),
        changed("what", json!("image")),
        changed("version", json!(2)),
        changed("snapshot", json!(-1)),
        changed("time", json!(1.0)).replace("\"time\":1.0", "\"time\":1e999"),
        changed("reason", json!("x".repeat(MAX_BYTES))),
        "{\"format\": \"rcfd-read".to_string(),
        "[]".to_string(),
        String::new(),
    ];
    for (i, text) in bad.iter().enumerate() {
        put(i + 2, text);
    }
    let long = format!("a\u{1b}[31m\n{}", "é".repeat(300));
    put(bad.len() + 2, &changed("reason", json!(long)));
    std::fs::create_dir(p.dir.join(READINGS).join("40.json")).unwrap();
    let all = readings(&p.dir);
    let of: Vec<&Value> = all.iter().map(|r| &r["n"]).collect();
    assert_eq!(of, [&json!(1), &json!(bad.len() + 2)], "{all:#?}");
    let reason = all[1]["reason"].as_str().unwrap();
    assert_eq!(reason.chars().count(), 200);
    assert!(
        reason.starts_with("a[31mé") && !reason.contains(char::is_control),
        "{reason}"
    );
    ok(&c.call("list_windows", json!({})));
}

/// The end of the box (m) at snapshot `i`.
fn wall(i: usize) -> f64 {
    2.0 - 0.4 * i as f64
}

#[test]
fn g13_a_reading_on_a_mesh_that_moves() {
    let dir = common::project("f1597-g13");
    let run = rcfd_project::Project::open(&dir)
        .unwrap()
        .create_run("cases/cavity.toml", None, "test", json!({}))
        .unwrap()
        .id;
    let mesh = |i: usize| box_mesh([8, 4, 4], [wall(i), 1.0, 1.0], [Grading::Uniform; 3]).unwrap();
    let at = dir.join("runs").join(&run).join("fields");
    let mut w = Writer::create_moving(&at, &mesh(0), WriteOptions::default()).unwrap();
    for i in 0..3 {
        let m = mesh(i);
        let mut s = w.snapshot(10 * (i as u64 + 1), 0.1 * i as f64).unwrap();
        s.mesh(&m).unwrap();
        let v = vec![100.0 * i as f64 + 1.0; m.n_cells()];
        s.field("p", "Pa", Location::Cell, &v, Precision::F64).unwrap();
        s.commit().unwrap();
    }
    w.finish().unwrap();
    std::fs::create_dir_all(dir.join(".rcfd/windows")).unwrap();
    let mut c = client(&dir);
    let asks = [
        json!({"points": [[0.5, 0.5, 0.5], [1.5, 0.5, 0.5]]}),
        json!({"line": {"patch": "xmax"}}),
        json!({"line": {"from": [0.5, 0.5, 0.5], "to": [1.5, 0.5, 0.5], "n": 2, "mean": "plane"}}),
    ];
    for a in asks {
        let mut a = with(&run, a);
        a["snapshot"] = json!(0);
        ok(&c.call("sample_field", a));
    }
    let ws = Workspace::open(&dir).unwrap();
    for i in [0, 1, 2, 0] {
        let all = ws.readings_at(&run, i);
        let [points, patch, plane] = all.as_slice() else {
            panic!("{all:#?}");
        };
        // the mesh ends at 2.0, 1.6 and 1.2 m
        assert!(points["samples"][0].get("there").is_none(), "{points}");
        let gone = points["samples"][1].get("there") == Some(&json!(false));
        assert_eq!(gone, 1.5 > wall(i), "snapshot {i}: {points}");
        assert!(patch["samples"][0].get("there").is_none());
        assert_eq!(plane.get("outlines").is_some(), i == 0, "snapshot {i}");
        for r in &all {
            assert_eq!(json!([r["snapshot"], r["step"], r["time"]]), json!([0, 10, 0.0]));
        }
        assert_eq!(points["samples"][1]["value"], json!(1.0));
        assert_eq!(patch["samples"][0]["mean"], json!(1.0));
        assert_eq!(
            plane["samples"][0]["area"].as_f64().map(|a| (a - 1.0).abs() < 1e-12),
            Some(true)
        );
    }
    assert!(ws.readings_at("r-20260101T000000-0000", 0).is_empty());
}

/// A run of `cases/box.toml` on `mesh` that stored `fields`, each 1 m more than the distance along x of the cell.
fn box_run(dir: &Path, mesh: &Mesh, fields: &[&str]) -> String {
    // runs are told apart by the second in which they were made
    std::thread::sleep(std::time::Duration::from_millis(1100));
    let project = rcfd_project::Project::open(dir).unwrap();
    let id = project
        .create_run("cases/box.toml", None, "test", json!({}))
        .unwrap()
        .id;
    let at = dir.join("runs").join(&id).join("fields");
    let mut w = Writer::create(&at, mesh, WriteOptions::default()).unwrap();
    let mut s = w.snapshot(1, 0.0).unwrap();
    let v: Vec<f64> = mesh.cell_centres().iter().map(|c| 1.0 + c[0]).collect();
    for f in fields {
        s.field(f, "Pa", Location::Cell, &v, Precision::F64).unwrap();
    }
    s.commit().unwrap();
    w.finish().unwrap();
    id
}

/// The one of `all` nearest to `q`.
fn nearest(all: impl Iterator<Item = (usize, [f64; 3])>, q: [f64; 3]) -> usize {
    let far = |c: [f64; 3]| (0..3).map(|k| (c[k] - q[k]).powi(2)).sum::<f64>();
    all.min_by(|a, b| far(a.1).total_cmp(&far(b.1))).unwrap().0
}

#[test]
fn g14_a_probe_in_a_window_of_a_mesh_goes_on_with_it() {
    let dir = common::project("f1597-g14");
    let sides = ["xmin", "xmax", "ymin", "ymax", "zmin", "zmax"];
    let walls: String = sides
        .iter()
        .map(|s| format!("[boundaries.{s}]\nvelocity = \"fixed\"\n"))
        .collect();
    let case =
        "[mesh]\ngenerator = \"box_3d\"\nnx = 4\nny = 3\nnz = 2\nlx = 0.4\nly = 0.3\nlz = 0.2\n[physics]\nnu = 0.1\n"
            .to_string()
            + &walls
            + "[solver]\nalgorithm = \"simplec\"\nmax_iterations = 5\n";
    std::fs::write(dir.join("cases/box.toml"), case).unwrap();
    let _studio = studio(&dir);
    let mut c = client(&dir);
    let scene = json!({"version": 1, "mesh": "cases/box.toml", "objects": {"body": {"show": "surface"}}});
    ok(&c.call("open_window", json!({"window": "flow", "scene": scene})));
    let file = || std::fs::read(dir.join(".rcfd/windows/flow.json")).unwrap();
    let window = |c: &mut Mcp, args: Value| {
        let l = ok(&c.call("list_windows", args));
        l["windows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|w| w["name"] == "flow")
            .unwrap()
            .clone()
    };
    let (at, near_to) = ([0.17, 0.12, 0.13], [0.4, 0.12, 0.13]);
    let place_a = json!({"window": "flow", "probe": "a", "field": "p", "at": at});
    let place_b = json!({"window": "flow", "probe": "b", "field": "p", "patch": "xmax", "near": near_to});

    let before = file();
    let e = error(&c.call("place_probe", place_a.clone()));
    assert_eq!(e["code"], 1004, "{e}");
    assert!(e["message"].as_str().unwrap().contains("no run yet"), "{e}");
    assert_eq!(file(), before, "a refusal writes nothing");

    // by a search of the test's own: the cell at a, and the one behind the face nearest to b
    let by_hand = |m: &Mesh| {
        let a = nearest(m.cell_centres().iter().copied().enumerate(), at);
        let faces = m.patch("xmax").unwrap().faces();
        let f = nearest(faces.map(|f| (f, m.face_centres()[f])), near_to);
        [a, m.owner()[f]].map(|i| (json!(i), json!(1.0 + m.cell_centres()[i][0])))
    };
    let mesh = |n: [usize; 3]| box_mesh(n, [0.4, 0.3, 0.2], [Grading::Uniform; 3]).unwrap();
    let (first, second) = (mesh([4, 3, 2]), mesh([9, 5, 3]));
    let run = box_run(&dir, &first, &["p", "T"]);
    let want = by_hand(&first);
    for (ask, (cell, value)) in [&place_a, &place_b].into_iter().zip(&want) {
        let a = ok(&c.call("place_probe", ask.clone()));
        assert_eq!((&a["cell"], &a["value"], &a["run"]), (cell, value, &json!(run)), "{a}");
        assert!(a.get("on").is_none(), "{a}");
    }
    let kept = file();
    let probes = serde_json::from_slice::<Value>(&kept).unwrap()["probes"].clone();
    assert!(probes["a"].get("run").is_none(), "it goes with the window: {probes}");
    let mut other = place_a.clone();
    other["run"] = json!("r-20260101T000000-0000");
    assert_eq!(first_key(&error(&c.call("place_probe", other))), "probes.a.run");

    let run = box_run(&dir, &second, &["p"]);
    let want = by_hand(&second);
    assert_ne!(want, by_hand(&first), "another mesh has other cells");
    let w = window(&mut c, json!({}));
    assert_eq!(w["mesh"]["run"], json!(run), "{w}");
    for (n, (cell, value)) in ["a", "b"].into_iter().zip(&want) {
        let p = &w["probes"][n];
        assert_eq!((&p["cell"], &p["value"], &p["run"]), (cell, value, &json!(run)), "{p}");
    }
    let by_window = ok(&c.call("sample_field", json!({"window": "flow"})));
    assert_eq!(by_window["probes"]["a"]["value"], want[0].1);

    // what is read shows in it as in any window of the run, for the Studio that asks for it (D4)
    let why = json!({"points": [at], "reason": "the first look"});
    ok(&c.call("sample_field", with(&run, why)));
    let last = readings(&dir).pop().unwrap();
    assert_eq!(last["reason"], "the first look", "D10, through the tool");
    let last = last["n"].clone();
    assert!(window(&mut c, json!({})).get("readings").is_none());
    let w = window(&mut c, json!({"readings": true}));
    assert_eq!(w["readings"].as_array().unwrap().last().unwrap()["n"], last, "{w}");
    let told = |c: &mut Mcp| ok(&c.call("read_feed", json!({"since": 0})))["readings"].clone();
    assert_eq!([told(&mut c), told(&mut c)], [last, Value::Null], "said once");

    box_run(&dir, &second, &["T"]);
    let w = window(&mut c, json!({}));
    let p = &w["probes"]["a"];
    assert!(p["value"].is_null(), "{p}");
    assert!(p["error"].as_str().unwrap().contains("not stored by the run"), "{p}");

    // the runs are gone and the window shows the mesh again
    for r in std::fs::read_dir(dir.join("runs")).unwrap().flatten() {
        std::fs::remove_dir_all(r.path()).unwrap();
    }
    let w = window(&mut c, json!({"readings": true}));
    assert_ne!(w["mesh"]["showing"], "run", "{w}");
    for n in ["a", "b"] {
        let p = &w["probes"][n];
        assert!(p["value"].is_null() && p.get("time").is_none(), "{p}");
        assert!(p["error"].as_str().unwrap().contains("no run is shown"), "{p}");
    }
    assert_eq!(w["readings"], json!([]));
    assert_eq!(file(), kept, "only the calls have written");

    let a = ok(&c.call("open_window", json!({"window": "flow", "scene": scene})));
    let gone: Vec<&String> = a["probes_gone"].as_object().unwrap().keys().collect();
    assert_eq!(gone, ["a", "b"], "{a}");
}

/// D7: the switch is the person's, kept in the project, and no entry means on.
#[test]
fn g16_the_switch_of_the_project() {
    let p = layers("g16");
    let _studio = studio(&p.dir);
    let mut c = client(&p.dir);
    open(&mut c, "flow", &p.run);
    let dir = d(&p.dir);
    let mut state = |more: &[&str]| {
        let mut all = vec!["window-follow", dir.as_str()];
        all.extend(more);
        let (code, v) = cli(&all);
        let stage = ok(&c.call("list_windows", json!({})))["stage"].clone();
        (code, v["changed"].clone(), stage.get("follow").cloned())
    };
    assert_eq!(state(&["--on"]), (0, json!(false), None));
    assert_eq!(state(&["--off"]), (0, json!(true), Some(json!(false))));
    assert_eq!(state(&["--off"]), (0, json!(false), Some(json!(false))));
    for wrong in [&[][..], &["--on", "--off"], &["--maybe"]] {
        assert_eq!(state(wrong).0, 2, "{wrong:?}");
    }
    assert_eq!(state(&["--on"]), (0, json!(true), None));
    let journal = std::fs::read_to_string(p.dir.join(".rcfd/edits.jsonl")).unwrap();
    let lines: Vec<Value> = journal.lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    let said: Vec<&Value> = lines.iter().filter(|l| l.get("follow_readings").is_some()).collect();
    assert_eq!(said.len(), 2, "{said:?}");
    assert!(said.iter().all(|l| l["by_hand"] == true));
}

/// `link` to the folder `target` (a junction on Windows, which needs no privilege).
fn dir_link(target: &Path, link: &Path) {
    #[cfg(unix)]
    std::os::unix::fs::symlink(target, link).unwrap();
    #[cfg(windows)]
    {
        let native = |p: &Path| p.to_string_lossy().replace('/', "\\");
        let made = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J", &native(link), &native(target)])
            .output()
            .unwrap();
        assert!(made.status.success(), "{made:?}");
    }
}

/// D2: a folder of readings that leads out of the project is neither written, nor emptied, nor read.
#[test]
fn g12_a_folder_that_is_a_link_is_left_alone() {
    let p = layers("g12-link");
    std::fs::create_dir_all(p.dir.join(".rcfd/windows")).unwrap();
    let ask = with(&p.run, json!({"points": [[0.3, 0.5, 0.5]]}));
    let mut c = client(&p.dir);
    let kept = ok(&c.call("sample_field", ask.clone()));
    let good = files(&p.dir).pop().unwrap().1;
    drop(c);

    // more than are kept, so that a writer would take the oldest away
    let outside = common::project("f1597-g12-outside");
    let there = outside.join("readings");
    std::fs::create_dir_all(&there).unwrap();
    for n in 1..=KEPT + 3 {
        std::fs::write(there.join(format!("{n}.json")), &good).unwrap();
    }
    std::fs::create_dir_all(outside.join("windows")).unwrap();
    let all = || {
        let mut all: Vec<_> = std::fs::read_dir(&there)
            .unwrap()
            .map(|f| f.unwrap().file_name())
            .collect();
        all.sort();
        all
    };
    let before = all();
    let own = p.dir.join(".rcfd");
    for link in [p.dir.join(READINGS), own.clone()] {
        let inner = link != own;
        std::fs::remove_dir_all(&link).unwrap();
        dir_link(if inner { &there } else { &outside }, &link);
        assert!(p.dir.join(READINGS).join("1.json").is_file(), "the link leads there");
        assert_eq!((newest(&p.dir), readings(&p.dir)), (None, vec![]));
        let mut c = client(&p.dir);
        let mut a = ok(&c.call("sample_field", ask.clone()));
        assert_eq!(a.as_object_mut().unwrap().remove("kept"), Some(json!(false)), "{a}");
        assert_eq!(a, kept);
        assert_eq!(all(), before, "{}", link.display());
        drop(c);
        // the link alone; what it leads to stays, and the next turn has a folder again
        if inner {
            #[cfg(windows)]
            std::fs::remove_dir(&link).unwrap();
            #[cfg(unix)]
            std::fs::remove_file(&link).unwrap();
        }
    }
}
