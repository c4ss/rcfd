//! F-1632 (ADR 1713) through the server and the runner. H: `solid_check` and `start_run` say what a case above the limits
//! costs; I: the runner books the memory, at most its whole budget; M: a budget of time and the solid cases.

mod common;

use common::scratch;
use rcfd_api::service::{Service, ServiceConfig};
use rcfd_mcp::policy::Policy;
use rcfd_mcp::project::ProjectTools;
use rcfd_mcp::McpServer;
use rcfd_project::Project;
use rcfd_runner::client::Client;
use rcfd_runner::records::RunSettings;
use rcfd_workspace::journal::{Actor, Origin};
use rcfd_workspace::person::{self, Budget};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::time::{Duration, Instant};

fn runner() -> PathBuf {
    let exe = std::env::consts::EXE_SUFFIX;
    let runner = common::binaries().with_file_name(format!("rcfd-runner{exe}"));
    let driver = runner.with_file_name(format!("rcfd-solid-run{exe}"));
    assert!(
        driver.is_file(),
        "{} missing (cargo build -p rcfd-workspace)",
        driver.display()
    );
    runner
}

fn block(n: usize, tail: &str) -> String {
    format!(
        "[mesh]\nelement = \"hex8\"\nlengths = [1.0, 1.0, 1.0]\ndivisions = [{n}, {n}, {n}]\n\n\
         [materials.steel]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\ndensity = 7850.0\n\n\
         [constraints.root]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n\
         [loads.tip]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [0.0, 0.0, -1.0e5]\n\n{tail}"
    )
}

/// A project with a small case and one of 2 GB. At its end its runs and its runner are stopped.
struct Proj(PathBuf);

impl Proj {
    fn new(name: &str) -> Proj {
        let dir = scratch(&format!("f1632-{name}")).join("proj");
        Project::create(&dir, name, "test").unwrap();
        for (file, text) in [
            ("small", block(4, "")),
            ("large", block(30, "")),
            ("newton", block(4, "[nonlinear]\nsteps = 2\n")),
        ] {
            std::fs::write(dir.join(format!("cases/{file}.toml")), text).unwrap();
        }
        Proj(dir)
    }

    fn server(&self) -> McpServer {
        let cfg = ServiceConfig {
            root: Some(self.0.clone()),
            ..Default::default()
        };
        let tools = ProjectTools::open_as(&self.0, "mcp").unwrap().with_runner_exe(runner());
        McpServer::new(Service::new(cfg), Policy::default()).with_project(tools)
    }

    fn client(&self) -> Client {
        Client::new(&self.0, runner())
    }

    fn event(&self, run: &str, kind: &str) -> Option<Value> {
        let text = std::fs::read_to_string(self.0.join("runs").join(run).join("events.jsonl")).ok()?;
        let mut lines = text.lines().filter_map(|l| serde_json::from_str::<Value>(l).ok());
        lines.find(|v| v["event"] == kind)
    }

