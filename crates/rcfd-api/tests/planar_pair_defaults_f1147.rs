//! F-1147 (ADR 1048): K0, the outputs of the mesh preview, refine x2, the case facts and the cell counts for cases
//! without the planar sliding pair, and every entry of the feature catalogue, printed one per line (`K0 ...`). Read by
//! the check S1 of ADR 1048: the same file runs on the base (it uses only functions that exist there) and the two
//! outputs are compared. The repository's own path is printed as `<repo>` and the preview folder is left out.

use rcfd_api::case::Case;
use rcfd_api::mesh_preview::{cell_estimate, estimate};
use rcfd_api::refine::count_refinement;
use rcfd_api::service::{Service, ServiceConfig};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::Arc;

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

fn shipped() -> Vec<PathBuf> {
    fn walk(d: &Path, out: &mut Vec<PathBuf>) {
        for e in std::fs::read_dir(d).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().is_some_and(|x| x == "toml") {
                out.push(p);
            }
        }
    }
    let mut out = Vec::new();
    walk(&repo().join("cases"), &mut out);
    out.sort();
    out
}

fn gen_case(g: &str, extra: &[(&str, Value)]) -> Case {
    let mut case = Case::new();
    case.set("mesh.generator", json!(g)).unwrap();
    case.set("mesh.nx", json!(8)).unwrap();
    case.set("mesh.ny", json!(4)).unwrap();
    for (k, v) in extra {
        case.set(k, v.clone()).unwrap();
    }
    case
}

/// ADR 0812's eleven generator cases and its four others, and the cases without the pair of ADR 1048's NG.
fn generated() -> Vec<(String, Case)> {
    let i = |v: i64| json!(v);
    let set: Vec<(&str, Vec<(&str, Value)>)> = vec![
        ("cavity_2d", vec![]),
        ("box_2d", vec![]),
        ("channel_2d", vec![]),
        (
            "channel_2d_interface",
            vec![("mesh.nx_right", i(5)), ("mesh.ny_right", i(3))],
        ),
        ("wedge_2d", vec![]),
        ("nozzle_2d", vec![]),
        (
            "annulus_3d",
            vec![("mesh.r_in", i(1)), ("mesh.r_out", i(2)), ("mesh.nz", i(2))],
        ),
        (
            "annulus_3d_sector",
            vec![
                ("mesh.r_in", i(1)),
                ("mesh.r_out", i(2)),
                ("mesh.nz", i(2)),
                ("mesh.sector_angle", i(30)),
            ],
        ),
        (
            "annulus_3d_interface",
            vec![
                ("mesh.r_in", i(1)),
                ("mesh.r_out", i(2)),
                ("mesh.nz", i(2)),
                ("mesh.ny_right", i(3)),
                ("mesh.nz_right", i(3)),
            ],
        ),
        (
            "annulus_3d_stage",
            vec![
                ("mesh.r_in", i(1)),
                ("mesh.r_out", i(2)),
                ("mesh.nz", i(2)),
                ("mesh.nx_right", i(6)),
                ("mesh.ny_right", i(3)),
                ("mesh.nz_right", i(3)),
            ],
        ),
        (
            "annulus_3d_cylindrical_interface",
            vec![
                ("mesh.r_in", i(1)),
                ("mesh.r_out", i(3)),
                ("mesh.r_interface", i(2)),
                ("mesh.nz", i(2)),
                ("mesh.ny_right", i(3)),
            ],
        ),
        ("cylinder_ogrid", vec![("mesh.r_in", i(1)), ("mesh.r_out", i(4))]),
        ("pipe_sweep", vec![("mesh.r_out", i(1)), ("mesh.nz", i(2))]),
        ("box_3d", vec![("mesh.nz", i(2))]),
        (
            "annulus_3d_sector_cylindrical_interface",
            vec![
                ("mesh.r_in", i(1)),
                ("mesh.r_out", i(3)),
                ("mesh.r_interface", i(2)),
                ("mesh.nz", i(2)),
                ("mesh.sector_angle", i(30)),
            ],
        ),
    ];
    let mut out: Vec<(String, Case)> = set
        .into_iter()
        .map(|(g, e)| (format!("gen:{g}"), gen_case(g, &e)))
        .collect();
    let annulus = |g: &str, extra: &str| {
        format!(
            "[mesh]\ngenerator = \"{g}\"\nnx = 8\nny = 4\nnz = 2\nr_in = 1.0\nr_out = 3.0\nr_interface = 2.0\n{extra}\n[mesh.sliding]\n"
        )
    };
    for (name, t) in [
        (
            "ng:box_2d_8x5_periodic",
            "[mesh]\ngenerator = \"box_2d\"\nnx = 8\nny = 5\nperiodic_x = true\n".to_string(),
        ),
        (
            "ng:cylindrical_sliding",
            annulus("annulus_3d_cylindrical_interface", ""),
        ),
        (
            "ng:sector_sliding",
            annulus("annulus_3d_sector_cylindrical_interface", "sector_angle = 30.0\n"),
        ),
    ] {
        out.push((name.to_string(), Case::parse_toml(&t).unwrap()));
    }
    out
}

