//! F-1357 (ADR 1436), row V7: the tools `run` and `status` say that a run diverged, with the message of the guard. The case is a
//! template, so `rules_w19c` E2 does not evaluate it.

use rcfd_api::service::{Service, ServiceConfig};
use rcfd_mcp::policy::Policy;
use rcfd_mcp::McpServer;
use serde_json::{json, Value};

const PISO: &str = r#"[mesh]
generator = "cavity_2d"
nx = 12
ny = 12
[physics]
nu = 0.01
[boundaries.lid]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
[boundaries.walls]
velocity = "fixed"
[solver]
algorithm = "piso"
convection = "upwind"
dt = 0.05
end_time = 0.2
divergence_courant_limit = @LIMIT@
"#;

#[test]
fn v7_the_tools_run_and_status_say_diverged() {
    for (limit, diverged) in [("1e-3", true), ("1e3", false)] {
        let mcp = McpServer::new(Service::new(ServiceConfig::default()), Policy::default());
        let call = |tool: &str, args: Value| -> Value {
            let params = json!({"name": tool, "arguments": args});
            let r = mcp.handle(&json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": params}));
            r.unwrap()["result"]["structuredContent"].clone()
        };
        let s = call("create_case", json!({"toml": PISO.replace("@LIMIT@", limit)}))["session"].clone();
        for r in [
            call("run", json!({"session": s, "wait_seconds": 60})),
            call("status", json!({ "session": s })),
        ] {
            println!("V7 {} {} {} {}", r["state"], r["converged"], r["diverged"], r["error"]);
            if diverged {
                assert_eq!((&r["state"], &r["diverged"]), (&json!("failed"), &json!(true)), "{r}");
                assert!(r["error"].as_str().unwrap().contains("divergence guard"), "{r}");
                assert!(r["converged"].is_null(), "{r}");
            } else {
                assert_eq!(
                    (&r["state"], &r["converged"]),
                    (&json!("finished"), &json!(true)),
                    "{r}"
                );
                assert!(r["diverged"].is_null() && r["error"].is_null(), "{r}");
            }
        }
    }
}
