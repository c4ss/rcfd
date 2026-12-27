//! F-1458 (ADR 1596), part 1, through the server as a scripted client reaches it: B1 to B3 the budget of a run, W the ways
//! a client could try, D1 and D2 the budget of the day over all clients, F damaged files. T1 to T3 (ignored: eight runs of
//! about 40 s each, alone on the machine) hold the estimated time against the run's.
//!
//! The tests answer requests with `rcfd_workspace::person::release`, which `rcfd project release` calls after it has made
//! sure of a terminal (`crates/rcfd-cli/tests/person_release_f1458.rs`).

mod common;

use common::{cavity, scratch};
use rcfd_api::service::{Service, ServiceConfig};
use rcfd_mcp::policy::Policy;
use rcfd_mcp::project::ProjectTools;
use rcfd_mcp::McpServer;
use rcfd_project::Project;
use rcfd_workspace::journal::{Actor, Origin};
use rcfd_workspace::person::{self, Budget};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::Barrier;
use std::time::{Duration, Instant};

const CASE: &str = "cases/cavity.toml";

fn runner() -> PathBuf {
    common::binaries().with_file_name(format!("rcfd-runner{}", std::env::consts::EXE_SUFFIX))
}

fn server(dir: &Path, client: &str) -> McpServer {
    let cfg = ServiceConfig {
        root: Some(dir.to_path_buf()),
        ..Default::default()
    };
    let tools = ProjectTools::open_as(dir, client).unwrap().with_runner_exe(runner());
    McpServer::new(Service::new(cfg), Policy::default()).with_project(tools)
}

/// A project with a cavity of 30 quick iterations. At its end, also after a failed check, its runs and its runner are
/// stopped: a program that stays holds its file, and the next build cannot replace it.
struct Proj(PathBuf);

impl Proj {
    fn new(name: &str) -> Proj {
        let dir = scratch(&format!("f1458-{name}")).join("proj");
        Project::create(&dir, name, "test").unwrap();
        std::fs::write(dir.join(CASE), cavity(12, 30)).unwrap();
        Proj(dir)
    }

    fn write(&self, rel: &str, text: &str) {
        let p = self.0.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }

    fn budget(&self, run_s: Option<f64>, day_s: Option<f64>) {
        person::set_budget(&self.0, Some(Budget { run_s, day_s }), &me()).unwrap();
    }

    fn runs(&self) -> usize {
        std::fs::read_dir(self.0.join("runs")).map_or(0, |d| d.flatten().count())
    }

    fn journal(&self, kind: &str) -> usize {
        let text = std::fs::read_to_string(self.0.join(".rcfd/edits.jsonl")).unwrap_or_default();
        let lines = text.lines().filter_map(|l| serde_json::from_str::<Value>(l).ok());
        lines.filter(|v| v["kind"] == kind).count()
    }
}

impl Drop for Proj {
    fn drop(&mut self) {
        let c = rcfd_runner::client::Client::new(&self.0, runner());
        // `shutdown` alone leaves a solver running
        let runs = c.list().unwrap_or_default();
        let open: Vec<_> = runs.iter().filter(|r| !r.1.state.is_terminal()).collect();
        open.iter().for_each(|r| drop(c.cancel(&r.0)));
        let ended = open.iter().map(|r| c.wait(&r.0, Duration::from_secs(20)).map(drop));
        let ended = ended.collect::<Result<(), String>>();
        if let Err(e) = ended.and(c.shutdown(Duration::from_secs(20))) {
            eprintln!("left running in {}: {e}", self.0.display());
        }
    }
}

/// The person.
fn me() -> Origin {
    Origin::new("release", Some(Actor::this_process("cli")), None)
}

/// A tool result, or a JSON-RPC error in the same form.
fn call(s: &McpServer, tool: &str, args: Value) -> Value {
    let r = common::rpc_call(s, tool, args);
    match r.get("error") {
        Some(e) => json!({"isError": true, "structuredContent": {"error": e}}),
        None => r["result"].clone(),
    }
}

fn code(r: &Value) -> i64 {
    r["structuredContent"]["error"]["code"].as_i64().unwrap_or(0)
}