/// As [`generated`], corrected by ADR 1048 amendment 1 (piso and euler in the sliding texts). ADR 0812's eleven generator cases and its four others, and the cases without the pair of ADR 1048's NG.
fn generated_b() -> Vec<(String, Case)> {
    let i = |v: i64| json!(v);
    let set: Vec<(&str, Vec<(&str, Value)>)> = vec![
        ("cavity_2d", vec![]),
        ("box_2d", vec![]),
        ("channel_2d", vec![]),
        (
            "channel_2d_interface",
            vec![("mesh.nx_right", i(5)), ("mesh.ny_right", i(3))],
        ),
        ("wedge_2d", vec![]),
        ("nozzle_2d", vec![]),
        (
            "annulus_3d",
            vec![("mesh.r_in", i(1)), ("mesh.r_out", i(2)), ("mesh.nz", i(2))],
        ),
        (
            "annulus_3d_sector",
            vec![
                ("mesh.r_in", i(1)),
                ("mesh.r_out", i(2)),
                ("mesh.nz", i(2)),
                ("mesh.sector_angle", i(30)),
            ],
        ),
        (
            "annulus_3d_interface",
            vec![
                ("mesh.r_in", i(1)),
                ("mesh.r_out", i(2)),
                ("mesh.nz", i(2)),
                ("mesh.ny_right", i(3)),
                ("mesh.nz_right", i(3)),
            ],
        ),
        (
            "annulus_3d_stage",
            vec![
                ("mesh.r_in", i(1)),
                ("mesh.r_out", i(2)),
                ("mesh.nz", i(2)),
                ("mesh.nx_right", i(6)),
                ("mesh.ny_right", i(3)),
                ("mesh.nz_right", i(3)),
            ],
        ),
        (
            "annulus_3d_cylindrical_interface",
            vec![
                ("mesh.r_in", i(1)),
                ("mesh.r_out", i(3)),
                ("mesh.r_interface", i(2)),
                ("mesh.nz", i(2)),
                ("mesh.ny_right", i(3)),
            ],
        ),
        ("cylinder_ogrid", vec![("mesh.r_in", i(1)), ("mesh.r_out", i(4))]),
        ("pipe_sweep", vec![("mesh.r_out", i(1)), ("mesh.nz", i(2))]),
        ("box_3d", vec![("mesh.nz", i(2))]),
        (
            "annulus_3d_sector_cylindrical_interface",
            vec![
                ("mesh.r_in", i(1)),
                ("mesh.r_out", i(3)),
                ("mesh.r_interface", i(2)),
                ("mesh.nz", i(2)),
                ("mesh.sector_angle", i(30)),
            ],
        ),
    ];
    let mut out: Vec<(String, Case)> = set
        .into_iter()
        .map(|(g, e)| (format!("gen:{g}"), gen_case(g, &e)))
        .collect();
    let annulus = |g: &str, extra: &str| {
        format!(
            "[mesh]\ngenerator = \"{g}\"\nnx = 8\nny = 4\nnz = 2\nr_in = 1.0\nr_out = 3.0\nr_interface = 2.0\n{extra}\n[mesh.sliding]\n\n[solver]\nalgorithm = \"piso\"\ntime_scheme = \"euler\"\n"
        )
    };
    for (name, t) in [
        (
            "ng:box_2d_8x5_periodic",
            "[mesh]\ngenerator = \"box_2d\"\nnx = 8\nny = 5\nperiodic_x = true\n".to_string(),
        ),
        (
            "ng:cylindrical_sliding",
            annulus("annulus_3d_cylindrical_interface", ""),
        ),
        (
            "ng:sector_sliding",
            annulus("annulus_3d_sector_cylindrical_interface", "sector_angle = 30.0\n"),
        ),
    ] {
        out.push((name.to_string(), Case::parse_toml(&t).unwrap()));
    }
    out
}

