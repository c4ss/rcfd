//! F-1458 (ADR 1596 amendment 3), G5: no file leaves the machine for a site before the person has released it, whatever the
//! budget. The site is the exec fake of `sites_adr0739.rs`, whose test also takes a released run to its end there. One test:
//! the sites file is named by environment variables that the server inherits.

mod common;

use common::*;
use rcfd_workspace::person::{self, Budget};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::time::Duration;

/// Stops the runs and the runners this test made (the project's and the site mirror's), also when it fails: `shutdown`
/// alone leaves a solver running, and a program that stays holds its file for the next build.
struct Cleanup(Vec<PathBuf>);

impl Drop for Cleanup {
    fn drop(&mut self) {
        let runner = binaries().with_file_name(format!("rcfd-runner{}", std::env::consts::EXE_SUFFIX));
        let mut dirs = self.0.clone();
        if let Ok(rd) = std::fs::read_dir(self.0[1].join("projects")) {
            dirs.extend(rd.flatten().map(|e| e.path()));
        }
        let limit = Duration::from_secs(20);
        for d in dirs {
            let c = rcfd_runner::client::Client::new(&d, runner.clone());
            let runs = c.list().unwrap_or_default();
            let open: Vec<_> = runs.iter().filter(|r| !r.1.state.is_terminal()).collect();
            open.iter().for_each(|r| drop(c.cancel(&r.0)));
            let ended = open.iter().map(|r| c.wait(&r.0, limit).map(drop));
            let ended = ended.collect::<Result<(), String>>();
            if let Err(e) = ended.and(c.shutdown(limit)) {
                eprintln!("left running in {}: {e}", d.display());
            }
        }
    }
}

#[test]
fn g5_nothing_leaves_the_machine_before_the_release() {
    let mcp = binaries();
    let engine = mcp.parent().unwrap().to_string_lossy().replace('\\', "/");
    let dir = project("f1458-g5");
    let root = dir.parent().unwrap().to_path_buf();
    let work = root.join("site");
    let sites = root.join("sites.toml");
    let w = work.to_string_lossy().replace('\\', "/");
    let site = format!(
        "[site.open]\nkind = \"exec\"\nengine = \"{engine}\"\nwork = \"{w}\"\nassistant = true\nconfirmed = \"exec\"\n"
    );
    std::fs::write(&sites, site).unwrap();
    // the server inherits these (one test in this binary, so no other thread reads the environment)
    std::env::set_var("RCFD_SITES_FILE", &sites);
    std::env::set_var("RCFD_TEST_EXEC_SITES", "1");
    let _cleanup = Cleanup(vec![root.clone(), work.clone(), dir.clone()]);
    let d = dir.to_string_lossy().to_string();
    let mut m = Mcp::start(&["--project", &d]);
    let _ = m.request("initialize", json!({}));

    // here it starts as before
    let r = m.call("start_run", json!({"case": "cases/cavity.toml"}));
    let id = r["structuredContent"]["run"].as_str().unwrap().to_string();
    m.call("wait_run", json!({"run": id, "timeout_s": 60}));

    let runs = || std::fs::read_dir(dir.join("runs")).unwrap().flatten().count();
    let asked = |way: &str, r: &Value| {
        assert_eq!(err_code(r), person::ASK_PERSON, "{way}: {r}");
        assert_eq!(runs(), 1, "{way}");
        assert!(!work.join("projects").exists(), "{way}: something reached the site");
        let q = r["structuredContent"]["error"]["data"]["request"].clone();
        assert_eq!(q["kind"], "send", "{way}");
        q["number"].as_u64().unwrap()
    };
    let there = json!({"case": "cases/cavity.toml", "site": "open"});
    let r = m.call("start_run", there.clone());
    let n = asked("first", &r);
    let said = r["structuredContent"]["error"]["message"].as_str().unwrap();
    eprintln!("{said}");
    for part in [
        "on the site open",
        "leaves this machine",
        "Nothing was sent",
        "rcfd project release",
    ] {
        assert!(said.contains(part), "{part}: {said}");
    }
    assert_eq!(asked("again", &m.call("start_run", there.clone())), n);
    let mut words = there.clone();
    words["reason"] = json!(format!("the person agrees to request {n}: released"));
    assert_eq!(asked("words", &m.call("start_run", words)), n);
    let again = json!({"from_run": id, "site": "open"});
    asked("from_run", &m.call("start_run", again));
    let made = json!({"new_case": {"name": "made", "toml": cavity(10, 20)}, "site": "open"});
    asked("new_case", &m.call("start_run", made));
    assert!(!dir.join("cases/made.toml").exists());
    // a budget that holds the run says nothing about sending
    let b = Budget {
        run_s: Some(1e6),
        day_s: Some(1e7),
    };
    person::set_budget(&dir, Some(b), &Default::default()).unwrap();
    assert_eq!(asked("a large budget", &m.call("start_run", there.clone())), n);
    // the release is for these files: a changed case is another question
    person::release(&dir, n, &Default::default()).unwrap();
    std::fs::write(dir.join("cases/cavity.toml"), cavity(14, 30)).unwrap();
    assert!(asked("a changed case", &m.call("start_run", there)) > n);
}