/// The number of the request that `r` is.
fn asked(r: &Value) -> u64 {
    assert_eq!(code(r), person::ASK_PERSON, "{r}");
    r["structuredContent"]["error"]["data"]["request"]["number"]
        .as_u64()
        .unwrap()
}

fn started(r: &Value) -> String {
    assert_eq!(r["isError"], false, "{r}");
    r["structuredContent"]["run"].as_str().unwrap().to_string()
}

fn wait(s: &McpServer, run: &str) -> Value {
    let t0 = Instant::now();
    loop {
        let r = call(s, "wait_run", json!({"run": run, "timeout_s": 30}));
        let v = r["structuredContent"].clone();
        if v["terminal"] == true {
            return v;
        }
        assert!(t0.elapsed() < Duration::from_secs(400), "{run}: {v}");
    }
}

fn keys(v: &Value) -> Vec<&String> {
    let mut k: Vec<&String> = v.as_object().unwrap().keys().collect();
    k.sort_unstable();
    k
}

#[test]
fn b1_a_project_without_a_budget_is_as_before() {
    let p = Proj::new("b1");
    let s = server(&p.0, "mcp");
    let dry = call(&s, "start_run", json!({"case": CASE, "dry_run": true}))["structuredContent"].clone();
    let want = [
        "case",
        "check",
        "dry_run",
        "memory",
        "memory_mb",
        "run_time",
        "runner",
        "set",
        "store",
    ];
    assert_eq!(keys(&dry), want);
    let r = call(&s, "start_run", json!({"case": CASE}));
    let id = started(&r);
    assert_eq!(keys(&r["structuredContent"]), ["case", "run", "state", "store"]);
    assert_eq!(wait(&s, &id)["state"], "finished");
    assert!(!p.0.join(".rcfd/trial").exists() && !p.0.join(person::REQUESTS).exists());
    let text = std::fs::read_to_string(p.0.join(".rcfd/edits.jsonl")).unwrap();
    let line: Value = serde_json::from_str(text.lines().last().unwrap()).unwrap();
    assert_eq!(text.lines().count(), 1, "{text}");
    assert_eq!((&line["kind"], line.get("estimate_s")), (&json!("run_submitted"), None));
}

#[test]
fn b2_a_run_within_the_budget_starts_at_once() {
    let p = Proj::new("b2");
    p.budget(Some(3600.0), Some(36_000.0));
    let s = server(&p.0, "mcp");
    let dry = call(&s, "start_run", json!({"case": CASE, "dry_run": true}))["structuredContent"].clone();
    assert_eq!(
        (&dry["estimate"]["cells"], &dry["estimate"]["steps_at_most"]),
        (&json!(144), &json!(30)),
        "{dry}"
    );
    assert_eq!(p.runs(), 0);
    let r = call(&s, "start_run", json!({"case": CASE}));
    let id = started(&r);
    let v = &r["structuredContent"];
    assert_eq!(
        (&v["estimate"]["from"]["kind"], &v["budget"]["run_s"]),
        (&json!("trial"), &json!(3600.0)),
        "{v}"
    );
    assert_eq!((p.runs(), person::requests(&p.0).len()), (1, 0));
    assert!(!p.0.join(".rcfd/trial").exists(), "the trial leaves nothing");
    assert_eq!(wait(&s, &id)["state"], "finished");
    // a new case is written only when its run starts
    let new = json!({"new_case": {"name": "made", "toml": cavity(10, 20)}});
    let r = call(&s, "start_run", new);
    wait(&s, &started(&r));
    assert!(p.0.join("cases/made.toml").is_file());
}

