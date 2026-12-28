//! F-1575 (ADR 1669), X2: `solid_check` judges `temperature.file` under its sandbox before the build reads it.

mod common;

use common::{err_code, rpc_call};
use rcfd_api::service::{Service, ServiceConfig};
use rcfd_mcp::policy::Policy;
use rcfd_mcp::McpServer;
use serde_json::json;

const CASE: &str =
    "[mesh]\nelement = \"hex8\"\nlengths = [0.4, 0.1, 0.1]\ndivisions = [4, 1, 1]\n\n[materials.steel]\n\
    youngs_modulus = 2.0e11\npoisson_ratio = 0.3\n\n[constraints.clamp]\nset = \"xmin\"\n\
    components = [\"x\", \"y\", \"z\"]\n\n[temperature]\nreference = 300.0\nfile = \"../outside.csv\"\n";

#[test]
fn x2_the_temperature_file_stays_in_the_sandbox() {
    let top = std::env::temp_dir().join(format!("rcfd-f1575-mcp-{}", std::process::id()));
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
    println!("X2 {r}");
    let _ = std::fs::remove_dir_all(&top);
    assert_eq!(err_code(&r["result"]), 1004);
    assert!(r.to_string().contains("temperature.file"), "{r}");
}
