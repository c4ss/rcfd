//! ADR 1448 (F-1365): `mesh.partition`, `mesh.inflate`, `mesh.refine` and `run.check` judge the cell limit before they build
//! a mesh. S1, S2 and S3 of the registration.
//!
//! No case here has more than 110 cells. The canary is just above a small limit and has an option its generator does not
//! use, which the build names first: an answer that names the limit shows that the build was not entered.

use rcfd_api::service::{Service, ServiceConfig};
use serde_json::{json, Value};
use std::sync::Arc;

const OVER: &str = "mesh has 110 cells, limit is 100";
const CANARY: &str = "wall_layers = 3";

fn service(max_cells: usize) -> Arc<Service> {
    let s = Service::new(ServiceConfig {
        max_cells,
        ..Default::default()
    });
    s.enable_ui();
    s
}

fn cavity(nx: u64, extra: &str) -> String {
    format!(
        "[mesh]\ngenerator = \"cavity_2d\"\nnx = {nx}\nny = 10\n{extra}\n[physics]\nnu = 0.1\n\
         [boundaries.lid]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n[boundaries.walls]\nvelocity = \"fixed\"\n"
    )
}

/// `method` with `args` on a session of `toml`, after `set`; an error as `<code> <message>`.
fn ask(max_cells: usize, toml: &str, set: Option<(&str, Value)>, method: &str, args: Value) -> Result<Value, String> {
    let svc = service(max_cells);
    let s = svc.call("session.create", &json!({"toml": toml}));
    let s = s.unwrap_or_else(|e| panic!("{}: {:?}", e.message, e.data))["session"].clone();
    if let Some((path, value)) = set {
        let set = json!({"session": s, "path": path, "value": value});
        svc.call("settings.set", &set)
            .unwrap_or_else(|e| panic!("{}", e.message));
    }
    let mut args = args;
    args["session"] = s;
    svc.call(method, &args).map_err(|e| format!("{} {}", e.code, e.message))
}

fn inflate(layers: u64) -> Value {
    json!({"patch": "lid", "layers": layers, "total": 0.1})
}

#[test]
fn s1_every_route_refuses_the_canary_by_its_count() {
    let mut met = 0;
    for (method, args, want) in [
        ("mesh.partition", json!({"method": "bisection", "parts": 2}), OVER),
        ("mesh.inflate", inflate(1), OVER),
        (
            "mesh.refine",
            json!({}),
            "the mesh has 110 cells, more than the limit 100",
        ),
        ("run.check", json!({}), OVER),
    ] {
        let got = ask(100, &cavity(11, CANARY), None, method, args);
        println!("S1 {method}: {got:?}");
        met += usize::from(got == Err(format!("1004 {want}")));
    }
    assert_eq!(met, 4, "S1");
}

#[test]
fn s2_mesh_inflate_judges_its_result_before_it_is_built() {
    let one = ask(99, &cavity(9, ""), None, "mesh.inflate", inflate(1)).unwrap();
    let two = ask(99, &cavity(9, ""), None, "mesh.inflate", inflate(2));
    println!("S2 1 layer: {}; 2 layers: {two:?}", one["cells_after"]);
    assert_eq!(one["cells_after"], 99, "S2");
    assert_eq!(two, Err("1004 mesh has 108 cells, limit is 99".into()), "S2");
}

#[test]
fn s3_a_refined_mesh_over_the_limit_and_a_faulty_setting_are_answered() {
    let r = ask(100, &cavity(10, ""), None, "mesh.refine", json!({})).unwrap();
    println!("S3 refine {r}");
    assert_eq!(
        (&r["cells"], &r["cells_after"], &r["over_limit"]),
        (&json!(100), &json!(400), &json!(100)),
        "S3"
    );
    let bad = Some(("initial.velocity", json!([1.0, 0.0])));
    let r = ask(100, &cavity(11, CANARY), bad, "run.check", json!({})).unwrap();
    println!("S3 check {r}");
    let d = r["event"]["diagnostics"].as_array().unwrap();
    assert_eq!((d.len(), &d[0]["path"]), (1, &json!("initial.velocity")), "S3");
}