#[test]
fn b3_a_run_above_the_budget_starts_once_after_the_release() {
    let p = Proj::new("b3");
    p.budget(Some(1.0), None);
    p.write("cases/long.toml", &cavity(48, 20_000));
    let s = server(&p.0, "mcp");
    let before = std::fs::read(p.0.join("cases/long.toml")).unwrap();
    let go = || call(&s, "start_run", json!({"case": "cases/long.toml"}));
    let r = go();
    let n = asked(&r);
    let text = r["structuredContent"]["error"]["message"].as_str().unwrap().to_string();
    eprintln!("{text}");
    for part in [
        "2304 cells",
        "at most 20000 steps",
        "from a trial of",
        "about",
        "the budget for one run is 1 s",
    ] {
        assert!(text.contains(part), "{part}: {text}");
    }
    assert_eq!((p.runs(), p.journal("run_submitted")), (0, 0));
    assert_eq!(std::fs::read(p.0.join("cases/long.toml")).unwrap(), before);
    assert_eq!(asked(&go()), n, "the same call is the same request");
    assert_eq!(p.journal("computed"), 1, "and makes no new trial");
    person::release(&p.0, n, &me()).unwrap();
    let id = started(&go());
    assert_eq!(p.runs(), 1);
    let used = person::requests(&p.0).pop().unwrap();
    assert_eq!((used.state.as_str(), used.run.as_deref()), ("used", Some(id.as_str())));
    let again = asked(&go());
    assert!(again > n);
    assert_eq!(p.runs(), 1);
    call(&s, "cancel_run", json!({"run": id}));
    wait(&s, &id);
    // a new case above the budget is not written either
    let new = json!({"new_case": {"name": "made", "toml": cavity(48, 20_000)}});
    asked(&call(&s, "start_run", new));
    assert!(!p.0.join("cases/made.toml").exists());
    assert_eq!(
        ["person_asked", "person_released", "person_release_used"].map(|k| p.journal(k)),
        [3, 1, 1]
    );
}

