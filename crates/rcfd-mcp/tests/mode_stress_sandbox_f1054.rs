//! F-1054 (ADR 1581), X2: `solid_run` judges the file of `[mode_stress]` under its sandbox before anything is written, and
//! writes it inside.

mod common;

use common::{err_code, ok, rpc_call};
use rcfd_api::service::{Service, ServiceConfig};
use rcfd_mcp::policy::Policy;
use rcfd_mcp::McpServer;
use serde_json::json;

const CASE: &str =
    "[mesh]\nelement = \"hex8\"\nlengths = [0.4, 0.1, 0.1]\ndivisions = [4, 1, 1]\n\n[materials.steel]\n\
    youngs_modulus = 2.0e11\npoisson_ratio = 0.3\ndensity = 7850.0\n\n[constraints.clamp]\nset = \"xmin\"\n\
    components = [\"x\", \"y\", \"z\"]\n\n[analysis]\ntype = \"modal\"\nmodes = 2\n\n\
    [mode_stress]\nmode = 1\ndisplacement = \"1 mm\"\nset = \"xmax\"\nvtu = \"NAME\"\n";

#[test]
fn x2_the_file_of_the_mode_stays_in_the_sandbox() {
    let top = std::env::temp_dir().join(format!("rcfd-f1054-mcp-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&top);
    let root = top.join("root");
    std::fs::create_dir_all(&root).unwrap();
    let cfg = ServiceConfig {
        root: Some(root.clone()),
        ..Default::default()
    };
    let s = McpServer::new(Service::new(cfg), Policy::default());
    let call = |name: &str| {
        std::fs::write(root.join("case.toml"), CASE.replace("NAME", name)).unwrap();
        let args = json!({"path": root.join("case.toml"), "out_dir": root.join("out")});
        rpc_call(&s, "solid_run", args)
    };
    let r = call("../../outside.vtu");
    println!("X2 {r}");
    assert_eq!(err_code(&r["result"]), 1004);
    assert!(r.to_string().contains("mode_stress.vtu"), "{r}");
    assert!(
        !top.join("outside.vtu").exists() && !root.join("out").exists(),
        "something was written"
    );
    let r = call("inside.vtu");
    ok(&r["result"]);
    assert!(root.join("out/inside.vtu").exists(), "{r}");
    let _ = std::fs::remove_dir_all(&top);
}
