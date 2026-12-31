//! ADR 1533 (F-1421): named Studio windows, each with one scene, through the `rcfd-mcp` and `rcfd` binaries over a project
//! with two stored runs on one box of 2 x 1 x 1 m, a uniform flow along x and a "stress" run. A1: each tool and its
//! command give the same answer. A2: at most four windows, also when six processes open one at once. A3: a closed window
//! comes back with its scene and camera. A4: a pinned window is closed by no tool. A5: the four kinds of object in one
//! scene, with the counts of `derive_picture`. A6 and A7: the camera against the formula of D4, and from upstream. A8: a
//! change of one object leaves the others and the camera. A9: a wrong value is refused at its key and changes nothing.

mod common;

use common::Mcp;
use rcfd_mesh::gen::{box_mesh, Grading};
use rcfd_tsstore::{Location, Precision, WriteOptions, Writer};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::Command;

/// The box of both runs (m).
const L: [f64; 3] = [2.0, 1.0, 1.0];

struct Proj {
    dir: PathBuf,
    flow: String,
    stress: String,
    /// The Studio's reading server, which makes the project open in a Studio.
    _studio: Mcp,
}

type Fields<'a> = &'a [(&'a str, &'a str, &'a dyn Fn([f64; 3]) -> f64)];

fn run(dir: &Path, fields: Fields) -> String {
    let p = rcfd_project::Project::open(dir).unwrap();
    let id = p.create_run("cases/cavity.toml", None, "test", json!({})).unwrap().id;
    let mesh = box_mesh([8, 4, 4], L, [Grading::Uniform; 3]).unwrap();
    let store = dir.join("runs").join(&id).join("fields");
    let mut w = Writer::create(&store, &mesh, WriteOptions::default()).unwrap();
    let mut s = w.snapshot(1, 0.0).unwrap();
    for (name, unit, f) in fields {
        let v: Vec<f64> = mesh.cell_centres().iter().map(|c| f(*c)).collect();
        s.field(name, unit, Location::Cell, &v, Precision::F64).unwrap();
    }
    s.commit().unwrap();
    w.finish().unwrap();
    id
}

fn proj(tag: &str) -> Proj {
    let dir = common::project(&format!("f1421-{tag}"));
    let flow = run(
        &dir,
        &[
            ("p", "Pa", &|c| 100.0 * c[0] + c[1]),
            ("ux", "m/s", &|_| 3.0),
            ("uy", "m/s", &|_| 0.0),
            ("uz", "m/s", &|_| 0.0),
        ],
    );
    let stress = run(
        &dir,
        &[
            ("von_mises", "Pa", &|c| 1e6 * (2.0 - c[0])),
            ("u_magnitude", "m", &|c| c[0]),
        ],
    );
    let mut studio = Mcp::start(&["--project", &d(&dir), "--client", "studio", "--read-only", "--canvas"]);
    studio.request("tools/list", json!({}));
    Proj {
        dir,
        flow,
        stress,
        _studio: studio,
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

/// A scene of one body.
fn body(run: &str) -> Value {
    json!({"version": 1, "run": run, "objects": {"wing": {"show": "surface", "field": "p"}}})
}

fn window(c: &mut Mcp, name: &str) -> Value {
    let l = ok(&c.call("list_windows", json!({})));
    let w = l["windows"].as_array().unwrap().iter().find(|w| w["name"] == name);
    w.unwrap_or_else(|| panic!("no window {name}: {l}")).clone()
}

fn file(p: &Proj, name: &str) -> Option<Vec<u8>> {
    std::fs::read(p.dir.join(format!(".rcfd/windows/{name}.json"))).ok()
}

/// `rcfd project <args>`: exit code and the JSON it printed (stdout, or stderr for a refusal).
fn cli(args: &[&str]) -> (i32, Value) {
    let rcfd = common::binaries().with_file_name(format!("rcfd{}", std::env::consts::EXE_SUFFIX));
    let o = Command::new(rcfd).arg("project").args(args).output().unwrap();
    let code = o.status.code().unwrap();
    let text = String::from_utf8(if code == 0 { o.stdout } else { o.stderr }).unwrap();
    (code, serde_json::from_str(&text).unwrap_or(json!(text)))
}

/// An answer without what differs between two calls: the hash (it covers the time and the actor).
fn same(v: &Value) -> Value {
    let mut v = v.clone();
    let strip = |o: &mut Value| {
        for k in ["hash", "changed", "actor", "reason", "window", "name", "path"] {
            if k != "changed" || o[k].is_string() {
                o.as_object_mut().unwrap().remove(k);
            }
        }
    };
    strip(&mut v);
    if let Some(l) = v.get_mut("windows").and_then(Value::as_array_mut) {
        l.iter_mut().for_each(strip);
    }
    v
}

/// ADR 1533 A1: two projects of the same make, one driven by the tools, one by the commands.
#[test]
fn a1_each_tool_and_its_command_give_the_same_answer() {
    let (t, c) = (proj("a1t"), proj("a1c"));
    let mut m = client(&t.dir);
    let dir = d(&c.dir);
    let ids = |v: Value, p: &Proj| -> Value {
        let s = v.to_string().replace(&p.flow, "FLOW").replace(&p.stress, "STRESS");
        same(&serde_json::from_str(&s).unwrap())
    };
    let scene_c = body(&c.flow).to_string();
    let set_t = json!({"run": t.stress, "field": "von_mises"});
    let set_c = json!({"run": c.stress, "field": "von_mises"}).to_string();
    let camera = json!({"from": "above"});
    let cam = camera.to_string();
    let steps: Vec<(&str, Value, Vec<&str>)> = vec![
        (
            "open_window",
            json!({"window": "a", "scene": body(&t.flow)}),
            vec!["window-open", &dir, "a", "--scene", &scene_c],
        ),
        ("open_window", json!({"window": "a"}), vec!["window-open", &dir, "a"]),
        (
            "change_scene",
            json!({"window": "a", "object": "wing", "set": set_t}),
            vec!["window-change", &dir, "a", "--object", "wing", "--set", &set_c],
        ),
        (
            "change_scene",
            json!({"window": "a", "camera": camera}),
            vec!["window-change", &dir, "a", "--camera", &cam],
        ),
        (
            "change_scene",
            json!({"window": "a", "place": "left"}),
            vec!["window-change", &dir, "a", "--place", "left"],
        ),
        (
            "change_scene",
            json!({"window": "a", "object": "wing", "remove": true}),
            vec!["window-change", &dir, "a", "--object", "wing", "--remove"],
        ),
        ("list_windows", json!({}), vec!["window-list", &dir]),
        (
            "close_window",
            json!({"window": "a", "reason": "done"}),
            vec!["window-close", &dir, "a", "--reason", "done"],
        ),
        ("close_window", json!({"window": "a"}), vec!["window-close", &dir, "a"]),
        (
            "open_window",
            json!({"window": "a", "place": "right"}),
            vec!["window-open", &dir, "a", "--place", "right"],
        ),
        (
            "close_window",
            json!({"window": "no"}),
            vec!["window-close", &dir, "no"],
        ),
    ];
    for (tool, args, command) in steps {
        let r = m.call(tool, args.clone());
        let (code, v) = cli(&command);
        eprintln!("A1 {tool}: exit {code}, {v}");
        let failed = r["isError"] == true;
        assert_eq!(code, i32::from(failed), "{tool} {args}: {v}");
        if failed {
            let e = &r["structuredContent"]["error"];
            assert_eq!(
                (&e["code"], &e["message"]),
                (&v["code"], &v["message"]),
                "{tool} {args}"
            );
        } else {
            assert_eq!(ids(ok(&r), &t), ids(v, &c), "{tool} {args}");
        }
    }
}

/// ADR 1533 A2, one client: the fifth window is refused and nothing is written; an open one is reused.
#[test]
fn a2_a_fifth_window_is_refused_and_names_the_four() {
    let p = proj("a2");
    let mut c = client(&p.dir);
    let mut places = Vec::new();
    for n in ["w1", "w2", "w3", "w4"] {
        let r = ok(&c.call("open_window", json!({"window": n, "scene": body(&p.flow)})));
        assert_eq!((&r["did"], &r["studios"]), (&json!("opened"), &json!(1)), "{r}");
        places.push(r["place"].clone());
    }
    assert_eq!(
        json!(places),
        json!(["top-right", "bottom-right", "top-left", "bottom-left"])
    );
    let e = error(&c.call("open_window", json!({"window": "w5", "scene": body(&p.flow)})));
    eprintln!("A2: {e}");
    assert_eq!(e["code"], 1004);
    assert_eq!(e["data"]["possible"], json!(["w1", "w2", "w3", "w4"]));
    assert!(file(&p, "w5").is_none(), "a file was written");
    let r = ok(&c.call("open_window", json!({"window": "w4", "scene": body(&p.flow)})));
    assert_eq!(r["did"], "reused");
    ok(&c.call("close_window", json!({"window": "w2"})));
    let r = ok(&c.call("open_window", json!({"window": "w5", "scene": body(&p.flow)})));
    assert_eq!((&r["did"], &r["place"]), (&json!("opened"), &json!("bottom-right")));
    // the closed one does not come back past the limit either
    assert_eq!(error(&c.call("open_window", json!({"window": "w2"})))["code"], 1004);
}

/// ADR 1533 A2, six processes at once: four windows, whoever comes first.
#[test]
fn a2_six_clients_at_once_open_four_windows() {
    let p = proj("a2par");
    let threads: Vec<_> = (0..6)
        .map(|k| {
            let (dir, scene) = (p.dir.clone(), body(&p.flow));
            std::thread::spawn(move || {
                let r = client(&dir).call("open_window", json!({"window": format!("w{k}"), "scene": scene}));
                (r["isError"] == false, r["structuredContent"]["error"]["code"].clone())
            })
        })
        .collect();
    let got: Vec<(bool, Value)> = threads.into_iter().map(|t| t.join().unwrap()).collect();
    eprintln!("A2: {got:?}");
    let open = ok(&client(&p.dir).call("list_windows", json!({})))["open"].clone();
    // a client works its change out again when another was faster, which happens at most four times: none is told to
    // call again
    assert_eq!(open, 4);
    assert_eq!(got.iter().filter(|g| g.0).count(), 4, "{got:?}");
    assert!(got.iter().all(|g| g.0 || g.1 == 1004), "{got:?}");
}

/// ADR 1533 A3.
#[test]
fn a3_a_closed_window_comes_back_with_its_scene_and_camera() {
    let p = proj("a3");
    let mut c = client(&p.dir);
    let mut scene = body(&p.flow);
    scene["camera"] = json!({"from": "upstream-above"});
    ok(&c.call(
        "open_window",
        json!({"window": "wing", "scene": scene, "place": "left"}),
    ));
    let before = window(&mut c, "wing");
    ok(&c.call("close_window", json!({"window": "wing"})));
    assert_eq!(window(&mut c, "wing")["open"], false);
    // another client, as after a restart
    let r = ok(&client(&p.dir).call("open_window", json!({"window": "wing"})));
    assert_eq!(r["did"], "reopened");
    let after = window(&mut c, "wing");
    for k in ["scene", "view", "draw", "place", "pinned", "open"] {
        assert_eq!(before[k].to_string(), after[k].to_string(), "{k}");
    }
    assert_eq!(after["scene"], scene);
    let e = error(&c.call("open_window", json!({"window": "new"})));
    assert_eq!(
        e["data"]["errors"][0],
        json!({"key": "scene", "reason": "is required: 'new' is a new window", "possible": ["wing"]})
    );
}

/// ADR 1533 A4.
#[test]
fn a4_a_pinned_window_is_closed_by_no_tool() {
    let p = proj("a4");
    let mut c = client(&p.dir);
    ok(&c.call("open_window", json!({"window": "wing", "scene": body(&p.flow)})));
    let dir = d(&p.dir);
    assert_eq!(cli(&["window-pin", &dir, "wing"]).0, 0);
    let before = file(&p, "wing").unwrap();
    let e = error(&c.call("close_window", json!({"window": "wing"})));
    eprintln!("A4: {e}");
    assert_eq!(e["code"], 1004);
    assert!(e["message"].as_str().unwrap().contains("pinned by the person"));
    let (code, v) = cli(&["window-close", &dir, "wing"]);
    assert_eq!((code, &v["code"]), (1, &json!(1004)));
    assert_eq!(file(&p, "wing").unwrap(), before, "the file changed");
    // no tool takes the pin off
    let list = c.request("tools/list", json!({}))["result"]["tools"].to_string();
    assert!(!list.contains("pin_window"));
    // a scene can be changed in it, and the pin stays
    ok(&c.call(
        "change_scene",
        json!({"window": "wing", "object": "wing", "set": {"opacity": 0.5}}),
    ));
    ok(&c.call("open_window", json!({"window": "wing", "scene": body(&p.flow)})));
    assert_eq!(window(&mut c, "wing")["pinned"], true);
    assert_eq!(cli(&["window-pin", &dir, "wing", "--off"]).0, 0);
    ok(&c.call("close_window", json!({"window": "wing"})));
    assert_eq!(
        cli(&["window-pin", &dir, "wing"]).1["code"],
        1002,
        "a closed window is not pinned"
    );
}

/// ADR 1533 A5.
#[test]
fn a5_four_kinds_of_object_in_one_scene_with_the_counts_of_derive_picture() {
    let p = proj("a5");
    let mut c = client(&p.dir);
    let scene = json!({"version": 1, "run": p.flow, "objects": {
        "wall": {"show": "surface", "patch": "ymin", "field": "p", "range": [0, 50], "opacity": 0.4},
        "plane": {"show": "cut", "field": "p", "axis": "z", "at": 0.4, "range": [10, 90], "opacity": 0.8},
        "level": {"show": "iso", "of": "p", "level": 100.0, "field": "speed", "opacity": 1},
        "lines": {"show": "streamlines", "seeds": 5, "range": [0, 3]}
    }});
    ok(&c.call("open_window", json!({"window": "all", "scene": scene})));
    let draw = window(&mut c, "all")["draw"].clone();
    eprintln!("A5: {draw}");
    // ymin has 8 x 4 quadrilaterals; the p of its cells is 100 x + y at the centres
    assert_eq!(draw["wall"]["triangles"], 64);
    assert_eq!(draw["wall"]["range"], json!([0.0, 50.0]));
    assert_eq!(
        (&draw["wall"]["unit"], &draw["wall"]["patch"]),
        (&json!("Pa"), &json!("ymin"))
    );
    assert_eq!(
        draw["wall"]["box"],
        json!({"min": [0.0, 0.0, 0.0], "max": [2.0, 0.0, 1.0]})
    );
    for (name, count, theirs) in [
        ("plane", "triangles", "triangles"),
        ("level", "triangles", "triangles"),
        ("lines", "lines", "lines_drawn"),
    ] {
        let mut args = draw[name]["derive"].clone();
        args["run"] = json!(p.flow);
        let r = ok(&c.call("derive_picture", args));
        assert_eq!(draw[name][count], r[theirs], "{name}");
        assert!(r[theirs].as_u64().unwrap() > 0, "{name}");
        assert_eq!(draw[name]["box"], r["bounds"], "{name}");
    }
    assert_eq!(draw["lines"]["lines"], 5);
}

fn v3(v: &Value) -> [f64; 3] {
    [0, 1, 2].map(|k| v[k].as_f64().unwrap())
}

/// ADR 1533 A6 and A7.
#[test]
fn a6_a7_the_camera_is_the_one_of_the_formula() {
    let p = proj("a6");
    let mut c = client(&p.dir);
    ok(&c.call("open_window", json!({"window": "w", "scene": body(&p.flow)})));
    let r = 0.5 * (4.0f64 + 1.0 + 1.0).sqrt();
    let dist = 1.08 * r / 15f64.to_radians().sin();
    let quarter = (1.0f64 + 1.6 * 1.6 + 1.1 * 1.1).sqrt();
    let up_from = (1.0f64 + 0.36).sqrt();
    let (z, y) = ([0.0, 0.0, 1.0], [0.0, 1.0, 0.0]);
    let mut worst = 0.0f64;
    for (from, dir, up) in [
        ("x", [1.0, 0.0, 0.0], z),
        ("-x", [-1.0, 0.0, 0.0], z),
        ("y", [0.0, 1.0, 0.0], z),
        ("-y", [0.0, -1.0, 0.0], z),
        ("z", [0.0, 0.0, 1.0], y),
        ("-z", [0.0, 0.0, -1.0], y),
        ("above", [0.0, 0.0, 1.0], y),
        ("below", [0.0, 0.0, -1.0], y),
        ("three-quarter", [1.0 / quarter, -1.6 / quarter, 1.1 / quarter], z),
        // A7: the flow is along +x
        ("upstream", [-1.0, 0.0, 0.0], z),
        ("downstream", [1.0, 0.0, 0.0], z),
        ("upstream-above", [-1.0 / up_from, 0.0, 0.6 / up_from], z),
        ("downstream-above", [1.0 / up_from, 0.0, 0.6 / up_from], z),
    ] {
        let v = ok(&c.call("change_scene", json!({"window": "w", "camera": {"from": from}})))["view"].clone();
        assert_eq!(v3(&v["target"]), [1.0, 0.5, 0.5], "{from}");
        assert_eq!((v3(&v["up"]), &v["fov"]), (up, &json!(30.0)), "{from}");
        let eye = v3(&v["eye"]);
        for k in 0..3 {
            let want = [1.0, 0.5, 0.5][k] + dist * dir[k];
            worst = worst.max((eye[k] - want).abs() / dist);
        }
    }
    println!("A6, A7: largest difference {worst:.1e} of the distance (limits 1e-12 and 1e-9)");
    assert!(worst <= 1e-12, "{worst}");
    // by coordinates, as given
    let v = ok(&c.call(
        "change_scene",
        json!({"window": "w", "camera": {"eye": [5, 0, 0], "target": [1, 0, 0]}}),
    ))["view"]
        .clone();
    assert_eq!(
        v,
        json!({"eye": [5.0, 0.0, 0.0], "target": [1.0, 0.0, 0.0], "up": [0.0, 0.0, 1.0], "fov": 30.0})
    );
}

/// ADR 1533 A8: flow to stress on the same picture.
#[test]
fn a8_a_change_of_one_object_leaves_the_others_and_the_camera() {
    let p = proj("a8");
    let mut c = client(&p.dir);
    let scene = json!({"version": 1, "run": p.flow, "objects": {
        "wing": {"show": "surface", "patch": "xmin", "field": "p", "range": [0, 200], "opacity": 0.9},
        "plane": {"show": "cut", "field": "p", "axis": "z", "at": 0.4}
    }, "camera": {"frame": ["wing"], "from": "upstream-above"}});
    ok(&c.call("open_window", json!({"window": "w", "scene": scene})));
    let a = window(&mut c, "w");
    // the whole body of the other run: its box is larger than that of the patch the camera framed
    let set = json!({"run": p.stress, "field": "von_mises", "patch": null});
    let r = ok(&c.call(
        "change_scene",
        json!({"window": "w", "object": "wing", "set": set, "reason": "the stress"}),
    ));
    eprintln!("A8: {r}");
    let mut changed: Vec<String> = serde_json::from_value(r["changed"].clone()).unwrap();
    changed.sort();
    assert_eq!(
        changed,
        ["field", "patch", "range", "run"].map(|k| format!("objects.wing.{k}"))
    );
    let b = window(&mut c, "w");
    assert_eq!(
        b["scene"]["objects"]["wing"],
        json!({"show": "surface", "run": p.stress, "field": "von_mises", "opacity": 0.9})
    );
    assert_ne!(a["draw"]["wing"]["box"], b["draw"]["wing"]["box"]);
    for key in [
        "/view",
        "/scene/camera",
        "/scene/run",
        "/scene/objects/plane",
        "/draw/plane",
        "/place",
        "/pinned",
    ] {
        assert_eq!(
            a.pointer(key).unwrap().to_string(),
            b.pointer(key).unwrap().to_string(),
            "{key}"
        );
    }
    // the same change again changes nothing and writes nothing
    let bytes = file(&p, "w");
    let r = ok(&c.call(
        "change_scene",
        json!({"window": "w", "object": "wing", "set": {"field": "von_mises"}}),
    ));
    assert_eq!(r["changed"], json!([]));
    assert_eq!(file(&p, "w"), bytes);
    // an object added and taken away: the camera stays
    ok(&c.call(
        "change_scene",
        json!({"window": "w", "object": "lines", "set": {"show": "streamlines"}}),
    ));
    ok(&c.call(
        "change_scene",
        json!({"window": "w", "object": "lines", "remove": true}),
    ));
    let e = window(&mut c, "w");
    assert_eq!(
        (&e["view"], &e["scene"], &e["draw"]),
        (&b["view"], &b["scene"], &b["draw"])
    );
}

/// ADR 1533 A9.
#[test]
fn a9_a_wrong_value_is_refused_at_its_key_with_what_is_possible() {
    let p = proj("a9");
    let mut c = client(&p.dir);
    ok(&c.call("open_window", json!({"window": "w", "scene": body(&p.flow)})));
    let before = file(&p, "w");
    let runs = json!({"runs": 2});
    let list = |v: &[&str]| json!(v);
    let obj = |o: Value| json!({"version": 1, "run": p.flow, "objects": {"a": o}});
    let cam = |c: Value| json!({"version": 1, "run": p.flow, "objects": {"a": {"show": "surface"}}, "camera": c});
    let fields = ["p", "ux", "uy", "uz"];
    let with_speed = ["p", "ux", "uy", "uz", "speed"];
    let cases: Vec<(Value, &str, Value)> = vec![
        (
            json!({"version": 2, "run": p.flow, "objects": {"a": {"show": "surface"}}}),
            "scene.version",
            json!([1]),
        ),
        (
            json!({"version": 1, "run": "r-20000101T000000-0000", "objects": {"a": {"show": "surface"}}}),
            "scene.run",
            runs.clone(),
        ),
        (
            json!({"version": 1, "objects": {"a": {"show": "surface"}}}),
            "scene.objects.a.run",
            runs.clone(),
        ),
        (
            json!({"version": 1, "run": p.flow}),
            "scene.objects",
            list(&["surface", "cut", "iso", "streamlines"]),
        ),
        (
            json!({"version": 1, "run": p.flow, "objects": {"a": {"show": "surface"}}, "clock": "main"}),
            "scene.clock",
            list(&["version", "run", "objects", "camera", "chart", "mesh", "follow"]),
        ),
        (
            obj(json!({"show": "probe"})),
            "scene.objects.a.show",
            list(&["surface", "cut", "iso", "streamlines"]),
        ),
        (
            obj(json!({"show": "surface", "patch": "wing"})),
            "scene.objects.a.patch",
            list(&["xmin", "xmax", "ymin", "ymax", "zmin", "zmax"]),
        ),
        (
            obj(json!({"show": "surface", "field": "von_mises"})),
            "scene.objects.a.field",
            list(&fields),
        ),
        (
            obj(json!({"show": "surface", "field": "p", "range": [3, 1]})),
            "scene.objects.a.range",
            Value::Null,
        ),
        (
            obj(json!({"show": "surface", "opacity": 0})),
            "scene.objects.a.opacity",
            Value::Null,
        ),
        (
            obj(json!({"show": "surface", "level": 1})),
            "scene.objects.a.level",
            list(&["show", "run", "field", "range", "opacity", "patch", "edges"]),
        ),
        (
            obj(json!({"show": "cut", "field": "p", "axis": "w", "at": 0.5})),
            "scene.objects.a.axis",
            list(&["x", "y", "z"]),
        ),
        (
            obj(json!({"show": "cut", "field": "p", "axis": "x", "at": 7})),
            "scene.objects.a.at",
            json!({"above": 0.0, "below": 2.0}),
        ),
        (
            obj(json!({"show": "cut", "axis": "x", "at": 1})),
            "scene.objects.a.field",
            list(&with_speed),
        ),
        (
            obj(json!({"show": "iso", "of": "p", "level": 1e9})),
            "scene.objects.a.level",
            // the values at the centres of the first and the last cell, 100 x + y
            json!({"above": 12.625, "below": 188.375}),
        ),
        (
            obj(json!({"show": "iso", "of": "T", "level": 1})),
            "scene.objects.a.of",
            list(&with_speed),
        ),
        (
            obj(json!({"show": "streamlines", "seeds": 0})),
            "scene.objects.a.seeds",
            Value::Null,
        ),
        (
            obj(json!({"show": "streamlines", "field": "p"})),
            "scene.objects.a.field",
            list(&["speed"]),
        ),
        (
            obj(json!({"show": "streamlines", "run": p.stress})),
            "scene.objects.a.run",
            runs.clone(),
        ),
        (cam(json!({"frame": ["b"]})), "scene.camera.frame", list(&["a"])),
        (cam(json!({"from": "left"})), "scene.camera.from", json!({"sides": 13})),
        (cam(json!({"eye": [0, 0, 0]})), "scene.camera.target", Value::Null),
        (
            cam(json!({"eye": [0, 0, 5], "target": [0, 0, 0], "up": [0, 0, 1]})),
            "scene.camera.up",
            Value::Null,
        ),
    ];
    for (scene, key, possible) in cases {
        let e = error(&c.call("open_window", json!({"window": "w", "scene": scene})));
        let first = &e["data"]["errors"][0];
        eprintln!("A9: {}", e["message"]);
        assert_eq!((&e["code"], &first["key"]), (&json!(1003), &json!(key)), "{e}");
        assert_eq!(e["data"]["errors_total"], 1, "{e}");
        let got = first.get("possible").cloned().unwrap_or(Value::Null);
        if let Some(n) = possible.get("runs").or(possible.get("sides")) {
            assert_eq!(json!(got.as_array().unwrap().len()), *n, "{key}: {got}");
        } else if let Some(lo) = possible["above"].as_f64() {
            // an interval of stored values: to the roundoff of the solver that stored them
            let near = |k: &str| (got[k].as_f64().unwrap() / possible[k].as_f64().unwrap_or(lo) - 1.0).abs() < 1e-12;
            assert!(got == possible || (near("above") && near("below")), "{key}: {got}");
        } else {
            assert_eq!(got, possible, "{key}");
        }
    }
    // the four sides of the flow are not possible for a run without a velocity
    let e = error(&c.call(
        "open_window",
        json!({"window": "w", "scene": {"version": 1, "run": p.stress, "objects": {"a": {"show": "surface"}}, "camera": {"from": "upstream"}}}),
    ));
    assert_eq!(e["data"]["errors"][0]["key"], "scene.camera.from");
    assert!(
        !e["data"]["errors"][0]["possible"].to_string().contains("stream"),
        "{e}"
    );
    // change_scene names the key the same way
    let e = error(&c.call(
        "change_scene",
        json!({"window": "w", "object": "wing", "set": {"field": "T"}}),
    ));
    assert_eq!(e["data"]["errors"][0]["key"], "scene.objects.wing.field");
    // more than one part, or none
    for args in [
        json!({"window": "w"}),
        json!({"window": "w", "place": "left", "camera": {}}),
        json!({"window": "w", "object": "wing"}),
        json!({"window": "w", "set": {"field": "p"}, "camera": {}}),
    ] {
        assert_eq!(error(&c.call("change_scene", args.clone()))["code"], -32602, "{args}");
    }
    assert_eq!(file(&p, "w"), before, "a refused call changed the file");
    // a file of a later version is left alone
    let path = p.dir.join(".rcfd/windows/later.json");
    std::fs::write(&path, r#"{"format": "rcfd-window", "version": 2}"#).unwrap();
    let e = error(&c.call("open_window", json!({"window": "later", "scene": body(&p.flow)})));
    assert!(e["message"].as_str().unwrap().contains("later.json: version"), "{e}");
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        r#"{"format": "rcfd-window", "version": 2}"#
    );
    assert!(window(&mut c, "later")["error"].is_string());
}

/// ADR 1533 D5: with no Studio open a window is not opened and nothing is written; the journal carries each change.
#[test]
fn with_no_studio_nothing_opens_and_every_change_is_in_the_journal() {
    let mut p = proj("journal");
    let mut c = client(&p.dir);
    ok(&c.call(
        "open_window",
        json!({"window": "w", "scene": body(&p.flow), "reason": "the pressure"}),
    ));
    ok(&c.call(
        "change_scene",
        json!({"window": "w", "object": "wing", "set": {"opacity": 0.5}}),
    ));
    ok(&c.call("close_window", json!({"window": "w"})));
    let log = std::fs::read_to_string(p.dir.join(".rcfd/edits.jsonl")).unwrap();
    let lines: Vec<Value> = log
        .lines()
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
        .filter(|l| l["window"] == "w")
        .collect();
    let kinds: Vec<&Value> = lines.iter().map(|l| &l["kind"]).collect();
    assert_eq!(
        json!(kinds),
        json!(["window_opened", "window_changed", "window_closed"])
    );
    assert_eq!(
        (&lines[0]["reason"], &lines[0]["who"]),
        (&json!("the pressure"), &json!("open_window"))
    );
    assert_eq!(lines[1]["parts"], json!(["objects.wing.opacity"]));
    let other = Mcp::start(&["--project", &d(&p.dir)]);
    drop(std::mem::replace(&mut p._studio, other));
    let before = file(&p, "w");
    let e = error(&c.call("open_window", json!({"window": "w"})));
    assert_eq!(e["code"], 1002, "{e}");
    assert_eq!(file(&p, "w"), before);
}