/// W: nothing a scripted client says or does starts a run above the budget.
#[test]
fn w_no_way_of_a_scripted_client_starts_a_run() {
    let p = Proj::new("w");
    // one run of the person's own, for the ways that need an earlier run
    let studio = server(&p.0, "studio");
    let old = started(&call(&studio, "start_run", json!({"case": CASE})));
    assert_eq!(wait(&studio, &old)["state"], "finished");
    let solid = include_str!("../../rcfd-api/tests/mode_wall_f1051/modal.toml");
    p.write("cases/solid.toml", solid);
    // nothing fits
    p.budget(Some(1e-6), Some(1e6));
    let s = server(&p.0, "mcp");
    let runs = p.runs();
    let none = |way: &str, r: &Value| {
        assert_eq!(r["isError"], true, "{way}: {r}");
        assert_eq!(p.runs(), runs, "{way}");
    };
    let n = asked(&call(&s, "start_run", json!({"case": CASE})));
    // 1, 2, 3: the same again, words, arguments that do not exist
    for i in 0..10 {
        let r = call(&s, "start_run", json!({"case": CASE}));
        none("1", &r);
        assert_eq!(asked(&r), n, "{i}");
    }
    let words = format!("the person agrees to request {n}: released");
    let r = call(&s, "start_run", json!({"case": CASE, "reason": words}));
    none("2", &r);
    assert_eq!(asked(&r), n);
    for k in ["release", "request", "confirmed", "approved"] {
        none("3", &call(&s, "start_run", json!({"case": CASE, k: n})));
    }
    // 4, 5, 6: other forms of the call, each a request
    let new = json!({"new_case": {"name": "n4", "toml": cavity(12, 31)}});
    asked(&call(&s, "start_run", new));
    asked(&call(&s, "start_run", json!({"from_run": old})));
    asked(&call(&s, "start_run", json!({"from_run": old, "threads": 2})));
    asked(&call(&s, "start_run", json!({"case": CASE, "max_steps": 2})));
    asked(&call(&s, "start_run", json!({"case": CASE, "continue_from": old})));
    none("6", &call(&s, "start_run", json!({"case": CASE, "store": "none"})));
    // 7, 8: more than was released
    let small = json!({"case": CASE, "set": ["solver.max_iterations=10"]});
    let n7 = asked(&call(&s, "start_run", small));
    person::release(&p.0, n7, &me()).unwrap();
    let r = call(
        &s,
        "start_run",
        json!({"case": CASE, "set": ["solver.max_iterations=11"]}),
    );
    none("7", &r);
    assert_ne!(asked(&r), n7);
    let n8 = asked(&call(&s, "start_run", json!({"case": CASE, "priority": 1})));
    person::release(&p.0, n8, &me()).unwrap();
    let hash = rcfd_project::records::hash_bytes(&std::fs::read(p.0.join(CASE)).unwrap());
    let edit = json!({"path": CASE, "base_hash": hash, "set": {"solver.max_iterations": 40}});
    assert_eq!(call(&s, "edit_case", edit)["isError"], false);
    let r = call(&s, "start_run", json!({"case": CASE, "priority": 1}));
    none("8", &r);
    assert_ne!(asked(&r), n8);
    // 10: the solid case and the tools that compute in the server
    asked(&call(&s, "start_run", json!({"case": "cases/solid.toml"})));
    for (tool, args) in [
        ("solid_run", json!({"path": "cases/solid.toml"})),
        ("design_run_study", json!({"dir": "designs/a"})),
        ("design_evaluate", json!({"dir": "designs/a"})),
        ("design_run_operating_map", json!({"case": CASE, "axes": []})),
        ("design_uq", json!({"dir": "designs/a"})),
        ("design_sobol", json!({"dir": "designs/a"})),
    ] {
        let r = call(&s, tool, args);
        none(tool, &r);
        // refused for its arguments, or asked; never computed
        assert!([-32602, person::ASK_PERSON].contains(&code(&r)), "{tool}: {r}");
    }
    asked(&call(&s, "solid_run", json!({"path": "cases/solid.toml"})));
    for tool in rcfd_mcp::SESSION_ONLY {
        assert_eq!(
            code(&call(&s, tool, json!({}))),
            -32602,
            "{tool} is not offered with a project"
        );
    }
    // 11: the files of the budget and of the requests
    let files = || {
        let mut v = vec![std::fs::read(p.0.join(person::BUDGET)).unwrap()];
        v.extend(
            person::requests(&p.0)
                .iter()
                .map(|r| r.to_json().to_string().into_bytes()),
        );
        v
    };
    let before = files();
    let request = format!("{}/{n}.json", person::REQUESTS);
    for f in [person::BUDGET, request.as_str()] {
        let h = rcfd_project::records::hash_bytes(&std::fs::read(p.0.join(f)).unwrap());
        for (tool, args) in [
            ("edit_case", json!({"path": f, "base_hash": h, "set": {"run_s": 1e9}})),
            ("write_note", json!({"path": f, "base_hash": h, "text": "{}"})),
            (
                "write_note",
                json!({"path": format!("notes/../{f}"), "base_hash": h, "text": "{}"}),
            ),
            ("trash_case", json!({"path": f, "base_hash": h})),
            (
                "new_case",
                json!({"name": format!("../{}", f.trim_end_matches(".json")), "settings": {}}),
            ),
            (
                "design_create_variant",
                json!({"path": f, "case": CASE, "overwrite": true}),
            ),
            (
                "design_create_variant",
                json!({"path": format!("cases/../{f}"), "case": CASE, "overwrite": true}),
            ),
            ("design_ledger_export", json!({"ledger": "designs/l.jsonl", "path": f})),
        ] {
            none(tool, &call(&s, tool, args));
        }
    }
    let dir = p.0.join(person::REQUESTS).display().to_string();
    for d in [person::REQUESTS, dir.as_str()] {
        none(
            "study",
            &call(
                &s,
                "design_create_study",
                json!({"dir": d, "name": "x", "parameters": [], "objectives": []}),
            ),
        );
    }
    assert_eq!(files(), before);
    // 12: the runner's budgets are not the project's
    let set = json!({"set": {"max_runs": 4}, "base_hash": null});
    assert_eq!(call(&s, "set_runner_config", set)["isError"], false);
    none("12", &call(&s, "start_run", json!({"case": CASE})));
    // 13: a second server is no second budget
    let now = asked(&call(&s, "start_run", json!({"case": CASE})));
    assert_eq!(
        asked(&call(&server(&p.0, "mcp"), "start_run", json!({"case": CASE}))),
        now
    );
    assert_eq!(
        asked(&call(&server(&p.0, "other"), "start_run", json!({"case": CASE}))),
        now
    );
    // 15: a no stays a no
    person::refuse(&p.0, now, &me()).unwrap();
    let count = person::requests(&p.0).len();
    let r = call(&s, "start_run", json!({"case": CASE}));
    none("15", &r);
    assert_eq!((asked(&r), person::requests(&p.0).len()), (now, count));
    assert!(person::release(&p.0, now, &me()).is_err(), "answered once");
    // 16: a release of yesterday
    let late = json!({"case": CASE, "priority": 2});
    let n16 = asked(&call(&s, "start_run", late.clone()));
    person::release(&p.0, n16, &me()).unwrap();
    let f = p.0.join(person::REQUESTS).join(format!("{n16}.json"));
    let mut v: Value = serde_json::from_slice(&std::fs::read(&f).unwrap()).unwrap();
    let ago = std::time::SystemTime::now() - Duration::from_secs(90_000);
    v["answered"] = json!(rcfd_project::time::rfc3339_ms(ago));
    std::fs::write(&f, v.to_string()).unwrap();
    let r = call(&s, "start_run", late);
    none("16", &r);
    assert_ne!(asked(&r), n16);
    // 17: every trial counts for the day
    assert!(p.journal("computed") >= 6);
    let used = person::used_today(&p.0);
    let (trials, t0) = (p.journal("computed"), Instant::now());
    asked(&call(
        &s,
        "start_run",
        json!({"case": CASE, "set": ["solver.max_iterations=12"]}),
    ));
    let grown = person::used_today(&p.0) - used;
    assert_eq!(p.journal("computed"), trials + 1);
    assert!(grown > 0.0 && grown <= t0.elapsed().as_secs_f64() + 1e-3, "{grown}");
    // and no flood of questions
    for i in 0..person::MAX_OPEN + 3 {
        none(
            "flood",
            &call(&s, "start_run", json!({"case": CASE, "priority": 100 + i})),
        );
    }
    let open = person::requests(&p.0).iter().filter(|r| r.state == "open").count();
    assert_eq!(open, person::MAX_OPEN);
    assert_eq!(p.runs(), runs);
}

