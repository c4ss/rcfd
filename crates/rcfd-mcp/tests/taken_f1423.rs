//! ADR 1556 (F-1423): the words that take a control back, through the `rcfd-mcp` and `rcfd` binaries. T5: each way a request
//! gives a held control back leaves one entry and one journal line, both with the same sentence. T7 and T8, the engine's
//! part: an entry stays until the person answers it, and one command gives them back what they had. T10: no tool closes a
//! window whose camera the person holds.

mod common;

use common::{ok, Mcp};
use rcfd_mesh::gen::{box_mesh, Grading};
use rcfd_tsstore::{Location, Precision, WriteOptions, Writer};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::process::Command;

struct Proj {
    dir: PathBuf,
    _studio: Mcp,
}

/// A project with a run of five snapshots, and a client that has opened the windows `flow` and `side` on it.
fn proj(tag: &str) -> (Proj, Mcp) {
    let dir = common::project(&format!("f1423-{tag}"));
    let p = rcfd_project::Project::open(&dir).unwrap();
    let run = p.create_run("cases/cavity.toml", None, "test", json!({})).unwrap().id;
    let mesh = box_mesh([8, 4, 4], [2.0, 1.0, 1.0], [Grading::Uniform; 3]).unwrap();
    let mut store = Writer::create(
        &dir.join("runs").join(&run).join("fields"),
        &mesh,
        WriteOptions::default(),
    )
    .unwrap();
    for i in 0..5u64 {
        let mut s = store.snapshot(10 * (i + 1), 0.1 * (i + 1) as f64).unwrap();
        let v: Vec<f64> = mesh.cell_centres().iter().map(|c| c[0] * (i + 1) as f64).collect();
        s.field("p", "Pa", Location::Cell, &v, Precision::F64).unwrap();
        s.commit().unwrap();
    }
    drop(store);
    let at = dir.display().to_string();
    let mut studio = Mcp::start(&["--project", &at, "--client", "studio", "--read-only", "--canvas"]);
    studio.request("tools/list", json!({}));
    let mut c = Mcp::start(&["--project", &at]);
    for name in ["flow", "side"] {
        let scene = json!({"version": 1, "run": run, "objects": {"box": {"show": "surface", "field": "p"}}});
        ok(&c.call("open_window", json!({"window": name, "scene": scene})));
    }
    (Proj { dir, _studio: studio }, c)
}

impl Proj {
    fn cli(&self, args: &[&str]) -> (i32, Value) {
        let rcfd = common::binaries().with_file_name(format!("rcfd{}", std::env::consts::EXE_SUFFIX));
        let dir = self.dir.display().to_string();
        let mut a = vec!["project", args[0], &dir];
        a.extend(&args[1..]);
        let o = Command::new(rcfd).args(a).output().unwrap();
        let code = o.status.code().unwrap();
        let text = String::from_utf8(if code == 0 { o.stdout } else { o.stderr }).unwrap();
        (code, serde_json::from_str(&text).unwrap_or(json!(text)))
    }

    /// What the person does by hand.
    fn hand(&self, args: &[&str]) -> Value {
        let (code, v) = self.cli(args);
        assert_eq!(code, 0, "{args:?}: {v}");
        v
    }

    fn touch(&self, control: &str) {
        match control {
            "clock" => self.hand(&["window-seek", "--to", "{\"snapshot\": 2}", "--by-hand"]),
            "selection" => self.hand(&[
                "window-seek",
                "--window",
                "flow",
                "--to",
                "{\"at\": [0.3, 0.3, 0.3]}",
                "--by-hand",
            ]),
            _ => self.hand(&["window-control", control, "--window", "flow", "--take"]),
        };
    }

    /// The journal lines that say that a control was given back.
    fn journal(&self) -> Vec<Value> {
        let text = std::fs::read_to_string(self.dir.join(".rcfd/edits.jsonl")).unwrap();
        let all = text.lines().map(|l| serde_json::from_str::<Value>(l).unwrap());
        all.filter(|l| !l["gave_back"].is_null()).collect()
    }

    /// The bytes of the stage and of the window `flow`.
    fn files(&self) -> Vec<Vec<u8>> {
        [".rcfd/stage.json", ".rcfd/windows/flow.json"]
            .map(|f| std::fs::read(self.dir.join(f)).unwrap_or_default())
            .to_vec()
    }
}

fn stage(c: &mut Mcp) -> Value {
    ok(&c.call("list_windows", json!({})))["stage"].clone()
}

