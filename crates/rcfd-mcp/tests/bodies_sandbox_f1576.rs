//! F-1576 (ADR 1677), X2: `solid_check` and `inspect_mesh` judge `bodies.<name>.file` before the mesh is read.

mod common;

use common::*;
use rcfd_api::service::{Service, ServiceConfig};
use rcfd_mcp::policy::Policy;
use rcfd_mcp::McpServer;
use serde_json::json;

const CASE: &str =
    "[bodies.a]\nlengths = [0.1, 0.1, 0.1]\ndivisions = [1, 1, 1]\n\n[bodies.b]\nfile = \"../../outside.msh\"\n\n\
    [materials.steel]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\n";

#[test]
fn x2_the_file_of_a_body_stays_in_the_sandbox() {
    let top = scratch("f1576-x2");
    std::fs::write(top.join("outside.msh"), "").unwrap();
    let root = top.join("proj");
    rcfd_project::Project::create(&root, "f1576-x2", "test").unwrap();
    std::fs::write(root.join("cases/case.toml"), CASE).unwrap();
    let cfg = ServiceConfig {
        root: Some(root.clone()),
        ..Default::default()
    };
    let s = McpServer::new(Service::new(cfg), Policy::default());
    let check = rpc_call(&s, "solid_check", json!({"path": root.join("cases/case.toml")}));
    println!("X2 {check}");
    let inspect = rpc_call(
        &server(&root, Policy::default()),
        "inspect_mesh",
        json!({"case": "cases/case.toml"}),
    );
    println!("X2 {inspect}");
    drop(s);
    std::fs::remove_dir_all(&top).unwrap();
    for r in [check, inspect] {
        assert_eq!(err_code(&r["result"]), 1004);
        assert!(r.to_string().contains("bodies.b.file"), "{r}");
    }
}
