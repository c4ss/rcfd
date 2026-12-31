//! F-1658 (ADR 1740), check I: `solid_check` judges the `temperature_file` of a block of `[damage]` under its sandbox before the
//! build reads it.

mod common;

use common::{err_code, rpc_call};
use rcfd_api::service::{Service, ServiceConfig};
use rcfd_mcp::policy::Policy;
use rcfd_mcp::McpServer;
use serde_json::json;

const CASE: &str =
    "[mesh]\nelement = \"hex8\"\nlengths = [0.4, 0.1, 0.1]\ndivisions = [4, 1, 1]\n\n[materials.steel]\n\
    youngs_modulus = 2.0e11\npoisson_ratio = 0.3\n\n[constraints.clamp]\nset = \"xmin\"\n\
    components = [\"x\", \"y\", \"z\"]\n\n[loads.pull]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [1.0e6, 0.0, 0.0]\n\n\
    [fatigue]\nfrequency = 1.0\nfatigue_strength = 9.0e8\nfatigue_exponent = -0.09\nultimate_strength = 1.2e9\n\n\
    [fatigue.states]\nloaded = [\"pull\", \"temperature\"]\nrest = [\"temperature\"]\n\n\
    [temperature]\nreference = 300.0\nuniform = 300.0\n\n\
    [damage.blocks.oven]\nstates = [\"loaded\", \"rest\"]\ncycles = 10.0\ntemperature_file = \"../outside.csv\"\n";

#[test]
fn i_the_temperature_file_of_a_block_stays_in_the_sandbox() {
    let top = std::env::temp_dir().join(format!("rcfd-f1658-mcp-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&top);
    let root = top.join("root");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(top.join("outside.csv"), "node,temperature\n").unwrap();
    std::fs::write(root.join("case.toml"), CASE).unwrap();
    let cfg = ServiceConfig {
        root: Some(root.clone()),
        ..Default::default()
    };
    let s = McpServer::new(Service::new(cfg), Policy::default());
    let r = rpc_call(&s, "solid_check", json!({"path": root.join("case.toml")}));
    println!("I {r}");
    let _ = std::fs::remove_dir_all(&top);
    assert_eq!(err_code(&r["result"]), 1004);
    assert!(r.to_string().contains("damage.blocks.oven.temperature_file"), "{r}");
}