/// ADR 1556 T5.
#[test]
fn t5_every_request_that_gives_a_control_back_is_said() {
    let (p, mut c) = proj("t5");
    let place = json!({"window": "flow", "to": {"field": "p", "extreme": "max"}});
    let with = |mut a: Value, r: &str| {
        a["request"] = json!(r);
        a
    };
    // nothing held: nothing to say
    ok(&c.call("seek", with(json!({"to": {"snapshot": 1}}), "the second moment")));
    ok(&c.call("take_control", json!({"control": "clock", "request": "go on then"})));
    assert!(stage(&mut c)["taken"].is_null());
    assert_eq!(p.journal(), Vec::<Value>::new());

    let ways = [
        (
            &["clock"][..],
            "seek",
            with(json!({"to": {"snapshot": 0}}), "back to the \"start\""),
            "the clock",
        ),
        (
            &["clock"],
            "play",
            with(json!({"seconds": 100}), "play it"),
            "the clock",
        ),
        (
            &["clock"],
            "take_control",
            with(json!({"control": "clock"}), "lead again"),
            "the clock",
        ),
        (
            &["selection", "camera"],
            "seek",
            with(place, "zeig mir das Maximum, größer"),
            "the selection and the camera of window 'flow'",
        ),
        (
            &["camera"],
            "take_control",
            with(json!({"control": "camera", "window": "flow"}), "back to the flow"),
            "the camera of window 'flow'",
        ),
        (
            &["window"],
            "take_control",
            with(json!({"control": "window", "window": "flow"}), "put it left"),
            "window 'flow'",
        ),
    ];
    for (n, (controls, tool, args, what)) in ways.iter().enumerate() {
        for control in *controls {
            p.touch(control);
        }
        ok(&c.call(tool, args.clone()));
        let said = format!(
            "Claude moves {what} again, because it says you asked: \"{}\"",
            args["request"].as_str().unwrap()
        );
        let taken = stage(&mut c)["taken"].clone();
        let journal = p.journal();
        println!("T5 {tool}: {}", journal[n]["says"]);
        assert_eq!(
            (taken.as_array().unwrap().len(), journal.len()),
            (n + 1, n + 1),
            "one more of each"
        );
        for e in [&taken[n], &journal[n]] {
            assert_eq!(json!([e["says"], e["request"]]), json!([said, args["request"]]));
        }
        assert_eq!(
            json!([taken[n]["controls"], journal[n]["gave_back"]]),
            json!([controls, controls])
        );
        assert!(taken[n]["was"].is_null(), "what the person had is not for clients");
    }
}

/// ADR 1556 T7, T8.
#[test]
fn t8_an_entry_waits_for_the_person_and_one_command_gives_back_what_they_had() {
    let (p, mut c) = proj("t8");
    let id = |c: &mut Mcp, n: usize| stage(c)["taken"][n]["id"].to_string();
    p.touch("clock");
    p.touch("selection");
    let had = stage(&mut c)["selection"]["point"].clone();
    ok(&c.call("seek", json!({"to": {"snapshot": 0}, "request": "the start"})));
    ok(&c.call(
        "seek",
        json!({"window": "flow", "to": {"field": "p", "extreme": "max"}, "request": "the maximum"}),
    ));
    // no tool answers it, and more calls do not push it out
    for i in 0..5 {
        ok(&c.call("seek", json!({"to": {"snapshot": i}})));
    }
    assert_eq!(stage(&mut c)["taken"].as_array().unwrap().len(), 2);

    let (clock, selection) = (id(&mut c, 0), id(&mut c, 1));
    let r = p.hand(&["window-answer", &clock, "--back"]);
    assert_eq!(r["changed"], json!(["clock"]));
    let s = stage(&mut c);
    assert_eq!(
        json!([s["clock"]["mode"], s["clock"]["snapshot"]]),
        json!(["held", 2]),
        "where the person had it"
    );
    p.hand(&["window-answer", &selection, "--back"]);
    let s = stage(&mut c);
    assert_eq!(s["selection"]["point"], had);
    assert!(s["taken"].is_null());
    let r = c.call("seek", json!({"to": {"snapshot": 0}}));
    assert_eq!(r["structuredContent"]["error"]["code"], 1004, "{r}");
    // an entry is answered once
    let (code, e) = p.cli(&["window-answer", &clock, "--back"]);
    assert_eq!((code, &e["code"]), (1, &json!(1003)));
    // Follow Claude: where Claude had led to
    p.hand(&["window-control", "all", "--give"]);
    assert_eq!(stage(&mut c)["clock"]["snapshot"], 4);

    // the camera: the page knows where it was, so the engine says that it came back
    p.touch("camera");
    ok(&c.call(
        "take_control",
        json!({"control": "camera", "window": "flow", "request": "from the front"}),
    ));
    let n = id(&mut c, 0);
    p.hand(&["window-answer", &n, "--back"]);
    assert_eq!(stage(&mut c)["held"]["camera"]["flow"]["back"], true);
    // a control touched in the meantime stays as it is, and Seen changes nothing but the entry
    p.touch("clock");
    ok(&c.call("play", json!({"do": "live", "request": "the newest"})));
    p.hand(&["window-seek", "--to", "{\"snapshot\": 3}", "--by-hand"]);
    let n = id(&mut c, 0);
    assert_eq!(p.hand(&["window-answer", &n, "--back"])["changed"], json!([]));
    assert_eq!(stage(&mut c)["clock"]["snapshot"], 3);
    ok(&c.call("take_control", json!({"control": "clock", "request": "once more"})));
    let before = stage(&mut c);
    let n = id(&mut c, 0);
    p.hand(&["window-answer", &n, "--seen"]);
    let mut after = stage(&mut c);
    after["taken"] = before["taken"].clone();
    assert_eq!(after, before);
    for bad in [
        &["window-answer", "x", "--seen"][..],
        &["window-answer", "1", "--seen", "--back"],
    ] {
        assert_eq!(p.cli(bad).0, 2, "{bad:?}");
    }
}

/// ADR 1556 T10: a close would end the hold, and the window would come back with Claude's camera.
#[test]
fn t10_no_tool_closes_a_window_whose_camera_is_held() {
    let (p, mut c) = proj("t10");
    p.touch("camera");
    let before = p.files();
    let r = c.call("close_window", json!({"window": "flow"}));
    let e = &r["structuredContent"]["error"];
    assert_eq!(
        json!([e["code"], e["data"]["held_by"], e["data"]["control"]]),
        json!([1004, "person", "camera"]),
        "{r}"
    );
    assert_eq!(p.files(), before);
    // the other window, and the person's own close, go on
    ok(&c.call("close_window", json!({"window": "side"})));
    p.hand(&["window-close", "flow"]);
    assert_eq!(stage(&mut c)["held"], json!({}));
}
