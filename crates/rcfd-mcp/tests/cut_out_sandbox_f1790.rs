//! F-1790 (ADR 1846), check E: `solid_check` judges the file of each state of `[cut_out.states]` before it reads it.

mod common;

use common::*;
use rcfd_api::service::{Service, ServiceConfig};
use rcfd_mcp::policy::Policy;
use rcfd_mcp::McpServer;
use serde_json::json;

const CASE: &str =
    "[mesh]\nlengths = [0.1, 0.1, 0.1]\ndivisions = [1, 1, 1]\n\n[materials.steel]\nyoungs_modulus = 2.0e11\n\
    poisson_ratio = 0.3\n\n[loads.some]\nkind = \"pressure\"\nset = \"xmax\"\npressure = 1.0e6\n\n\
    [fatigue]\nfrequency = 1.0\nfatigue_strength = 9.0e8\nfatigue_exponent = -0.09\nultimate_strength = 1.2e9\n\
    design_life = 1.0e7\n\n[fatigue.states]\nhigh = [\"some\"]\nlow = []\n\n\
    [cut_out]\nsurfaces = [\"xmin\"]\nresult = \"inside.vtu\"\n\n\
    [cut_out.states.low]\n\n[cut_out.states.high]\nresult = \"../../outside.vtu\"\n";

#[test]
fn e_the_files_of_the_states_stay_in_the_sandbox() {
    let top = scratch("f1790-e");
    std::fs::write(top.join("outside.vtu"), "").unwrap();
    let root = top.join("proj");
    rcfd_project::Project::create(&root, "f1790-e", "test").unwrap();
    std::fs::write(root.join("cases/inside.vtu"), "").unwrap();
    std::fs::write(root.join("cases/case.toml"), CASE).unwrap();
    let cfg = ServiceConfig {
        root: Some(root.clone()),
        ..Default::default()
    };
    let s = McpServer::new(Service::new(cfg), Policy::default());
    let r = rpc_call(&s, "solid_check", json!({"path": root.join("cases/case.toml")}));
    std::fs::remove_dir_all(&top).unwrap();
    assert_eq!(err_code(&r["result"]), 1004);
    assert!(r.to_string().contains("cut_out.states.high.result"), "{r}");
}
