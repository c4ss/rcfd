//! F-1632 (ADR 1713, amendment 8), check R: `start_run` of a large solid case asks for the free memory, which on Windows is a
//! question to PowerShell, only when the run service is up, and with a budget not at all. A stand-in answers in the place of
//! the system and notes at each question whether the service holds its lock. One test, since the stand-in is there for the
//! whole process.

mod common;

use common::scratch;
use rcfd_api::service::{Service, ServiceConfig};
use rcfd_api::solid_case::memory;
use rcfd_mcp::policy::Policy;
use rcfd_mcp::project::ProjectTools;
use rcfd_mcp::McpServer;
use rcfd_project::Project;
use rcfd_runner::client::Client;
use rcfd_runner::sys::lock_held;
use rcfd_workspace::journal::{Actor, Origin};
use rcfd_workspace::person::{self, Budget};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// A block of `n` cells along each side; 30 take 2 GB in a direct solve.
fn block(n: usize) -> String {
    format!(
        "[mesh]\nelement = \"hex8\"\nlengths = [1.0, 1.0, 1.0]\ndivisions = [{n}, {n}, {n}]\n\n\
         [materials.steel]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\ndensity = 7850.0\n\n\
         [constraints.root]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n\
         [loads.tip]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [0.0, 0.0, -1.0e5]\n"
    )
}

fn runner() -> PathBuf {
    let exe = std::env::consts::EXE_SUFFIX;
    common::binaries().with_file_name(format!("rcfd-runner{exe}"))
}

/// A project with the large case. At its end its runs and its runner are stopped.
struct Proj(PathBuf);

impl Proj {
    fn new(name: &str) -> Proj {
        let dir = scratch(&format!("f1632-later-{name}")).join("proj");
        Project::create(&dir, name, "test").unwrap();
        std::fs::write(dir.join("cases/large.toml"), block(30)).unwrap();
        Proj(dir)
    }

    fn call(&self, tool: &str, args: Value) -> Value {
        let cfg = ServiceConfig {
            root: Some(self.0.clone()),
            ..Default::default()
        };
        let tools = ProjectTools::open_as(&self.0, "mcp").unwrap().with_runner_exe(runner());
        let server = McpServer::new(Service::new(cfg), Policy::default()).with_project(tools);
        common::rpc_call(&server, tool, args)["result"].clone()
    }

    fn budget(&self, run_s: f64) {
        let me = Origin::new("budget", Some(Actor::this_process("cli")), None);
        let b = Budget {
            run_s: Some(run_s),
            day_s: None,
        };
        person::set_budget(&self.0, Some(b), &me).unwrap();
    }
}

impl Drop for Proj {
    fn drop(&mut self) {
        let c = Client::new(&self.0, runner());
        for (id, st) in c.list().unwrap_or_default() {
            if !st.state.is_terminal() {
                let _ = c.cancel(&id).map(|_| c.wait(&id, Duration::from_secs(60)).map(drop));
            }
        }
        if let Err(e) = c.shutdown(Duration::from_secs(20)) {
            eprintln!("left running in {}: {e}", self.0.display());
        }
    }
}

#[test]
fn r_a_start_asks_for_the_free_memory_only_when_the_service_is_up() {
    let (plain, held) = (Proj::new("plain"), Proj::new("budget"));
    let asked: Arc<Mutex<Vec<[bool; 2]>>> = Arc::default();
    let (notes, locks) = (asked.clone(), [&plain, &held].map(|p| p.0.join(".rcfd/runner.lock")));
    // no answer, as when PowerShell gives none in its 5 s
    memory::stand_in(move || {
        notes.lock().unwrap().push([lock_held(&locks[0]), lock_held(&locks[1])]);
        None
    });
    let so_far = || std::mem::take(&mut *asked.lock().unwrap());
    let start = json!({"case": "cases/large.toml"});

    // without a budget: asked once, after the start, and the run stands without an answer
    let r = plain.call("start_run", start.clone());
    println!("without a budget: {r}");
    assert_eq!(
        so_far(),
        [[true, false]],
        "R1: asked before the service was up, or not once"
    );
    let out = &r["structuredContent"];
    assert!(out["run"].is_string(), "R1: {r}");
    let e = out["estimate"].as_object().expect("an estimate");
    assert!(e["free_memory_bytes"].is_null() && e["warning"].is_null(), "R1: {r}");
    assert!(!e.contains_key("free_memory_why"), "R1: it was asked: {r}");

    // with a budget that is too small: the person is asked, the system is not
    held.budget(1e-3);
    held.call("start_run", start.clone());
    assert_eq!(
        so_far(),
        [[false; 2]; 0],
        "R2: asked for a run that waits for the person"
    );

    // with one that lets it through: not asked, and the reply says so
    held.budget(1e6);
    let r = held.call("start_run", start);
    println!("with a budget: {r}");
    assert_eq!(
        so_far(),
        [[false; 2]; 0],
        "R3: asked on the way of a start with a budget"
    );
    let e = &r["structuredContent"]["estimate"];
    assert!(
        r["structuredContent"]["run"].is_string() && e["free_memory_bytes"].is_null(),
        "R3: {r}"
    );
    let why = e["free_memory_why"].as_str().expect("R3: why it has no free memory");
    assert!(
        why.contains("not asked") && why.contains("rcfd project estimate"),
        "R3: {why}"
    );

    // the tool that it names asks
    let r = held.call("solid_check", json!({"path": "cases/large.toml"}));
    assert_eq!(so_far().len(), 1, "R4: {r}");
    assert!(r["structuredContent"]["estimate"]["memory_bytes"].is_u64(), "R4: {r}");
}
