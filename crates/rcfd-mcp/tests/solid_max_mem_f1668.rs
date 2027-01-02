//! F-1668 (ADR 1750, D): the memory limit of a project run through the runner: `settings.max_mem_mb` of `run.json` reaches the
//! check and the solve, a rerun keeps it, a flow case with it fails before its launch. Needs `rcfd`, `rcfd-runner` and
//! `rcfd-solid-run` next to `rcfd-mcp`.

mod common;

use common::scratch;
use rcfd_project::Project;
use rcfd_runner::client::{Client, RerunOptions};
use rcfd_runner::records::{RunSettings, RunState};
use serde_json::Value;
use std::path::PathBuf;
use std::time::Duration;

fn block(n: usize) -> String {
    format!(
        "[mesh]\nelement = \"hex8\"\nlengths = [1.0, 1.0, 1.0]\ndivisions = [{n}, {n}, {n}]\n\n\
         [materials.steel]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\n\n\
         [constraints.root]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n\
         [loads.tip]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [0.0, 0.0, -1.0e5]\n"
    )
}

struct Proj(PathBuf);

impl Proj {
    fn client(&self, max_mem_mb: Option<u64>) -> Client {
        let exe = std::env::consts::EXE_SUFFIX;
        let runner = common::binaries().with_file_name(format!("rcfd-runner{exe}"));
        let driver = runner.with_file_name(format!("rcfd-solid-run{exe}"));
        assert!(driver.is_file(), "{} missing", driver.display());
        Client::new(&self.0, runner).with_max_mem_mb(max_mem_mb)
    }

    fn json(&self, run: &str, file: &str) -> Value {
        let path = self.0.join("runs").join(run).join(file);
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        serde_json::from_str(&text).unwrap()
    }
}

impl Drop for Proj {
    fn drop(&mut self) {
        if let Err(e) = self.client(None).shutdown(Duration::from_secs(20)) {
            eprintln!("left running in {}: {e}", self.0.display());
        }
    }
}

#[test]
fn d_the_limit_of_a_project_run() {
    let p = Proj(scratch("f1668").join("proj"));
    Project::create(&p.0, "limit", "test").unwrap();
    let flow = "[case]\nname = \"flow\"\n\n[mesh]\nkind = \"box\"\n";
    for (file, text) in [("small", block(4)), ("large", block(30)), ("flow", flow.to_string())] {
        std::fs::write(p.0.join(format!("cases/{file}.toml")), text).unwrap();
    }
    let case = |n: &str| p.0.join(format!("cases/{n}.toml"));
    let declared = |mem_mb| RunSettings {
        mem_mb,
        ..Default::default()
    };
    let with = |mb: u64| p.client(Some(mb));
    let small = with(4000).submit(&case("small"), &declared(None)).unwrap();
    let checked = with(700).submit(&case("large"), &declared(None)).unwrap();
    let booked = with(700).submit(&case("large"), &declared(Some(10))).unwrap();
    let flow = with(700).submit(&case("flow"), &declared(None)).unwrap();
    let plain = p.client(None).submit(&case("small"), &declared(None)).unwrap();
    let c = p.client(None);
    c.ensure_runner().unwrap();
    let end = |run: &str| c.wait(run, Duration::from_secs(300)).unwrap();
    let limit = |run: &str| p.json(run, "run.json")["settings"].get("max_mem_mb").cloned();

    // a run within its limit, and the limit in its command
    assert_eq!(end(&small).state, RunState::Finished);
    assert_eq!(limit(&small), Some(4000.into()));
    let launch = p.json(&small, "launch.json").to_string();
    assert!(
        launch.contains("--max-memory") && launch.contains("4000MiB"),
        "{launch}"
    );
    // refused by the check before the launch
    let s = end(&checked);
    let why = s.reason.clone().unwrap_or_default();
    println!("D checked: {:?} {why}", s.state);
    assert_eq!(s.state, RunState::Failed);
    assert!(why.contains("exit 9") && why.contains("limit of 0.7 GB"), "{why}");
    // no check with a declared booking: the run itself refuses
    let s = end(&booked);
    let why = s.reason.clone().unwrap_or_default();
    println!("D booked: {:?} {:?} {why}", s.state, s.exit_code);
    assert_eq!((s.state, s.exit_code), (RunState::Failed, Some(9)));
    assert!(why.contains("limit of 0.7 GB"), "{why}");
    // a flow case
    let s = end(&flow);
    let why = s.reason.clone().unwrap_or_default();
    assert_eq!(s.state, RunState::Failed);
    assert!(why.contains("max_mem_mb"), "{why}");
    // a run without a limit, and reruns
    assert_eq!(end(&plain).state, RunState::Finished);
    assert_eq!(limit(&plain), None);
    let again = c.rerun(&small, &RerunOptions::default()).unwrap();
    let other = with(5000).rerun(&small, &RerunOptions::default()).unwrap();
    let none = c.rerun(&plain, &RerunOptions::default()).unwrap();
    assert_eq!(limit(&again), Some(4000.into()));
    assert_eq!(limit(&other), Some(5000.into()));
    assert_eq!(limit(&none), None);
    for r in [&again, &other, &none] {
        assert_eq!(end(r).state, RunState::Finished);
    }
}
