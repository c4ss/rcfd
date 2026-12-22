//! F-1074 (ADR 1300), row V2: `solid_check` takes the files and the run that `[transient.speed_history]` names through the
//! service's sandbox before the build reads them (error 1004 at the key), as the other files of a solid case.

mod common;

use common::{err_code, ok, rpc_call};
use rcfd_api::service::{Service, ServiceConfig};
use rcfd_mcp::policy::Policy;
use rcfd_mcp::McpServer;
use rcfd_project::project::Project;
use serde_json::json;
use std::path::PathBuf;

const ROD: &str = "[mesh]\nelement = \"hex8\"\norigin = [0.5, -0.05, -0.05]\nlengths = [1.0, 0.1, 0.1]\n\
    divisions = [4, 1, 1]\n\n[materials.steel]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.0\ndensity = 7850.0\n\n\
    [constraints.hub]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n[transient]\ntime_step = 0.01\nsteps = 5\n\n\
    [transient.speed_history]\n";

#[test]
fn v2_the_sandbox() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("f1074_v2_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let p = Project::create(&dir.join("project"), "f1074", "test").unwrap();
    // the sandbox is the folder of the cases: the project's runs lie outside it
    let root = p.root().join("cases");
    let cfg = ServiceConfig {
        root: Some(root.clone()),
        ..Default::default()
    };
    let s = McpServer::new(Service::new(cfg), Policy::default());
    let mut held = 0;
    for (key, lines) in [
        (
            "file",
            "file = \"../../outside.csv\"\nflow_case = \"flow.toml\"\nmotion = \"rotor\"\n",
        ),
        (
            "flow_case",
            "file = \"in.csv\"\nflow_case = \"../../flow.toml\"\nmotion = \"rotor\"\n",
        ),
        ("run", "run = \"r-20200101T000000-0000\"\nmotion = \"rotor\"\n"),
    ] {
        let case = root.join(format!("{key}.toml"));
        std::fs::write(&case, format!("{ROD}{lines}")).unwrap();
        let r = rpc_call(&s, "solid_check", json!({"path": case.to_string_lossy()}))["result"].clone();
        println!("V2 {key}: {r}");
        assert_eq!(err_code(&r), 1004, "V2 {key}");
        let m = r["structuredContent"]["error"]["message"].as_str().unwrap();
        held += usize::from(m.contains(&format!("transient.speed_history.{key}")));
    }
    // a written-out table names no file
    let case = root.join("table.toml");
    std::fs::write(
        &case,
        format!("{ROD}times = [0.0, 1.0]\nspeeds = [0.0, 1.0]\naxis = [0.0, 0.0, 1.0]\n"),
    )
    .unwrap();
    let r = rpc_call(&s, "solid_check", json!({"path": case.to_string_lossy()}))["result"].clone();
    held += usize::from(ok(&r)["ok"] == true);
    println!("V2: {held} of 4");
    assert_eq!(held, 4, "V2");
}