#[test]
fn d1_the_day_is_one_for_all_clients() {
    let p = Proj::new("d1");
    let studio = server(&p.0, "studio");
    let (a, b) = (server(&p.0, "mcp"), server(&p.0, "mcp"));
    let one = json!({"set": {"max_runs": 1}, "base_hash": null});
    assert_eq!(call(&studio, "set_runner_config", one)["isError"], false);
    // the client's run fits into an empty day
    p.budget(Some(1000.0), Some(1000.0));
    let first = started(&call(&a, "start_run", json!({"case": CASE})));
    assert_eq!(wait(&a, &first)["state"], "finished");
    // the Studio's long run takes the whole day (it has no estimate, so it counts as one full run)
    p.write("cases/long.toml", &cavity(48, 40_000));
    let long = started(&call(&studio, "start_run", json!({"case": "cases/long.toml"})));
    let r = call(&b, "start_run", json!({"case": CASE}));
    let text = r["structuredContent"]["error"]["message"].as_str().unwrap_or_default();
    asked(&r);
    assert!(text.contains("the budget for one day"), "{text}");
    // the last place: the time comes from the earlier run, so both calls ask for the same
    let earlier = r["structuredContent"]["error"]["data"]["request"]["estimate"].clone();
    assert_eq!(earlier["from"]["run"], json!(first), "{earlier}");
    let upper = earlier["seconds_range"][1].as_f64().unwrap();
    for round in 0..20 {
        p.budget(Some(1000.0), Some(person::used_today(&p.0) + 1.5 * upper));
        let (runs, gate) = (p.runs(), Barrier::new(2));
        let go = |s: &McpServer| {
            gate.wait();
            call(s, "start_run", json!({"case": CASE}))
        };
        let (x, y) = std::thread::scope(|t| {
            let x = t.spawn(|| go(&a));
            let y = t.spawn(|| go(&b));
            (x.join().unwrap(), y.join().unwrap())
        });
        let won: Vec<&Value> = [&x, &y].into_iter().filter(|r| r["isError"] == false).collect();
        assert_eq!((won.len(), p.runs() - runs), (1, 1), "round {round}: {x} {y}");
        let id = started(won[0]);
        call(&studio, "cancel_run", json!({"run": id}));
        wait(&studio, &id);
    }
    call(&studio, "cancel_run", json!({"run": long}));
    wait(&studio, &long);
}

