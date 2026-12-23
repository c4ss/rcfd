//! ADR 1375 (F-1306), C1: the root of a service is the folder it named when the service was made, also after the working folder has changed.
//! One test, alone in its program: the working folder is the whole process's.

#[path = "relative_root_f1306/mod.rs"]
mod fixture;

use fixture::{flow, report, Folder};
use rcfd_api::service::{code, Service, ServiceConfig};
use serde_json::json;
use std::path::{Path, PathBuf};

#[test]
fn c1_the_root_stays_when_the_working_folder_changes() {
    let f = Folder::new(Path::new(env!("CARGO_TARGET_TMPDIR")), "c1");
    let home = std::env::current_dir().unwrap();
    std::env::set_current_dir(f.root().parent().unwrap()).unwrap();
    let with = |root: Option<PathBuf>| {
        Service::new(ServiceConfig {
            root,
            ..Default::default()
        })
    };
    let given = [with(Some("proj".into())), with(Some(f.root()))];
    // an empty root, which the command lines refuse, is the working folder and not the whole disk
    std::env::set_current_dir(f.root()).unwrap();
    let empty = with(Some(PathBuf::new()));
    std::env::set_current_dir(f.top.join("out")).unwrap();
    let mut rows = Vec::new();
    for svc in given.iter().chain([&empty]) {
        svc.enable_data("127.0.0.1:0").unwrap();
        let root = svc.call("service.info", &json!({})).unwrap()["sandbox_root"].clone();
        rows.push((
            format!("the root is {}", f.plain(&root)),
            root == json!(f.root().display().to_string()),
        ));
    }
    rows.push((
        "no root: null".into(),
        with(None).call("service.info", &json!({})).unwrap()["sandbox_root"].is_null(),
    ));
    let mut calls = vec![
        ("session.create", json!({"path": "cases/flow.toml"}), true),
        ("session.create", json!({"toml": flow("in/m.msh", "")}), true),
    ];
    for (_, p) in f.seeds(false) {
        calls.push(("session.create", json!({"path": format!("{p}o.toml")}), false));
        calls.push(("session.create", json!({"toml": flow(&format!("{p}m.msh"), "")}), false));
        calls.push(("data.open", json!({"path": format!("{p}sub")}), false));
    }
    for (method, args, inside) in calls {
        let [a, b, c] = [&given[0], &given[1], &empty].map(|svc| match svc.call(method, &args) {
            Ok(v) => (0, f.plain(&v)),
            Err(e) => (e.code, f.plain(&json!(e.message))),
        });
        rows.push((
            format!("{method} {}: {a:?}", f.plain(&args)),
            a == b && b == c && a.0 == if inside { 0 } else { code::LIMIT },
        ));
    }
    std::env::set_current_dir(home).unwrap();
    report("C1", &rows);
}
