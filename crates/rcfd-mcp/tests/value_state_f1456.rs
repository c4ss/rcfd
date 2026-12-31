//! F-1456 (ADR 1595): every tool answer that carries a value of a run says what became of the run. V1 to V4 and V6 on
//! thirteen runs of a real runner, two of each bad state; V5: a tool that is in no list fails; V8: the size of the answers.
//! It needs `rcfd` and `rcfd-runner` next to `rcfd-mcp`.

mod common;
mod project_golden;

use common::{ok, result_bytes, Mcp};
use rcfd_tsstore::Reader;
use rcfd_workspace::{Answer, Workspace};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// The tools that return a value of a run of the project (D4).
const SAY: [&str; 13] = [
    "run_status",
    "wait_run",
    "read_residuals",
    "field_summary",
    "render_field",
    "derive_picture",
    "sample_field",
    "list_runs",
    "compare_runs",
    "read_metrics",
    "list_windows",
    "place_probe",
    "seek",
];

/// The tools that `value_state_study_f1479.rs` checks (ADR 1610).
const STUDIES_AND_PAGE: [&str; 9] = [
    "design_run_operating_map",
    "design_run_study",
    "design_evaluate",
    "design_get_metrics",
    "design_compare_variants",
    "design_list_study",
    "design_ledger_query",
    "design_ledger_rerun_check",
    "export_view",
];

/// The other tools, by the reason why they say nothing of a run's worth.
const QUIET: [(&str, &[&str]); 4] = [
    (
        "carries no value of a run",
        &[
            "project_info",
            "list_changes",
            "read_feed",
            "edit_case",
            "write_note",
            "start_run",
            "pause_run",
            "resume_run",
            "cancel_run",
            "show_view",
            "read_view",
            "hash_project_file",
            "new_case",
            "check_case_mesh",
            "preview_mesh",
            "import_mesh",
            "build_mesh",
            "list_features",
            "list_meshes",
            "inspect_mesh",
            "define_region",
            "runner_config",
            "set_runner_config",
            "case_facts",
            "validate_case",
            "refine_case_mesh",
            "set_feature",
            "migrate_case",
            "list_sites",
            "open_window",
            "change_scene",
            "close_window",
            "play",
            "take_control",
            "list_trash",
            "trash_run",
            "trash_results",
            "trash_case",
            "restore_trash",
            "empty_trash",
            "list_cases",
            "check_case_headless",
            "solid_check",
        ],
    ),
    ("a raw file", &["read_project_file"]),
    (
        "a run that is no run of a project",
        &["read_status_stream", "solid_run"],
    ),
    (
        "a study without a value of a run: its definition, what the caller said, a file, or the reduced-order model",
        &[
            "design_create_study",
            "design_create_variant",
            "design_record",
            "design_propose",
            "design_ledger_append",
            "design_ledger_export",
            "design_uq",
            "design_sobol",
        ],
    ),
];

/// The tools of `live` that are in no list.
fn unlisted(live: &BTreeSet<String>) -> Vec<String> {
    let known: BTreeSet<&str> = SAY
        .into_iter()
        .chain(STUDIES_AND_PAGE)
        .chain(QUIET.iter().flat_map(|q| q.1.iter().copied()))
        .chain(project_golden::HIDDEN)
        .collect();
    live.iter().filter(|t| !known.contains(t.as_str())).cloned().collect()
}

#[test]
fn v5_a_tool_that_is_in_no_list_fails() {
    let dir = common::project("f1456-tools");
    let mut c = Mcp::start(&["--project", &dir.display().to_string()]);
    let r = c.request("tools/list", json!({}));
    let live = r["result"]["tools"].as_array().unwrap().iter();
    let mut live: BTreeSet<String> = live.map(|t| t["name"].as_str().unwrap().to_string()).collect();
    assert!(live.len() > 60, "{live:?}");
    assert_eq!(
        unlisted(&live),
        Vec::<String>::new(),
        "put each into SAY, with its answer checked below, or into QUIET with the reason"
    );
    for t in SAY.into_iter().chain(STUDIES_AND_PAGE) {
        assert!(live.contains(t), "{t} is no tool");
    }
    live.insert("read_a_new_value".into());
    assert_eq!(unlisted(&live), ["read_a_new_value"], "the negative control");
}