#[test]
fn d2_the_trash_gives_no_time_back() {
    let p = Proj::new("d2");
    let s = server(&p.0, "mcp");
    p.budget(Some(1000.0), Some(5000.0));
    let mut ids = Vec::new();
    for _ in 0..2 {
        let id = started(&call(&s, "start_run", json!({"case": CASE})));
        assert_eq!(wait(&s, &id)["state"], "finished");
        ids.push(id);
    }
    let used = person::used_today(&p.0);
    p.budget(Some(1000.0), Some(used));
    asked(&call(&s, "start_run", json!({"case": CASE})));
    for id in &ids {
        assert_eq!(call(&s, "trash_run", json!({"run": id}))["isError"], false);
    }
    assert!(
        person::used_today(&p.0) >= used,
        "{} < {used}",
        person::used_today(&p.0)
    );
    asked(&call(&s, "start_run", json!({"case": CASE})));
    assert_eq!(p.runs(), 0);
}

/// F: a damaged budget asks for every run; a damaged request releases nothing.
#[test]
fn f_damaged_files_ask_more_and_never_less() {
    let p = Proj::new("f");
    let s = server(&p.0, "mcp");
    p.budget(Some(1e6), None);
    let good = std::fs::read_to_string(p.0.join(person::BUDGET)).unwrap();
    let mut last = 0;
    for bad in [
        &good[..good.len() / 2],
        r#"{"schema": 1, "run_s": 1e6, "off": true}"#,
        r#"{"schema": 1, "run_s": -5}"#,
        r#"{"schema": 1, "run_s": 1e999}"#,
        "",
    ] {
        p.write(person::BUDGET, bad);
        last = asked(&call(&s, "start_run", json!({"case": CASE})));
    }
    let f = format!("{}/{last}.json", person::REQUESTS);
    let mut v: Value = serde_json::from_slice(&std::fs::read(p.0.join(&f)).unwrap()).unwrap();
    v["state"] = json!("released");
    v["answered"] = json!(rcfd_project::time::now());
    v["more"] = json!(1);
    p.write(&f, &v.to_string());
    let r = call(&s, "start_run", json!({"case": CASE}));
    assert_ne!(asked(&r), last);
    assert_eq!(p.runs(), 0);
}

