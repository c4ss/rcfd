// ADR 1426: the record of this file, the primary ADR of its tests.
//! F-1350 (ADR 1426): a steady run with a rotor that does not settle names an outlet with one pressure over all radii as a possible
//! cause. S and V run a small 120 mm fan that does not settle (the fan of ADR 1402 on 4376 cells); J has made-up residuals, U a
//! made-up flux; A3 reads the recorded histories of ADR 1381 to 1412 (ignored, the files are not in the repository).

use rcfd_api::case::Case;
use rcfd_api::rotor_outlet::{find, Finding, Standing, SPAN};
use rcfd_api::service::{Service, ServiceConfig};
use rcfd_api::sim::build_mesh;
use rcfd_mesh::Mesh;
use serde_json::{json, Value};
use std::path::PathBuf;

const RATE: f64 = 314.1592653589793;

/// The case of run `base` of ADR 1402 with fewer cells.
fn fan(iterations: usize) -> Value {
    let swirl = (format!("{RATE:?} [1/s] * y"), format!("-{RATE:?} [1/s] * x"));
    let k = 1.5 * (0.01f64 * 1.95).powi(2);
    json!({
        "mesh": {"source": "generator", "generator": "axial_fan_sector", "fan": {
            "n_blades": 7, "r_hub": 0.0215, "r_tip": 0.058, "tip_clearance": 0.001, "axial_extent": 0.095, "z_le_root": 0.032,
            "station_radius": [0.0215, 0.03975, 0.058], "station_chord": [0.016, 0.029, 0.036],
            "station_stagger": [69.8, 75.4, 77.6], "station_camber": [0.0, 0.0, 0.0], "station_camber_pos": [0.4, 0.4, 0.4],
            "station_thickness": [0.055, 0.042, 0.035], "station_sweep": [0.0, 0.0, 0.0],
            "station_lean": [0.0, 0.002775073510670984, 0.00809832772925369],
            "first_cell_height": 3e-4, "growth": 1.2, "topology": "c_grid", "c_grid_construction": "offset_seam",
            "n_up": 5, "n_chord": 12, "n_down": 7, "n_side": 6, "n_nose": 3, "n_core": 2, "n_span": 8, "n_gap": 4, "n_bl": 1
        }},
        "physics": {"nu": 1.5e-5, "rho": 1.2},
        "turbulence": {"model": "k_omega_sst"},
        "initial": {"velocity": [0.0, 0.0, 1.95], "velocity_expression_x": swirl.0, "velocity_expression_y": swirl.1},
        "boundaries": {
            "inlet": {
                "velocity": "fixed", "velocity_value": [0.0, 0.0, 1.95], "velocity_expression_x": swirl.0,
                "velocity_expression_y": swirl.1, "turbulence": "inlet", "turbulence_spec": "values", "k_value": k,
                "omega_value": k.sqrt() / (0.09f64.powf(0.25) * 0.00525)
            },
            "outlet": {"velocity": "zero_gradient", "pressure": "fixed", "pressure_value": 2.5},
            "hub": {"velocity": "fixed"},
            "blade": {"velocity": "fixed"},
            "shroud": {
                "velocity": "moving_wall", "wall_rotation_rate": -RATE, "wall_velocity_projection": "tangential",
                "turbulence": "wall"
            }
        },
        "sources": {"frame": {
            "type": "rotating_frame", "rotation_axis": [0.0, 0.0, 1.0], "angular_velocity": RATE, "centrifugal": true
        }},
        "solver": {
            "algorithm": "simplec", "convection": "upwind", "max_iterations": iterations, "tolerance_u": 1e-9,
            "tolerance_p": 1e-9
        }
    })
}

fn case_of(v: &Value) -> Case {
    Case::from_json(v).unwrap_or_else(|e| panic!("{e:?}"))
}

/// Every part of the sentence, and the sentence once.
fn said(name: &str, text: &str) {
    for part in [
        "possible cause",
        "outlet 'outlet'",
        "sources.frame",
        "bc_kind = \"radial_equilibrium_outlet\"",
        "bc_pressure = 3",
        "radial_frame_rate = 314.159",
        "ADR 1402",
        "ADR 1412",
    ] {
        assert!(text.contains(part), "{name}: no '{part}' in: {text}");
    }
    assert_eq!(text.matches("the run has not settled").count(), 1, "{name}: {text}");
}

fn service(name: &str) -> (PathBuf, std::sync::Arc<Service>) {
    let dir = std::env::temp_dir().join(format!("rcfd_f1350_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let svc = Service::new(ServiceConfig {
        root: Some(dir.clone()),
        ..ServiceConfig::default()
    });
    (dir, svc)
}

