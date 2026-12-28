//! F-1479 (ADR 1610): the answers of the design tools and the page of `export_view` say what became of the runs behind their
//! values. E1, E2, E4, E5 and E6 on studies and maps that a real runner evaluates, with runs of all six states; E3 on the page; E4 also
//! with a base case outside the project. It needs `rcfd` and `rcfd-runner` next to `rcfd-mcp`.

mod common;

use common::{ok, Mcp};
use rcfd_api::service::{Service, ServiceConfig};
use rcfd_tsstore::Reader;
use rcfd_workspace::view::page_quiet_violations;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const LINKS: &str = ".rcfd/evaluation_runs.jsonl";

struct Runner(PathBuf, PathBuf);

impl Drop for Runner {
    /// Ends what still runs, also when the test fails: a solver left behind holds `rcfd` for the next build.
    fn drop(&mut self) {
        let client = rcfd_runner::client::Client::new(&self.1, self.0.clone());
        let dirs = std::fs::read_dir(self.1.join("runs")).into_iter().flatten().flatten();
        let open: Vec<String> = dirs
            .map(|d| d.file_name().to_string_lossy().into_owned())
            .filter(|id| client.status(id).is_ok_and(|s| !s.state.is_terminal()))
            .collect();
        for id in &open {
            let _ = client.cancel(id);
        }
        for id in &open {
            let _ = client.wait(id, Duration::from_secs(30));
        }
        let _ = client.shutdown(Duration::from_secs(10));
    }
}

fn runner(dir: &Path) -> Runner {
    let exe = common::binaries().with_file_name(format!("rcfd-runner{}", std::env::consts::EXE_SUFFIX));
    Runner(exe, dir.to_path_buf())
}