fn reply(s: &Arc<Service>, method: &str, p: Value) -> Value {
    let r = s
        .handle_request(&json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": p}))
        .unwrap();
    match r.get("error") {
        Some(e) => json!({"error": e}),
        None => r["result"].clone(),
    }
}

#[test]
#[ignore = "ADR 1048 amendment 1: a defective set-up (Case::parse_toml refuses [mesh.sliding] with the default simplec); replaced by k0b_"]
fn k0_outputs_of_cases_without_the_planar_pair() {
    let root = repo().display().to_string();
    let roots = [
        root.clone(),
        root.replace('\\', "/"),
        serde_json::to_string(&root).unwrap().trim_matches('"').to_string(),
    ];
    let norm = |s: String| roots.iter().fold(s, |s, r| s.replace(r.as_str(), "<repo>"));
    let svc = Service::new(ServiceConfig::default());
    svc.enable_ui();
    let dir = std::env::temp_dir().join(format!("rcfd-f1147-k0-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut cases: Vec<(String, Case, Value)> = Vec::new();
    for f in shipped() {
        let rel = f.strip_prefix(repo()).unwrap().display().to_string().replace('\\', "/");
        let c = Case::load(&f).unwrap();
        cases.push((rel, c, json!({"path": f.display().to_string()})));
    }
    for (name, c) in generated() {
        let settings: Value = serde_json::from_str(&c.to_json_string()).unwrap();
        cases.push((name, c, json!({"settings": settings})));
    }
    let mut lines = 0;
    for (name, c, source) in &cases {
        assert!(
            !(rcfd_api::sim::has_mesh_sliding(c) && c.get("mesh.generator").ok() == Some(json!("box_2d"))),
            "{name} holds the planar pair"
        );
        let refine = match count_refinement(c, 2, None) {
            Ok(r) => r.to_json(),
            Err(e) => json!(format!("{e:?}")),
        };
        let id = reply(&svc, "session.create", source.clone())["session"]
            .as_str()
            .unwrap()
            .to_string();
        let facts = reply(&svc, "case.facts", json!({"session": id}));
        let mut preview = reply(
            &svc,
            "mesh.preview",
            json!({"session": id, "dir": dir.display().to_string()}),
        );
        if let Some(o) = preview.as_object_mut() {
            o.remove("path");
            o.remove("reused");
        }
        for (what, v) in [
            ("estimate", json!(estimate(c))),
            ("cell_estimate", json!(cell_estimate(c))),
            ("refine", refine),
            ("facts", facts),
            ("preview", preview),
        ] {
            println!("{}", norm(format!("K0 {name} {what} {v}")));
            lines += 1;
        }
    }
    for e in rcfd_api::feature_catalogue::catalogue() {
        println!(
            "{}",
            norm(format!("K0 catalogue {} {e}", e["name"].as_str().unwrap_or("?")))
        );
        lines += 1;
    }
    let _ = std::fs::remove_dir_all(&dir);
    println!("K0: {} cases, {lines} lines", cases.len());
    assert!(lines > 0);
}

/// K0, corrected by ADR 1048 amendment 1: the annulus texts with [mesh.sliding] hold piso and euler.
#[test]
fn k0b_outputs_of_cases_without_the_planar_pair() {
    let root = repo().display().to_string();
    let roots = [
        root.clone(),
        root.replace('\\', "/"),
        serde_json::to_string(&root).unwrap().trim_matches('"').to_string(),
    ];
    let norm = |s: String| roots.iter().fold(s, |s, r| s.replace(r.as_str(), "<repo>"));
    let svc = Service::new(ServiceConfig::default());
    svc.enable_ui();
    let dir = std::env::temp_dir().join(format!("rcfd-f1147-k0b-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut cases: Vec<(String, Case, Value)> = Vec::new();
    for f in shipped() {
        let rel = f.strip_prefix(repo()).unwrap().display().to_string().replace('\\', "/");
        let c = Case::load(&f).unwrap();
        cases.push((rel, c, json!({"path": f.display().to_string()})));
    }
    for (name, c) in generated_b() {
        let settings: Value = serde_json::from_str(&c.to_json_string()).unwrap();
        cases.push((name, c, json!({"settings": settings})));
    }
    let mut lines = 0;
    for (name, c, source) in &cases {
        assert!(
            !(rcfd_api::sim::has_mesh_sliding(c) && c.get("mesh.generator").ok() == Some(json!("box_2d"))),
            "{name} holds the planar pair"
        );
        let refine = match count_refinement(c, 2, None) {
            Ok(r) => r.to_json(),
            Err(e) => json!(format!("{e:?}")),
        };
        let id = reply(&svc, "session.create", source.clone())["session"]
            .as_str()
            .unwrap()
            .to_string();
        let facts = reply(&svc, "case.facts", json!({"session": id}));
        let mut preview = reply(
            &svc,
            "mesh.preview",
            json!({"session": id, "dir": dir.display().to_string()}),
        );
        if let Some(o) = preview.as_object_mut() {
            o.remove("path");
            o.remove("reused");
        }
        for (what, v) in [
            ("estimate", json!(estimate(c))),
            ("cell_estimate", json!(cell_estimate(c))),
            ("refine", refine),
            ("facts", facts),
            ("preview", preview),
        ] {
            println!("{}", norm(format!("K0 {name} {what} {v}")));
            lines += 1;
        }
    }
    for e in rcfd_api::feature_catalogue::catalogue() {
        println!(
            "{}",
            norm(format!("K0 catalogue {} {e}", e["name"].as_str().unwrap_or("?")))
        );
        lines += 1;
    }
    let _ = std::fs::remove_dir_all(&dir);
    println!("K0: {} cases, {lines} lines", cases.len());
    assert!(lines > 0);
}