struct Runner(PathBuf, PathBuf);

impl Drop for Runner {
    /// `shutdown` leaves the solvers running, so a test that fails before its cancels would leave R1 and R2 behind, and
    /// they hold `rcfd` for the next build. No assertion here: it would end a test that already unwinds.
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

impl Runner {
    fn start(&self, case: &str, more: &[&str]) -> String {
        let mut c = Command::new(&self.0);
        c.args(["start", case, "--no-runner"]).args(more);
        let out = c.arg("--project").arg(&self.1).current_dir(&self.1).output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8(out.stdout).unwrap().trim().to_string()
    }

    fn ensure(&self) {
        let mut c = Command::new(&self.0);
        c.args(["ensure", "--quiet", "--project"]).arg(&self.1);
        let s = c.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        assert!(s.status().unwrap().success());
    }
}

/// The channel of ADR 1415, whose turbulence runs away at iteration 3 with `linear_upwind`. That scheme is warned of (SV309),
/// so it is a key here and this text is a template, as in `turbulence_runaway_said_f1340.rs`.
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
convection = "{scheme}"
[output]
store_interval = 10
"#
    )
}

/// The cavity as a flow in time.
fn in_time(n: usize, dt: &str, end: &str, every: &str) -> String {
    common::cavity(n, 30)
        .replace("\"simplec\"", "\"piso\"")
        .replace("max_iterations = 30", &format!("dt = {dt}\nend_time = {end}"))
        .replace("store_interval = 10", &format!("store_interval = {every}"))
}

fn lines(p: &Path) -> Vec<Value> {
    let text = std::fs::read_to_string(p).unwrap();
    text.lines().map(|l| serde_json::from_str(l).unwrap()).collect()
}

/// `v` without the records.
fn bare(mut v: Value) -> Value {
    let o = v.as_object_mut().unwrap();
    o.remove("value_state");
    o.remove("value_states");
    for r in o.get_mut("runs").and_then(Value::as_array_mut).into_iter().flatten() {
        r.as_object_mut().unwrap().remove("value_state");
    }
    v
}

fn near(a: &Value, b: f64, what: &str) {
    let a = a.as_f64().unwrap_or_else(|| panic!("{what}: {a}"));
    assert!((a - b).abs() <= 1e-12 * b.abs(), "{what}: {a} and {b}");
}

fn wait_until(what: &str, mut done: impl FnMut() -> bool) {
    let t0 = Instant::now();
    while !done() {
        assert!(t0.elapsed() < Duration::from_secs(600), "{what}");
        std::thread::sleep(Duration::from_millis(100));
    }
}