/// The channel of ADR 1415, whose turbulence runs away at iteration 3 with `linear_upwind`. That scheme is warned of (SV309),
/// so it is a key here and this text is a template, as in `value_state_f1456.rs`.
fn channel(scheme: &str) -> String {
    format!(
        r#"[mesh]
generator = "box_2d"
nx = 160
ny = 64
lx = 20.0
ly = 1.0
[physics]
nu = 1e-4
rho = 1.0
[initial]
velocity = [1.0, 0.0, 0.0]
[boundaries.xmin]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
turbulence = "inlet"
turbulence_spec = "values"
k_value = 0.005
omega_value = 5.0
[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"
[boundaries.ymin]
velocity = "fixed"
turbulence = "wall"
[boundaries.ymax]
velocity = "fixed"
turbulence = "wall"
[solver]
algorithm = "simplec"
convection = "linear_upwind"
max_iterations = 5
tolerance_u = 1e-9
tolerance_p = 1e-9
[turbulence]
model = "k_omega_sst"
stop_on_runaway = false
convection = "{scheme}"
[reports.lid_drag]
type = "force"
patch = "ymin"
direction = [1.0, 0.0, 0.0]
component = "viscous"
[output]
store_interval = 10
"#
    )
}

/// The cavity that meets its targets.
fn meets() -> String {
    common::cavity(12, 2000).replace("1e-14", "1e-4")
}

/// The cavity as a flow in time that does not end by itself.
fn goes_on() -> String {
    common::cavity(32, 30)
        .replace("\"simplec\"", "\"piso\"")
        .replace("max_iterations = 30", "dt = 0.001\nend_time = 1000000.0")
        .replace("store_interval = 10", "store_interval = 500")
}

/// A server on the project `dir`, with the paths of its studies.
struct Tools {
    m: Mcp,
    dir: PathBuf,
}

impl Tools {
    fn new(dir: &Path) -> Tools {
        let mut m = Mcp::start(&["--project", &dir.display().to_string()]);
        m.request("initialize", json!({"protocolVersion": "2025-06-18"}));
        Tools {
            m,
            dir: dir.to_path_buf(),
        }
    }

    fn call(&mut self, tool: &str, args: Value) -> Value {
        ok(&self.m.call(tool, args))
    }

    fn path(&self, rel: &str) -> String {
        rel.split('/')
            .fold(self.dir.clone(), |d, p| d.join(p))
            .display()
            .to_string()
    }

    /// The study `name` over the viscosity, with two candidates.
    fn create(&mut self, name: &str, base: &str, lo_hi: [f64; 2], more: Value) {
        let mut a = json!({"dir": self.path(&format!("designs/{name}")), "base": self.path(base), "name": name,
            "parameters": [{"name": "nu", "lo": lo_hi[0], "hi": lo_hi[1], "path": "physics.nu"}],
            "objectives": [{"metric": "lid_drag", "sense": "min"}],
            "method": {"type": "factorial", "levels": [2]}, "chain": false, "workers": 1});
        for (k, v) in more.as_object().unwrap() {
            a[k] = v.clone();
        }
        self.call("design_create_study", a);
    }

    fn run_study(&mut self, name: &str) -> Value {
        let a = json!({"dir": self.path(&format!("designs/{name}")), "max_evaluations": 4, "design_ledger":
            {"file": self.path("designs/all.ledger.jsonl"), "param_units": {"nu": "m2/s"}, "metric_units": {"lid_drag": "N"}}});
        self.call("design_run_study", a)
    }

    fn records(&self, name: &str) -> Vec<Value> {
        let text = std::fs::read_to_string(self.path(&format!("designs/{name}/evaluations.jsonl"))).unwrap();
        text.lines().skip(1).map(|l| serde_json::from_str(l).unwrap()).collect()
    }

    /// The state that `run_status` gives, by run.
    fn state(&mut self, id: &str) -> Value {
        self.call("run_status", json!({"run": id}))["value_state"].clone()
    }
}

/// By study, parameter and condition: the run that has these as its tags.
fn tagged(dir: &Path) -> BTreeMap<(String, String, String), String> {
    let mut out = BTreeMap::new();
    for d in std::fs::read_dir(dir.join("runs")).unwrap().flatten() {
        let v: Value = serde_json::from_slice(&std::fs::read(d.path().join("run.json")).unwrap()).unwrap();
        let tag = |k: &str| v[k].as_str().map(String::from);
        if let (Some(s), Some(x), Some(c)) = (tag("study"), tag("variant"), tag("condition")) {
            let id = d.file_name().to_string_lossy().into_owned();
            assert!(out.insert((s, x, c), id).is_none(), "two runs with one tag");
        }
    }
    out
}

/// `v` without the two members of ADR 1610, and what the project adds to a study's call.
fn bare(mut v: Value) -> Value {
    let o = v.as_object_mut().unwrap();
    for k in [
        "value_runs",
        "value_states",
        "evaluator",
        "runs",
        "runs_total",
        "runs_adopted",
    ] {
        o.remove(k);
    }
    v
}

fn rows(v: &Value) -> Vec<Value> {
    v["value_runs"].as_array().cloned().unwrap_or_default()
}

fn wait_until(what: &str, mut done: impl FnMut() -> bool) {
    let t0 = Instant::now();
    while !done() {
        assert!(t0.elapsed() < Duration::from_secs(600), "{what}");
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn edit(file: &Path, change: impl Fn(&mut Value)) {
    let mut v: Value = serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
    change(&mut v);
    std::fs::write(file, v.to_string()).unwrap();
}

/// What the two tools of a ledger are asked.
fn of_ledger(t: &Tools, study: &str) -> (Value, Value) {
    let ledger = t.path("designs/all.ledger.jsonl");
    let metrics = json!([{"name": "lid_drag", "value": 1.0, "unit": "N"}]);
    (
        json!({"ledger": ledger, "study": study, "history": "nu"}),
        json!({"ledger": ledger, "metrics": metrics}),
    )
}

#[test]
fn e1_the_design_tools_say_what_became_of_each_run() {
    common::binaries();
    let dir = common::project("f1479");
    let put = |name: &str, text: String| std::fs::write(dir.join(format!("cases/{name}.toml")), text).unwrap();
    put("channel", channel("linear_upwind"));
    put("meets", meets());
    let _guard = runner(&dir);
    let mut t = Tools::new(&dir);
    let nu = [0.01, 0.02];
    let two = json!({"conditions": [{"label": "a"}, {"label": "b", "set": {"solver.max_iterations": 20}}]});
    // the second good study is spoiled below: one of its runs is said to be running, the other has lost its result
    let studies = [
        ("met", "cases/meets.toml", nu, json!({}), "own_rule_met"),
        ("limit", "cases/cavity.toml", nu, two, "own_rule_not_met"),
        (
            "steps",
            "cases/meets.toml",
            nu,
            json!({"max_steps": 5}),
            "stopped_early",
        ),
        ("away", "cases/channel.toml", [1.0e-4, 1.01e-4], json!({}), "ran_away"),
        ("spoiled", "cases/meets.toml", [0.03, 0.04], json!({}), ""),
    ];
    for (name, base, range, more, _) in &studies {
        t.create(name, base, *range, more.clone());
        let v = t.run_study(name);
        assert_eq!(v["evaluator"], "runner", "{v}");
    }
    let tags = tagged(&dir);
    assert_eq!(tags.len(), 12, "{tags:?}");
    let variant = |x: &Value| format!("nu={x}");
    // by run: the state expected of it
    let mut expected: BTreeMap<String, &str> = BTreeMap::new();
    for ((study, x, _), id) in &tags {
        let s = studies.iter().find(|s| *study == format!("designs/{}", s.0)).unwrap();
        let state = match s.4 {
            "" if *x == variant(&json!(0.03)) => {
                let set = |v: &mut Value| v["state"] = json!("running");
                edit(&dir.join("runs").join(id).join("status.json"), set);
                "running"
            }
            "" => {
                std::fs::remove_file(dir.join("runs").join(id).join("metrics.json")).unwrap();
                "not_known"
            }
            s => s,
        };
        expected.insert(id.clone(), state);
    }
    let kinds: BTreeSet<&str> = expected.values().copied().collect();
    assert_eq!(kinds.len(), 6, "{expected:?}");

    // a tier that is no run of the project has no row
    let ledger = t.path("designs/all.ledger.jsonl");
    let entry = json!({"ledger": ledger, "study": "met", "variant": "x", "evaluator": "rom", "evaluator_version": "1",
        "params": [{"name": "nu", "value": 0.01, "unit": "m2/s"}], "metrics": [{"name": "lid_drag", "value": 1.0, "unit": "N"}],
        "verdict": "ok", "fidelity": "reduced_order"});
    t.call("design_ledger_append", entry);

    // E5: the service that the tools answered with before
    let svc = Service::new(ServiceConfig {
        root: Some(dir.clone()),
        ..Default::default()
    });
    let (mut said, mut seen) = (0, BTreeSet::new());
    let mut wrong: Vec<String> = Vec::new();
    for (name, ..) in &studies {
        let folder = format!("designs/{name}");
        let at = t.path(&folder);
        let records = t.records(name);
        let run_of = |index: &Value, condition: &Value| {
            let r = records.iter().find(|r| r["index"] == *index).unwrap();
            let tag = (
                folder.clone(),
                variant(&r["params"]["nu"]),
                condition.as_str().unwrap().to_string(),
            );
            tags[&tag].clone()
        };
        let conditions = records[0]["conditions"].as_array().unwrap().len();
        let mut asked: Vec<(&str, &str, Value, Option<usize>)> = vec![
            (
                "design_run_study",
                "design.run_study",
                json!({"dir": at, "max_evaluations": 4}),
                None,
            ),
            ("design_list_study", "design.list_study", json!({"dir": at}), None),
            (
                "design_compare_variants",
                "design.compare",
                json!({"dir": at, "indices": [1, 0]}),
                Some(2),
            ),
        ];
        for r in &records {
            let i = &r["index"];
            asked.push((
                "design_evaluate",
                "design.evaluate",
                json!({"dir": at, "params": r["params"]}),
                Some(1),
            ));
            asked.push((
                "design_get_metrics",
                "design.get_metrics",
                json!({"dir": at, "index": i}),
                Some(1),
            ));
        }
        for (tool, method, args, count) in asked {
            let v = t.call(tool, args.clone());
            assert_eq!(bare(v.clone()), svc.call(method, &args).unwrap(), "E5 {tool} of {name}");
            let n = count.unwrap_or(usize::from(!v["best"].is_null()));
            assert_eq!(rows(&v).len(), n * conditions, "E1 {tool} of {name}: {v}");
            for row in rows(&v) {
                said += 1;
                let id = run_of(&row["index"], &row["condition"]);
                seen.insert((tool, expected[&id]));
                if row["run"] != json!(id) || row["state"] != expected[&id] {
                    wrong.push(format!("{tool} of {name}: {row} for {id}, {}", expected[&id]));
                }
                assert_eq!(v["value_states"][&id], t.state(&id), "E2 {tool} of {name}");
            }
        }
        // the ledger: its entries by the order of records and conditions
        let (mut query, mut check) = of_ledger(&t, name);
        if records.iter().all(|r| r["conditions"][0]["ok"] == true) {
            query["best"] = json!({"metric": "lid_drag", "sense": "min"});
            query["evaluator"] = json!("rcfd.case");
        }
        let v = t.call("design_ledger_query", query.clone());
        assert_eq!(
            bare(v.clone()),
            svc.call("design.ledger_query", &query).unwrap(),
            "E5 {name}"
        );
        assert_eq!(rows(&v).len(), 2 * conditions, "E1 the ledger of {name}: {v}");
        for row in rows(&v) {
            said += 1;
            let e = v["entries"]
                .as_array()
                .unwrap()
                .iter()
                .find(|e| e["index"] == row["index"])
                .unwrap();
            let id = run_of(&e["provenance"]["store_index"], &row["condition"]);
            seen.insert(("design_ledger_query", expected[&id]));
            check["index"] = row["index"].clone();
            let c = t.call("design_ledger_rerun_check", check.clone());
            assert_eq!(
                bare(c.clone()),
                svc.call("design.ledger_rerun_check", &check).unwrap(),
                "E5 {name}"
            );
            seen.insert(("design_ledger_rerun_check", expected[&id]));
            for (tool, row) in [("query", &row), ("rerun_check", &c["value_runs"][0])] {
                if row["run"] != json!(id) || row["state"] != expected[&id] {
                    wrong.push(format!(
                        "the ledger's {tool} of {name}: {row} for {id}, {}",
                        expected[&id]
                    ));
                }
            }
        }
    }
    println!("E1: {said} rows, {} wrong; {seen:?}", wrong.len());
    assert!(wrong.is_empty(), "{wrong:#?}");
    for tool in [
        "design_evaluate",
        "design_get_metrics",
        "design_compare_variants",
        "design_ledger_query",
        "design_ledger_rerun_check",
    ] {
        assert_eq!(seen.iter().filter(|s| s.0 == tool).count(), 6, "{tool}: {seen:?}");
    }
    // the whole ledger has more than five runs: the rows alone
    let v = t.call("design_ledger_query", json!({"ledger": ledger}));
    assert_eq!((rows(&v).len(), v.get("value_states")), (12, None), "{v}");

    // E4: a value given by the caller, for a candidate that no run evaluated
    let at = t.path("designs/met");
    let mut given = json!({"dir": at, "params": {"nu": 0.015}, "metrics": {"lid_drag": 1.0}});
    let v = t.call("design_record", given.clone());
    assert!(v.get("value_runs").is_none(), "{v}");
    given.as_object_mut().unwrap().remove("metrics");
    let nothing = |v: &Value, n: usize| {
        assert_eq!(rows(v).len(), n, "{v}");
        for r in rows(v) {
            assert_eq!((&r["state"], &r["run"]), (&json!("not_known"), &Value::Null), "{v}");
        }
        assert!(v.get("value_states").is_none(), "{v}");
    };
    nothing(&t.call("design_get_metrics", given), 1);
    // a line of the links cut in the middle: its evaluation alone is not known
    let file = dir.join(LINKS);
    let text = std::fs::read_to_string(&file).unwrap();
    let cut: Vec<String> = text
        .lines()
        .enumerate()
        .map(|(i, l)| {
            if i == 0 {
                l[..l.len() / 2].to_string()
            } else {
                l.to_string()
            }
        })
        .collect();
    std::fs::write(&file, cut.join("\n") + "\n").unwrap();
    let first = tags[&("designs/met".to_string(), variant(&json!(0.01)), "base".to_string())].clone();
    assert!(text.lines().next().unwrap().contains(&first), "{text}");
    let v = t.call("design_compare_variants", json!({"dir": at, "indices": [0, 1]}));
    let states: Vec<Value> = rows(&v).iter().map(|r| r["state"].clone()).collect();
    assert_eq!(states, ["not_known", "own_rule_met"], "{v}");
    // a store of before: no links at all
    std::fs::remove_file(&file).unwrap();
    for (name, ..) in &studies {
        let v = t.call(
            "design_compare_variants",
            json!({"dir": t.path(&format!("designs/{name}")), "indices": [0, 1]}),
        );
        nothing(&v, if *name == "limit" { 4 } else { 2 });
    }
    nothing(&t.call("design_ledger_query", json!({"ledger": ledger})), 12);
}

/// The run of each point, from what the call says it made: of two runs of one point the later.
fn made(v: &Value) -> BTreeMap<u64, String> {
    let runs = v["runs"].as_array().unwrap().iter();
    runs.map(|r| (r["point"].as_u64().unwrap(), r["run"].as_str().unwrap().to_string()))
        .collect()
}

#[test]
fn e1_e6_a_map_says_what_became_of_each_run() {
    common::binaries();
    let dir = common::project("f1479-map");
    let put = |name: &str, text: String| std::fs::write(dir.join(format!("cases/{name}.toml")), text).unwrap();
    put("channel", channel("linear_upwind"));
    put("meets", meets());
    let _guard = runner(&dir);
    let mut t = Tools::new(&dir);
    let mut before: BTreeSet<String> = BTreeSet::new();
    let out = t.path("designs/map");
    for (base, max_steps, nus, state) in [
        ("cases/cavity.toml", None, [0.01, 0.02], "own_rule_not_met"),
        ("cases/meets.toml", None, [0.01, 0.02], "own_rule_met"),
        ("cases/meets.toml", Some(5), [0.01, 0.02], "stopped_early"),
        ("cases/channel.toml", None, [1.0e-4, 1.01e-4], "ran_away"),
        // E6: the first map once more: the same results in the same folder, from new runs
        ("cases/cavity.toml", None, [0.01, 0.02], "own_rule_not_met"),
    ] {
        let mut a = json!({"base": t.path(base), "out_dir": out,
            "points": [{"physics.nu": nus[0]}, {"physics.nu": nus[1]}]});
        if let Some(m) = max_steps {
            a["max_steps"] = json!(m);
        }
        let v = t.call("design_run_operating_map", a.clone());
        assert_eq!(
            (&v["evaluator"], &v["cached"]),
            (&json!("runner"), &json!(false)),
            "{v}"
        );
        let runs = made(&v);
        assert!(runs.values().all(|r| before.insert(r.clone())), "E6: an old run in {v}");
        // the same call again reads the table
        let again = t.call("design_run_operating_map", a);
        assert_eq!(again["cached"], true, "{again}");
        let table = t.call("design_get_metrics", json!({"map_dir": out}));
        let stored: Value = serde_json::from_slice(&std::fs::read(dir.join("designs/map/map.json")).unwrap()).unwrap();
        assert_eq!(bare(table.clone()), stored, "E5");
        for v in [&v, &again, &table] {
            assert_eq!(v["points"], stored["points"], "E5");
            assert_eq!(rows(v).len(), 2, "{v}");
            for r in rows(v) {
                let id = &runs[&r["point"].as_u64().unwrap()];
                assert_eq!((&r["run"], &r["state"]), (&json!(id), &json!(state)), "E1 {base}: {v}");
                assert_eq!(v["value_states"][id], t.state(id), "E2");
            }
        }
    }
}

#[test]
fn e4_an_evaluation_in_the_server_has_no_run() {
    let dir = common::project("f1479-outside");
    let outer = dir.parent().unwrap().to_path_buf();
    std::fs::write(outer.join("base.toml"), common::cavity(8, 20)).unwrap();
    let mut m = Mcp::start(&[
        "--project",
        &dir.display().to_string(),
        "--root",
        &outer.display().to_string(),
    ]);
    m.request("initialize", json!({"protocolVersion": "2025-06-18"}));
    let mut t = Tools { m, dir: outer };
    t.create("s", "base.toml", [0.01, 0.02], json!({"dir": t.path("proj/designs/s")}));
    let at = t.path("proj/designs/s");
    let v = t.call("design_evaluate", json!({"dir": at, "params": {"nu": 0.01}}));
    assert_eq!(v["evaluator"], "process", "{v}");
    let v = t.call("design_get_metrics", json!({"dir": at, "index": 0}));
    let row = json!([{"index": 0, "condition": "base", "run": null, "state": "not_known"}]);
    assert_eq!((&v["value_runs"], v.get("value_states")), (&row, None), "{v}");
}

fn unescape(s: &str) -> String {
    s.replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

/// By run: the text between the end of the tag that has the attribute `name` and the next tag, and the tag.
fn marked(panel: &str, name: &str) -> BTreeMap<String, (String, String)> {
    let key = format!(" {name}=\"");
    let parts = panel.split(&key).skip(1);
    parts
        .map(|p| {
            let (id, rest) = p.split_once('"').unwrap();
            let (tag, rest) = rest.split_once('>').unwrap();
            (
                id.to_string(),
                (unescape(rest.split('<').next().unwrap()), tag.to_string()),
            )
        })
        .collect()
}

#[test]
fn e3_the_exported_page_says_what_became_of_each_run() {
    common::binaries();
    let dir = common::project("f1479-page");
    let put = |name: &str, text: String| std::fs::write(dir.join(format!("cases/{name}.toml")), text).unwrap();
    put("channel", channel("linear_upwind"));
    put("meets", meets());
    put("goes_on", goes_on());
    let guard = runner(&dir);
    let start = |case: &str, more: &[&str]| {
        let mut c = Command::new(&guard.0);
        c.args(["start", case, "--no-runner"])
            .args(more)
            .arg("--project")
            .arg(&dir);
        let out = c.current_dir(&dir).output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8(out.stdout).unwrap().trim().to_string()
    };
    let runs = [
        ("own_rule_met", start("cases/meets.toml", &[])),
        ("own_rule_not_met", start("cases/cavity.toml", &[])),
        ("stopped_early", start("cases/cavity.toml", &["--max-steps", "10"])),
        ("ran_away", start("cases/channel.toml", &[])),
        (
            "not_known",
            start("cases/cavity.toml", &["--set", "solver.max_iterations=20"]),
        ),
        ("running", start("cases/goes_on.toml", &[])),
    ];
    let mut c = Command::new(&guard.0);
    c.args(["ensure", "--quiet", "--project"]).arg(&dir);
    let c = c.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    assert!(c.status().unwrap().success());
    let state = |id: &str| -> String {
        let s = std::fs::read_to_string(dir.join("runs").join(id).join("status.json")).unwrap_or_default();
        let v: Value = serde_json::from_str(&s).unwrap_or(Value::Null);
        v["state"].as_str().unwrap_or_default().to_string()
    };
    let snapshots =
        |id: &str| Reader::open(&dir.join("runs").join(id).join("fields")).map_or(0, |r| r.snapshots().len());
    for (name, id) in &runs {
        match *name {
            "running" => wait_until(name, || snapshots(id) > 0),
            _ => wait_until(name, || state(id) == "finished"),
        }
    }
    std::fs::remove_file(dir.join("runs").join(&runs[4].1).join("metrics.json")).unwrap();
    let mut t = Tools::new(&dir);
    let export = |t: &mut Tools, panels: Value| -> Vec<String> {
        let view = json!({"version": 1, "panels": panels});
        let v = t.call("export_view", json!({"view": view, "out": "exports/page.html"}));
        assert!(v.get("value_state").is_none(), "{v}");
        let page = std::fs::read_to_string(dir.join("exports/page.html")).unwrap();
        assert_eq!(page_quiet_violations(&page), Vec::<String>::new());
        let parts = page.split("<div class=\"cv-panel\"").skip(1);
        parts.map(String::from).collect()
    };
    let mut wrong = Vec::new();
    let mut look = |panel: &str, what: &str, state: &str, id: &str| -> Value {
        let line = marked(panel, "data-worth-run").remove(id);
        let shown = line
            .as_ref()
            .is_some_and(|l| l.1.contains(&format!("data-value-state=\"{state}\"")));
        let folded = panel.find("<details").unwrap();
        let record = marked(panel, "data-value-record").remove(id);
        let record: Value = record.map_or(Value::Null, |r| serde_json::from_str(&r.0).unwrap());
        if (state == "own_rule_met") != line.is_none()
            || (line.is_some() && (!shown || panel.find("data-worth-run").unwrap() > folded))
            || record["state"] != state
        {
            wrong.push(format!("{what} of the run that is {state}: {line:?}, {record}"));
        }
        record
    };
    let (mut fields, mut said) = (0, 0);
    for (state, id) in &runs {
        let mut panels = vec![
            json!({"kind": "run", "run": id}),
            json!({"kind": "plot", "run": id}),
            json!({"kind": "monitor", "run": id, "monitor": "lid_drag"}),
        ];
        if snapshots(id) > 0 {
            fields += 1;
            panels.push(json!({"kind": "field", "run": id, "field": "p"}));
            panels.push(json!({"kind": "picture", "run": id, "field": "p", "picture": "streamlines", "seeds": 3}));
        }
        let page = export(&mut t, json!(panels));
        assert_eq!(page.len(), panels.len());
        for (html, p) in page.iter().zip(&panels) {
            said += 1;
            let what = p["kind"].as_str().unwrap();
            let mut record = look(html, what, state, id);
            if *state != "running" {
                let drift = record.as_object_mut().unwrap().remove("field_drift");
                assert_eq!(drift.is_some(), p.get("field").is_some(), "{what} of {id}");
                assert_eq!(record, t.state(id), "E3 {what} of {id}: the record of the tools");
            }
        }
    }
    assert!(fields >= 5, "{fields} runs with stored fields");
    // a table names the case and the step before the state
    let ids: Vec<&String> = runs.iter().map(|r| &r.1).collect();
    let page = export(
        &mut t,
        json!([{"kind": "table", "runs": ids}, {"kind": "case", "case": "cases/cavity.toml"}]),
    );
    for (state, id) in &runs {
        said += 1;
        look(&page[0], "table", state, id);
    }
    let lines = marked(&page[0], "data-worth-run");
    assert_eq!(lines[&runs[2].1].0, "cavity, step 10: stopped early", "{lines:?}");
    assert!(!page[1].contains("data-value-record"), "a panel without a run");
    println!("E3: {said} panels and rows, {} wrong", wrong.len());
    assert!(wrong.is_empty(), "{wrong:#?}");
}