    fn wait_for(&self, run: &str, kind: &str) -> Value {
        let t0 = Instant::now();
        loop {
            if let Some(v) = self.event(run, kind) {
                return v;
            }
            assert!(t0.elapsed() < Duration::from_secs(300), "{run}: no {kind}");
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}

impl Drop for Proj {
    fn drop(&mut self) {
        let c = self.client();
        let runs = c.list().unwrap_or_default();
        let open: Vec<_> = runs.iter().filter(|r| !r.1.state.is_terminal()).collect();
        open.iter().for_each(|r| drop(c.cancel(&r.0)));
        let ended = open.iter().map(|r| c.wait(&r.0, Duration::from_secs(60)).map(drop));
        let ended = ended.collect::<Result<(), String>>();
        if let Err(e) = ended.and(c.shutdown(Duration::from_secs(20))) {
            eprintln!("left running in {}: {e}", self.0.display());
        }
    }
}

fn call(s: &McpServer, tool: &str, args: Value) -> Value {
    let r = common::rpc_call(s, tool, args);
    match r.get("error") {
        Some(e) => json!({"isError": true, "structuredContent": {"error": e}}),
        None => r["result"].clone(),
    }
}

#[test]
fn h_the_tools_say_the_cost_of_a_large_case() {
    let p = Proj::new("h");
    let s = p.server();
    for (case, large) in [("cases/small.toml", false), ("cases/large.toml", true)] {
        let check = call(&s, "solid_check", json!({"path": case}));
        let start = call(&s, "start_run", json!({"case": case}));
        for r in [&check, &start] {
            assert_eq!(r["isError"], false, "{r}");
            let e = r["structuredContent"].get("estimate");
            assert_eq!(e.is_some(), large, "{r}");
            let Some(e) = e else { continue };
            assert!(e["memory_bytes"].as_u64().unwrap() >= 1_000_000_000);
            for k in ["free_memory_bytes", "seconds", "factorisations", "warning"] {
                assert!(e.get(k).is_some(), "{k}: {e}");
            }
        }
    }
}

#[test]
fn i_the_runner_books_the_memory() {
    let p = Proj::new("i");
    let budget = 1000;
    let config = json!({"max_runs": 4, "cpu_threads": 8, "mem_budget_mb": budget, "poll_ms": 100});
    std::fs::create_dir_all(p.0.join(".rcfd")).unwrap();
    std::fs::write(p.0.join(".rcfd/runner-config.json"), config.to_string()).unwrap();
    let c = p.client();
    let submit = |case: &str, mem_mb: Option<u64>| {
        let settings = RunSettings {
            mem_mb,
            ..Default::default()
        };
        c.submit(&p.0.join(format!("cases/{case}.toml")), &settings).unwrap()
    };
    let first = submit("large", None);
    c.ensure_runner().unwrap();
    let launched = p.wait_for(&first, "launched");
    let e = p.wait_for(&first, "estimate");
    println!("{e}\n{launched}");
    assert!(e["mem_mb"].as_u64().unwrap() > budget, "{e}");
    assert_eq!(
        (e["booked_mb"].as_u64(), launched["mem_mb"].as_u64()),
        (Some(budget), Some(budget))
    );
    // a small one and a second large one wait for the first
    let small = submit("small", None);
    let second = submit("large", None);
    p.wait_for(&small, "estimate");
    p.wait_for(&second, "estimate");
    std::thread::sleep(Duration::from_secs(1));
    let ended = c.status(&first).unwrap().state.is_terminal();
    let waiting = [&small, &second].map(|r| p.event(r, "launched").is_none());
    assert!(!ended, "the first run was too short for this check");
    assert_eq!(waiting, [true, true]);
    c.cancel(&first).unwrap();
    c.wait(&first, Duration::from_secs(120)).unwrap();
    // the second starts after the small one has ended
    p.wait_for(&second, "launched");
    assert!(c.status(&small).unwrap().state.is_terminal());
    c.cancel(&second).unwrap();
    c.wait(&second, Duration::from_secs(120)).unwrap();
    // a declared number is booked as it is
    let declared = submit("large", Some(10));
    let launched = p.wait_for(&declared, "launched");
    assert_eq!(launched["mem_mb"].as_u64(), Some(10));
    assert_eq!(p.event(&declared, "estimate"), None);
}

#[test]
fn m_a_budget_of_time_and_the_solid_cases() {
    let p = Proj::new("m");
    let me = Origin::new("budget", Some(Actor::this_process("cli")), None);
    let minute = Budget {
        run_s: Some(60.0),
        day_s: None,
    };
    person::set_budget(&p.0, Some(minute), &me).unwrap();
    let s = p.server();
    let r = call(&s, "start_run", json!({"case": "cases/newton.toml"}));
    assert_eq!(r["structuredContent"]["error"]["code"], person::ASK_PERSON, "{r}");
    let text = r["structuredContent"]["error"]["message"].as_str().unwrap();
    println!("{text}");
    assert!(text.contains("not known before"), "{text}");
    let r = call(&s, "start_run", json!({"case": "cases/small.toml"}));
    assert_eq!(r["isError"], false, "{r}");
    let e = &r["structuredContent"]["estimate"];
    assert_eq!(e["from"]["kind"], "factorisations", "{e}");
    assert!(e["seconds"].as_f64().unwrap() < 30.0 && e["memory_bytes"].as_u64().is_some());
}