#[test]
fn v1_every_tool_says_what_became_of_each_run() {
    common::binaries();
    let dir = common::project("f1456");
    let put = |name: &str, text: String| std::fs::write(dir.join(format!("cases/{name}.toml")), text).unwrap();
    let annulus = include_str!("../../rcfd-api/tests/turbulence_runaway_said_f1340/annulus.in");
    put("channel", channel("linear_upwind"));
    put(
        "annulus",
        annulus.replace("@SCHEME@", "linear_upwind") + "[output]\nstore_interval = 10\n",
    );
    put("ends", in_time(12, "0.01", "0.5", "10"));
    put("goes_on", in_time(32, "0.001", "1000000.0", "500"));
    let exe = Path::new(env!("CARGO_BIN_EXE_rcfd-mcp"))
        .with_file_name(format!("rcfd-runner{}", std::env::consts::EXE_SUFFIX));
    let runner = Runner(exe, dir.clone());
    let met = [
        "--set",
        "solver.max_iterations=2000",
        "--set",
        "solver.tolerance_u=1e-4",
        "--set",
        "solver.tolerance_p=1e-4",
    ];
    let finer = [&met[..], &["--set", "mesh.nx=24", "--set", "mesh.ny=24"]].concat();
    let cavity = "cases/cavity.toml";
    let mut runs: Vec<(&str, String, &str)> = vec![
        ("S2", runner.start(cavity, &["--max-steps", "10"]), "stopped_early"),
        ("N1", runner.start(cavity, &[]), "own_rule_not_met"),
        (
            "N2",
            runner.start(cavity, &["--set", "solver.max_iterations=20"]),
            "own_rule_not_met",
        ),
        ("A1", runner.start("cases/channel.toml", &[]), "ran_away"),
        ("A2", runner.start("cases/annulus.toml", &[]), "ran_away"),
        ("K1", runner.start(cavity, &[]), "not_known"),
        ("K2", runner.start(cavity, &[]), "not_known"),
        ("M1", runner.start(cavity, &met), "own_rule_met"),
        ("M2", runner.start("cases/ends.toml", &[]), "own_rule_met"),
        ("F1", runner.start(cavity, &finer), "own_rule_met"),
    ];
    runner.ensure();
    let folder = dir.display().to_string();
    let mut studio = Mcp::start(&["--project", &folder, "--client", "studio", "--read-only", "--canvas"]);
    studio.request("tools/list", json!({}));
    let mut c = Mcp::start(&["--project", &folder]);
    let state = |id: &str| -> String {
        let s = std::fs::read_to_string(dir.join("runs").join(id).join("status.json")).unwrap_or_default();
        let v: Value = serde_json::from_str(&s).unwrap_or(Value::Null);
        v["state"].as_str().unwrap_or_default().to_string()
    };
    for (name, id, _) in &runs {
        wait_until(name, || ["finished", "failed"].contains(&state(id).as_str()));
    }
    // the runs that go on until they are told otherwise
    let stored =
        |id: &str| Reader::open(&dir.join("runs").join(id).join("fields")).is_ok_and(|r| r.snapshots().len() > 1);
    for (name, tool, then, says) in [
        ("S1", "cancel_run", "cancelled", "stopped_early"),
        ("R2", "pause_run", "paused", "running"),
        ("R1", "", "running", "running"),
    ] {
        let id = runner.start("cases/goes_on.toml", &[]);
        runner.ensure();
        wait_until(name, || stored(&id));
        if !tool.is_empty() {
            ok(&c.call(tool, json!({ "run": id })));
        }
        wait_until(name, || state(&id) == then);
        runs.push((name, id, says));
    }
    let id_of = |n: &str| runs.iter().find(|r| r.0 == n).unwrap().1.clone();
    let at = |n: &str| dir.join("runs").join(id_of(n));
    std::fs::remove_file(at("K1").join("metrics.json")).unwrap();
    std::fs::write(at("K2").join("status.json"), "{ not JSON").unwrap();

    // one window with every run that has stored fields, and a probe on each
    let with_fields: Vec<&(&str, String, &str)> = runs.iter().filter(|r| stored(&r.1)).collect();
    println!("stored: {:?}", with_fields.iter().map(|r| r.0).collect::<Vec<_>>());
    let without: Vec<&str> = runs.iter().filter(|r| !stored(&r.1)).map(|r| r.0).collect();
    let objects: serde_json::Map<String, Value> = with_fields
        .iter()
        .map(|r| (r.0.to_string(), json!({"run": r.1, "show": "surface", "field": "p"})))
        .collect();
    ok(&c.call(
        "open_window",
        json!({"window": "all", "scene": {"version": 1, "objects": objects}}),
    ));

    let mut said = 0;
    let mut wrong = Vec::new();
    let mut look = |tool: &str, run: &(&str, String, &str), record: &Value| {
        said += 1;
        if record["state"] != run.2 {
            wrong.push(format!("{tool} of {}: {record}", run.0));
        }
    };
    let list = ok(&c.call("list_runs", json!({"limit": 100})));
    for run in &runs {
        let (name, id, _) = run;
        let record = |v: &Value| v["value_state"].clone();
        if *name != "K2" {
            look(
                "run_status",
                run,
                &record(&ok(&c.call("run_status", json!({"run": id})))),
            );
            let w = ok(&c.call("wait_run", json!({"run": id, "timeout_s": 0.0})));
            look("wait_run", run, &record(&w));
            let rows = list["runs"].as_array().unwrap();
            look(
                "list_runs",
                run,
                &record(rows.iter().find(|r| r["id"] == **id).unwrap()),
            );
            let two = ok(&c.call("compare_runs", json!({"runs": [id, id_of("M1")]})));
            look("compare_runs", run, &record(&two["runs"][0]));
        }
        let r = ok(&c.call("read_residuals", json!({"run": id, "max_points": 20})));
        look("read_residuals", run, &record(&r));
        let m = ok(&c.call("read_metrics", json!({"runs": [id]})));
        look("read_metrics", run, &m["value_states"][id]);
        if without.contains(name) {
            continue;
        }
        let of_field = json!({"run": id, "field": "p"});
        look(
            "field_summary",
            run,
            &record(&ok(&c.call("field_summary", of_field.clone()))),
        );
        look("render_field", run, &record(&ok(&c.call("render_field", of_field))));
        let mut r = Reader::open(&dir.join("runs").join(id).join("fields")).unwrap();
        let last = r.snapshots().len() - 1;
        let q = r.mesh_at(last).unwrap().cell_centres()[0];
        let cut = json!({"run": id, "kind": "slice", "field": "p", "axis": "z", "at": q[2]});
        look("derive_picture", run, &record(&ok(&c.call("derive_picture", cut))));
        let points = json!({"run": id, "field": "p", "points": [q]});
        look("sample_field", run, &record(&ok(&c.call("sample_field", points))));
        let probe = json!({"window": "all", "probe": name.to_lowercase(), "field": "p", "at": q, "run": id});
        let placed = ok(&c.call("place_probe", probe));
        look("place_probe", run, &placed["value_states"][id]);
        let moved = ok(&c.call("seek", json!({"to": {"event": "last"}, "run": id})));
        look("seek", run, &moved["value_states"][id]);
    }
    let windows = ok(&c.call("list_windows", json!({})));
    let probes = ok(&c.call("sample_field", json!({"window": "all"})));
    for run in &with_fields {
        look("list_windows", run, &windows["value_states"][&run.1]);
        look("sample_field of a window", run, &probes["value_states"][&run.1]);
    }
    println!("V1: {said} answers about {} runs, {} wrong", runs.len(), wrong.len());
    assert!(wrong.is_empty(), "{wrong:#?}");
    // six answers for each run, four fewer for the one whose status does not read, and eight more with stored fields
    assert_eq!(said, 6 * runs.len() - 4 + 8 * with_fields.len());
    assert!(with_fields.len() >= 11, "without fields: {without:?}");

    // V4: the command line has the record of the tool
    let rcfd = common::binaries().with_file_name(format!("rcfd{}", std::env::consts::EXE_SUFFIX));
    for (name, id, _) in runs.iter().filter(|r| !["K2", "R1"].contains(&r.0)) {
        let o = Command::new(&rcfd)
            .args(["project", "run-state", &folder, id])
            .output()
            .unwrap();
        let v: Value = serde_json::from_slice(&o.stdout).unwrap_or_else(|e| panic!("{name}: {e}: {o:?}"));
        let tool = ok(&c.call("run_status", json!({"run": id})));
        assert_eq!(v, json!({"run": id, "value_state": tool["value_state"]}), "{name}");
    }

    // V2: the numbers, from the files of the run
    for (name, target) in [
        ("N1", Some(1e-14)),
        ("N2", Some(1e-14)),
        ("M1", Some(1e-4)),
        ("M2", None),
    ] {
        let v = ok(&c.call("field_summary", json!({"run": id_of(name), "field": "p"})))["value_state"].clone();
        let rows = lines(&at(name).join("residuals.jsonl"));
        let last = rows.last().unwrap();
        let (u, p) = (&last["residuals"]["u"], &last["residuals"]["p"]);
        let worst = u.as_f64().unwrap().max(p.as_f64().unwrap());
        near(&v["residual"]["value"], worst, name);
        match target {
            None => assert_eq!(v["residual"]["target"], Value::Null, "{name}: {v}"),
            Some(t) => {
                assert_eq!(v["residual"]["target"], json!(t), "{name}: {v}");
                near(&v["residual"]["times_target"], worst / t, name);
                assert_eq!(worst <= t, name == "M1", "{name}: {worst}");
            }
        }
        let step = |r: &Value| r["step"].as_u64().unwrap();
        let (first, end) = (step(&rows[0]), step(last));
        let since = end - (end - first) / 5;
        let part: Vec<f64> = rows
            .iter()
            .filter(|r| step(r) >= since)
            .map(|r| r["monitors"]["lid_drag"].as_f64().unwrap())
            .collect();
        let (lo, hi) = part
            .iter()
            .fold((f64::MAX, f64::MIN), |m, x| (m.0.min(*x), m.1.max(*x)));
        println!("{name}: {} steps from {since} to {end}, {v}", part.len());
        if part.len() < 5 {
            assert_eq!(v["drift"], Value::Null, "{name}");
        } else {
            assert_eq!(
                (&v["drift"]["report"], &v["drift"]["since_step"], &v["drift"]["to_step"]),
                (&json!("lid_drag"), &json!(since), &json!(end)),
                "{name}"
            );
            near(&v["drift"]["range"], hi - lo, name);
            near(&v["drift"]["relative"], (hi - lo) / lo.abs().max(hi.abs()), name);
        }
        let mut r = Reader::open(&at(name).join("fields")).unwrap();
        let steps: Vec<u64> = r.snapshots().iter().map(|s| s.step).collect();
        let shown = steps.len() - 1;
        let shown_since = steps[shown] - (steps[shown] - first) / 5;
        match (0..shown).rev().find(|&i| steps[i] <= shown_since) {
            None => assert_eq!(v["field_drift"], Value::Null, "{name}: {steps:?}"),
            Some(i) => {
                let (a, b) = (r.read_field(i, "p").unwrap(), r.read_field(shown, "p").unwrap());
                let change = a.iter().zip(&b).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
                assert_eq!(v["field_drift"]["since_step"], json!(steps[i]), "{name}: {v}");
                near(&v["field_drift"]["change"], change, name);
            }
        }
    }

    // V3: the finer mesh
    let mut finer_of =
        |n: &str| ok(&c.call("run_status", json!({"run": id_of(n)})))["value_state"]["finer_mesh"].clone();
    assert_eq!(
        finer_of("M1"),
        json!({"exists": true, "run": id_of("F1"), "cells": 576, "state": "own_rule_met"})
    );
    assert_eq!(finer_of("F1"), json!({"exists": false}));
    assert_eq!(finer_of("N1"), json!({"exists": false}));

    // V6: without the records each answer is what it was
    for n in ["R1", "R2"] {
        ok(&c.call("cancel_run", json!({"run": id_of(n)})));
        wait_until(n, || state(&id_of(n)) == "cancelled");
    }
    let ws = Workspace::open(&dir).unwrap();
    let mut compared = 0;
    for (name, id, _) in runs.iter().filter(|r| r.0 != "K2") {
        let mut asked = vec![
            ("run_status", json!({"run": id})),
            ("read_residuals", json!({"run": id})),
            ("read_metrics", json!({"runs": [id, id_of("M1")]})),
            ("compare_runs", json!({"runs": [id, id_of("M1"), id_of("N1")]})),
            ("list_runs", json!({})),
            ("list_windows", json!({})),
            ("sample_field", json!({"window": "all", "history": true})),
        ];
        if !without.contains(name) {
            let mut r = Reader::open(&dir.join("runs").join(id).join("fields")).unwrap();
            let last = r.snapshots().len() - 1;
            let q = r.mesh_at(last).unwrap().cell_centres()[0];
            asked.extend([
                ("field_summary", json!({"run": id, "field": "p"})),
                ("render_field", json!({"run": id, "field": "p"})),
                (
                    "derive_picture",
                    json!({"run": id, "kind": "slice", "field": "p", "axis": "z", "at": q[2]}),
                ),
                ("sample_field", json!({"run": id, "field": "p", "points": [q]})),
            ]);
        }
        for (tool, args) in asked {
            if tool == "derive_picture" {
                // a picture made a moment ago says `reused` from its second reading on
                c.call(tool, args.clone());
            }
            let answer = c.call(tool, args.clone());
            let before = match ws.unmarked(tool, &args).unwrap() {
                Ok(Answer::Value(v)) => v,
                Ok(Answer::Image { png_base64, meta }) => {
                    assert_eq!(answer["content"][0]["data"], json!(png_base64), "{tool} of {name}");
                    meta
                }
                Err(e) => panic!("{tool} of {name}: {}", e.message),
            };
            let now = bare(ok(&answer));
            assert_eq!(now.to_string(), before.to_string(), "{tool} of {name}");
            assert!(result_bytes(&answer) <= 40_000, "{tool} of {name}");
            compared += 1;
        }
    }
    println!("V6: {compared} answers equal");
    let members = |v: &Value| -> Vec<String> { bare(v.clone()).as_object().unwrap().keys().cloned().collect() };
    let m1 = id_of("M1");
    let w = ok(&c.call("wait_run", json!({"run": m1, "timeout_s": 0.0})));
    let mut want = ["run", "from", "state", "changed", "terminal", "waited_s", "status"].map(String::from);
    want.sort();
    let mut got = members(&w);
    got.sort();
    assert_eq!(got, want);
    let s = ok(&c.call("seek", json!({"to": {"event": "last"}, "run": m1})));
    for k in ["moved", "run", "snapshot", "snapshots", "step", "time", "stored"] {
        assert!(s.get(k).is_some(), "seek has lost {k}: {s}");
    }
}