#[test]
fn s_a_run_that_does_not_settle_names_the_outlet() {
    let (dir, svc) = service("s");
    let call = |m: &str, p: Value| svc.call(m, &p).unwrap_or_else(|e| panic!("{m}: {e:?}"));
    let s = call("session.create", json!({"toml": case_of(&fan(1200)).to_toml()}))["session"].clone();
    let r = call(
        "run.headless",
        json!({"session": s, "status_path": "st.jsonl", "out_dir": "out"}),
    );
    let out = &r["outcome"];
    println!("S: {out}");
    assert_eq!((&out["state"], &out["exit_code"]), (&json!("not_converged"), &json!(5)));
    let reason = out["reason"].as_str().unwrap();
    assert!(
        reason.starts_with("iteration limit 1200 reached without meeting the residual targets; "),
        "{reason}"
    );
    said("reason", reason);
    let events: Vec<Value> = std::fs::read_to_string(dir.join("st.jsonl"))
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    let end = events.last().unwrap();
    assert_eq!((&end["event"], &end["reason"]), (&json!("finish"), &out["reason"]));
    said("finish", end["rotor_outlet"]["message"].as_str().unwrap());
    assert!(end["rotor_outlet"]["backflow"].as_f64().unwrap() > 1e-3);
    said(
        "status",
        r["status"]["simulation"]["rotor_outlet"]["message"].as_str().unwrap(),
    );
    let page = std::fs::read_to_string(dir.join("out/report.html")).unwrap();
    said("report page", &page.replace("&quot;", "\"").replace("&#39;", "'"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn v_a_background_run_says_it_once() {
    let (dir, svc) = service("v");
    let call = |m: &str, p: Value| svc.call(m, &p).unwrap_or_else(|e| panic!("{m}: {e:?}"));
    let s = call("session.create", json!({"toml": case_of(&fan(1200)).to_toml()}))["session"].clone();
    call("run.start", json!({"session": s}));
    let mut r = Value::Null;
    for _ in 0..10 {
        r = call("run.wait", json!({"session": s, "timeout_ms": 60_000}));
        if r["state"] != "running" {
            break;
        }
    }
    assert_eq!(r["state"], "finished", "{r}");
    said("status", r["simulation"]["rotor_outlet"]["message"].as_str().unwrap());
    let log = call("log.tail", json!({"session": s, "lines": 2000})).to_string();
    assert_eq!(log.matches("warning: the run has not settled").count(), 1, "{log}");
    let _ = std::fs::remove_dir_all(&dir);
}

fn judged(values: impl IntoIterator<Item = f64>) -> Option<f64> {
    let mut s = Standing::default();
    for v in values {
        s.push(v, 1e-9);
    }
    s.level()
}

#[test]
fn j_the_judge_on_made_up_histories() {
    let of = |n: usize, v: f64| std::iter::repeat_n(v, n);
    assert_eq!(judged(of(2 * SPAN - 1, 1e-2)), None);
    assert_eq!(judged(of(2 * SPAN, 1e-2)), Some(1e-2));
    assert_eq!(judged(of(2 * SPAN, 4.99e-4)), None);
    assert_eq!(judged(of(2 * SPAN, 5.01e-4)), Some(5.01e-4));
    assert_eq!(judged(of(SPAN, 1.0).chain(of(SPAN, 0.099))), None);
    assert_eq!(judged(of(SPAN, 1.0).chain(of(SPAN, 0.101))), Some(0.101));
    assert_eq!(judged(of(SPAN, 1e-2).chain([f64::NAN]).chain(of(SPAN, 1e-2))), None);
    // the pressure residual counts as well
    let mut s = Standing::default();
    (0..2 * SPAN).for_each(|_| s.push(1e-9, 1e-2));
    assert_eq!(s.level(), Some(1e-2));
}

/// The flux of every face: `enters` in through every fourth face of the outlet, 1 out through the others.
fn flux(mesh: &Mesh, enters: f64) -> Vec<f64> {
    let mut phi = vec![0.0; mesh.n_faces()];
    for (i, f) in mesh.patch("outlet").unwrap().faces().enumerate() {
        phi[f] = if i % 4 == 0 { -enters } else { 1.0 };
    }
    phi
}

fn with(sets: &[(&str, Value)]) -> Case {
    let mut c = case_of(&fan(1200));
    for (k, v) in sets {
        c.tree.set(k, v.clone()).unwrap_or_else(|e| panic!("{k}: {e:?}"));
    }
    c
}

/// The settings of an outlet of the catalogue in place of the old ones.
fn kind(name: &str) -> Vec<(&'static str, Value)> {
    vec![
        ("boundaries.outlet.velocity", json!("fixed")),
        ("boundaries.outlet.pressure", json!("zero_gradient")),
        ("boundaries.outlet.pressure_value", json!(0.0)),
        ("boundaries.outlet.bc_kind", json!(name)),
        ("boundaries.outlet.bc_pressure", json!(3.0)),
    ]
}

#[test]
fn u_which_outlets_are_named() {
    let mesh = build_mesh(&case_of(&fan(1200))).unwrap();
    let phi = flux(&mesh, 1.0);
    let ask = |c: &Case| find(c, &mesh, &phi, 1e-2);
    let base = ask(&with(&[])).expect("the fan with one pressure");
    said("base", &base.message());
    assert!((base.backflow - 1.0 / 3.0).abs() < 0.02, "{}", base.backflow);

    let mut no_rotor = fan(1200);
    no_rotor.as_object_mut().unwrap().remove("sources");
    let mut ring_average = kind("pressure_outlet");
    ring_average.push(("boundaries.outlet.pressure_average", json!("area")));
    let silent = [
        ("no rotor", case_of(&no_rotor)),
        ("rate 0", with(&[("sources.frame.angular_velocity", json!(0.0))])),
        ("radial equilibrium", with(&kind("radial_equilibrium_outlet"))),
        ("pressure average", with(&ring_average)),
        (
            "no ring",
            with(&[("sources.frame.rotation_axis", json!([1.0, 0.0, 0.0]))]),
        ),
        (
            "mixing plane",
            with(&[
                ("mixing_plane.enabled", json!(true)),
                ("mixing_plane.upstream_patch", json!("outlet")),
            ]),
        ),
        ("coupled", with(&[("solver.algorithm", json!("coupled"))])),
    ];
    for (name, c) in &silent {
        assert_eq!(ask(c), None, "{name}");
    }
    let c = with(&[]);
    assert_eq!(
        find(&c, &mesh, &flux(&mesh, 1e-3), 1e-2),
        None,
        "no flow enters to speak of"
    );
    assert_eq!(find(&c, &mesh, &flux(&mesh, 0.0), 1e-2), None, "no flow enters");
    assert_eq!(
        find(&c, &mesh, &flux(&mesh, 4.0), 1e-2),
        None,
        "more enters than leaves"
    );

    let named = |name: &str, c: &Case| -> Finding { ask(c).unwrap_or_else(|| panic!("{name}: silent")) };
    for k in ["pressure_outlet", "opening", "target_mass_flow_outlet"] {
        said(k, &named(k, &with(&kind(k))).message());
    }
    let has_rate = |f: &Finding| f.keys.iter().any(|(k, _)| *k == "radial_frame_rate");
    let mrf = named("mrf", &with(&[("sources.frame.type", json!("mrf"))]));
    assert!(!has_rate(&mrf) && has_rate(&base));
    let mut sliding = no_rotor.clone();
    sliding["solver"]["algorithm"] = json!("simplec");
    let mut sliding = case_of(&sliding);
    sliding
        .tree
        .set("mesh.sliding.angular_velocity", json!(RATE))
        .unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(named("sliding", &sliding).rotor, "mesh.sliding");
    let start = named("potential", &with(&[("initial.method", json!("potential"))]));
    assert!(start.start && start.message().contains("initial.method = \"uniform\""));
    assert!(!base.start);
}

#[test]
fn k_the_advice_is_a_case_and_ends_the_message() {
    let mesh = build_mesh(&case_of(&fan(1200))).unwrap();
    let phi = flux(&mesh, 1.0);
    let f = find(&case_of(&fan(1200)), &mesh, &phi, 1e-2).unwrap();
    let mut v = fan(1200);
    v["boundaries"]["outlet"] = f.keys.iter().map(|(k, x)| (k.to_string(), x.clone())).collect();
    assert_eq!(find(&case_of(&v), &mesh, &phi, 1e-2), None);
}

/// `F1350_HISTORIES`: a folder of `not_<run>.csv` and `settled_<run>.csv`, lines of iteration, velocity and pressure residual.
#[test]
#[ignore = "record: the residual histories of ADR 1381, 1397, 1402 and 1412, which are not in the repository (ADR 1426 A3)"]
fn a3_the_recorded_histories() {
    let dir = std::env::var("F1350_HISTORIES").expect("F1350_HISTORIES");
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).collect();
    files.sort();
    let (mut n, mut wrong) = ([0, 0], Vec::new());
    for f in files {
        let name = f.file_stem().unwrap().to_string_lossy().to_string();
        let mut s = Standing::default();
        for l in std::fs::read_to_string(&f).unwrap().lines() {
            let v: Vec<f64> = l.split(',').map(|x| x.parse().unwrap()).collect();
            s.push(v[1], v[2]);
        }
        println!("{name}: {:?}", s.level());
        let want = name.starts_with("not_");
        n[usize::from(want)] += 1;
        if s.level().is_some() != want {
            wrong.push(name);
        }
    }
    println!("A3: {} settled, {} not settled", n[0], n[1]);
    assert!(n[0] > 0 && n[1] > 0 && wrong.is_empty(), "{wrong:?}");
}
