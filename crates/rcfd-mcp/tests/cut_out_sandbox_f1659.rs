//! F-1659 (ADR 1741), X1: `solid_check` judges the files of `[cut_out]` before it reads them.

mod common;

use common::*;
use rcfd_api::service::{Service, ServiceConfig};
use rcfd_mcp::policy::Policy;
use rcfd_mcp::McpServer;
use serde_json::json;

const CASE: &str =
    "[mesh]\nlengths = [0.1, 0.1, 0.1]\ndivisions = [1, 1, 1]\n\n[materials.steel]\nyoungs_modulus = 2.0e11\n\
    poisson_ratio = 0.3\n\n[cut_out]\nsurfaces = [\"xmin\"]\n";

#[test]
fn x1_the_files_of_a_cut_out_stay_in_the_sandbox() {
    let top = scratch("f1659-x1");
    std::fs::write(top.join("outside.vtu"), "").unwrap();
    std::fs::write(top.join("outside.toml"), "").unwrap();
    let root = top.join("proj");
    rcfd_project::Project::create(&root, "f1659-x1", "test").unwrap();
    std::fs::write(root.join("cases/inside.vtu"), "").unwrap();
    let mut said = Vec::new();
    for (key, rows) in [
        ("cut_out.result", "result = \"../../outside.vtu\"\n"),
        (
            "cut_out.case",
            "result = \"inside.vtu\"\ncase = \"../../outside.toml\"\n",
        ),
    ] {
        std::fs::write(root.join("cases/case.toml"), format!("{CASE}{rows}")).unwrap();
        let cfg = ServiceConfig {
            root: Some(root.clone()),
            ..Default::default()
        };
        let s = McpServer::new(Service::new(cfg), Policy::default());
        let r = rpc_call(&s, "solid_check", json!({"path": root.join("cases/case.toml")}));
        println!("X1 {key}: {r}");
        said.push((key, r));
    }
    std::fs::remove_dir_all(&top).unwrap();
    for (key, r) in said {
        assert_eq!(err_code(&r["result"]), 1004);
        assert!(r.to_string().contains(key), "{r}");
    }
}