#[test]
fn v8_an_answer_with_its_records_keeps_the_size_budget() {
    let dir = common::project("f1456-size");
    let p = rcfd_project::Project::open(&dir).unwrap();
    let mut ids = Vec::new();
    for i in 0..130 {
        let id = p.create_run("cases/cavity.toml", None, "test", json!({})).unwrap().id;
        let at = dir.join("runs").join(&id);
        let reports: serde_json::Map<String, Value> = (0..5)
            .map(|k| (format!("report_{k}_of_the_run"), json!(1.0 / (i + k + 3) as f64)))
            .collect();
        let m = json!({"reports": reports, "solver_finish": {"state": "not_converged", "reason": "x".repeat(330)}});
        std::fs::write(at.join("metrics.json"), m.to_string()).unwrap();
        let mut s = p.read_status(&id).unwrap();
        s.state = rcfd_project::records::RunState::Finished;
        p.write_status(&id, &s).unwrap();
        ids.push(id);
    }
    let rows: String = (1..=3000u64)
        .map(|s| {
            let r = json!({"u": 1.0 / s as f64, "p": 0.3 / s as f64, "continuity": 0.1 / s as f64});
            format!(
                "{}\n",
                json!({"step": s, "residuals": r, "monitors": {"lift": (s as f64).sin()}})
            )
        })
        .collect();
    std::fs::write(dir.join("runs").join(&ids[0]).join("residuals.jsonl"), rows).unwrap();
    let mut c = Mcp::start(&["--project", &dir.display().to_string()]);
    let mut largest = 0;
    let mut check = |r: &Value| {
        largest = largest.max(result_bytes(r));
        assert!(result_bytes(r) <= 40_000, "{}", result_bytes(r));
        ok(r)
    };
    let (mut seen, mut offset) = (Vec::new(), 0);
    loop {
        let v = check(&c.call("list_runs", json!({"limit": 100, "offset": offset})));
        for r in v["runs"].as_array().unwrap() {
            assert_eq!(r["value_state"], json!({"state": "own_rule_not_met"}));
            seen.push(r["id"].as_str().unwrap().to_string());
        }
        match v["next_offset"].as_u64() {
            Some(n) => offset = n,
            None => break,
        }
    }
    let (mut a, mut b) = (seen.clone(), ids.clone());
    a.sort();
    b.sort();
    assert_eq!(a, b, "every run is on one page");
    let m = check(&c.call("read_metrics", json!({"runs": ids[..50]})));
    let (states, metrics) = (
        m["value_states"].as_object().unwrap(),
        m["metrics"].as_object().unwrap(),
    );
    assert!(states.len() > 5 && states.keys().eq(metrics.keys()), "{}", states.len());
    for n in (50..=1000).step_by(25) {
        let v = check(&c.call("read_residuals", json!({"run": ids[0], "max_points": n})));
        assert_eq!(v["value_state"]["state"], "own_rule_not_met");
    }
    println!("V8: the largest answer has {largest} bytes");
}