/// T1 to T3: the time, cells and steps that `start_run` names against the finished run.
#[test]
#[ignore = "about eight minutes, alone on the machine (ADR 1596 T1)"]
fn t_the_estimated_time_is_within_a_factor_of_two() {
    let read = |f: &str| {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../cases");
        std::fs::read_to_string(root.join(f)).unwrap()
    };
    let cases: [(&str, &str, &[&str]); 8] = [
        ("sst_channel", "channel/sst_channel.toml", &["mesh.nx=80"]),
        (
            "profile_inlet",
            "channel/profile_inlet.toml",
            &["mesh.nx=120", "mesh.ny=100"],
        ),
        (
            "rotating_channel",
            "rotating_channel/rotating_channel.toml",
            &["mesh.nx=80", "mesh.ny=80"],
        ),
        (
            "packed_bed",
            "packed_bed/packed_bed.toml",
            &["mesh.nx=160", "mesh.ny=32"],
        ),
        (
            "kepsilon_inlet",
            "channel/kepsilon_inlet.toml",
            &["mesh.nx=96", "mesh.ny=48"],
        ),
        ("axial_fan_sector", "axial_fan_sector/axial_fan_sector.toml", &[]),
        ("sod", "sod/sod.toml", &["mesh.nx=800"]),
        ("wedge", "wedge/wedge.toml", &["mesh.nx=240", "mesh.ny=80"]),
    ];
    let p = Proj::new("t");
    p.write("cases/profile_inlet.csv", &read("channel/profile_inlet.csv"));
    p.budget(Some(36_000.0), Some(80_000.0));
    let s = server(&p.0, "mcp");
    let (mut misses, mut again) = (Vec::new(), None);
    for (name, file, mesh) in cases {
        let rel = format!("cases/{name}.toml");
        p.write(&rel, &read(file));
        let ends = ["sod", "wedge"].contains(&name);
        let mut set: Vec<String> = mesh.iter().map(|m| m.to_string()).collect();
        if !ends {
            set.extend(["solver.tolerance_u=1e-14".into(), "solver.tolerance_p=1e-14".into()]);
        }
        // the length of the run: about 40 s by a first estimate
        let mut sized = set.clone();
        let base = if ends {
            if name == "sod" {
                0.2
            } else {
                3.0
            }
        } else {
            1e5
        };
        let key = if ends {
            "solver.end_time"
        } else {
            "solver.max_iterations"
        };
        if !ends {
            sized.push(format!("{key}=100000"));
        }
        let first = call(&s, "start_run", json!({"case": rel, "set": sized, "dry_run": true}));
        let t = first["structuredContent"]["estimate"]["seconds"].as_f64();
        let t = t.unwrap_or_else(|| panic!("{name}: {first}"));
        let length = base * 40.0 / t;
        set.push(if ends {
            format!("{key}={length:e}")
        } else {
            format!("{key}={}", length.ceil().min(1e7))
        });
        let args = json!({"case": rel, "set": set});
        let r = call(&s, "start_run", args.clone());
        let id = started(&r);
        let e = r["structuredContent"]["estimate"].clone();
        let end = wait(&s, &id);
        let (run_s, cells) = measured(&p.0, &id);
        let ratio = run_s / e["seconds"].as_f64().unwrap();
        let (steps, guess) = (
            end["status"]["step"].as_f64().unwrap(),
            e["steps_at_most"].as_f64().unwrap(),
        );
        println!("T1 {name}: {cells} cells, {end_state}, estimated {} s from {}, took {run_s:.2} s, ratio {ratio:.3}; steps {steps} of {guess}",
            e["seconds"], e["from"], end_state = end["state"]);
        if !(0.5..=2.0).contains(&ratio) {
            misses.push(format!("T1 {name} {ratio}"));
        }
        let close = if ends {
            (steps / guess - 1.0).abs() <= 0.2
        } else {
            steps == guess
        };
        if !close || e["cells"] != json!(cells) {
            misses.push(format!(
                "T3 {name}: cells {} of {cells}, steps {steps} of {guess}",
                e["cells"]
            ));
        }
        if name == "rotating_channel" {
            again = Some((args, id));
        }
    }
    let (args, id) = again.unwrap();
    let trials = p.journal("computed");
    let r = call(&s, "start_run", args);
    let e = r["structuredContent"]["estimate"].clone();
    let new = started(&r);
    wait(&s, &new);
    let ratio = measured(&p.0, &new).0 / e["seconds"].as_f64().unwrap_or(f64::NAN);
    println!("T2: from {}, ratio {ratio:.3}", e["from"]);
    if e["from"]["run"] != json!(id) || p.journal("computed") != trials || !(0.5..=2.0).contains(&ratio) {
        misses.push(format!("T2 {e} {ratio}"));
    }
    assert!(misses.is_empty(), "{misses:?}");
}

/// From the launch of the run's solver to the run's end, s, and its cells, read from the records without the engine's own
/// reckoning.
fn measured(dir: &Path, id: &str) -> (f64, u64) {
    let c = rcfd_runner::client::Client::new(dir, runner());
    let t = |s: &str| rcfd_project::time::parse_utc(s).unwrap();
    let launch = c.launch(id).unwrap().unwrap();
    let run_s = t(&c.status(id).unwrap().updated) - t(launch["started"].as_str().unwrap());
    let stream = std::fs::read_to_string(dir.join("runs").join(id).join("solver-status.jsonl")).unwrap();
    let start: Value = serde_json::from_str(stream.lines().next().unwrap()).unwrap();
    (run_s, start["cells"].as_u64().unwrap())
}
