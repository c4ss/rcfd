// ADR 1419: the record of this file, the primary ADR of its tests.
//! F-1345 (ADR 1419): RP106, the warning of `validate_case` for an annular outlet that holds one pressure behind a rotor. F1 the
//! default and the small 120 mm fan, F2 its advice followed, F3 where it is silent, F4 where it fires. C1 and C2, every tracked case
//! file, are one ignored test that writes all findings to the file `F1345_OUT`.

use rcfd_api::case::Case;
use rcfd_api::validate_case::{validate, Input};
use rcfd_mesh::fan::Station;
use rcfd_mesh::fan_design::ComputerFan;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

fn findings(text: &str, is_json: bool, folder: &Path) -> Vec<Value> {
    validate(&Input {
        text,
        is_json,
        solid: false,
        base_dir: folder,
        root: folder,
        confine: &|_, _| Ok(()),
    })
    .diagnostics
}

fn rp106(case: &Value) -> Vec<Value> {
    let mut all = findings(&case.to_string(), true, Path::new("."));
    all.retain(|d| d["code"] == "RP106");
    all
}

/// The case of ADR 1381 at the design point on mesh C, with one outlet pressure.
fn fan(f: &ComputerFan, flow: f64) -> Value {
    let w = 3000.0 * std::f64::consts::TAU / 60.0;
    let r = f.r_tip + f.tip_gap;
    let cz = flow / (std::f64::consts::PI * (r * r - f.r_hub * f.r_hub));
    let a = f.axial_fan(0, 0.03, 0.04);
    let list = |get: fn(&Station) -> f64| -> Vec<f64> { a.stations.iter().map(get).collect() };
    json!({
        "mesh": {"source": "generator", "generator": "axial_fan_sector", "fan": {
            "n_blades": a.n_blades, "r_hub": a.r_hub, "r_tip": a.r_tip, "tip_clearance": a.tip_clearance,
            "axial_extent": a.axial_extent, "z_le_root": a.z_le_root,
            "station_radius": list(|s| s.radius), "station_chord": list(|s| s.chord),
            "station_stagger": list(|s| s.stagger.to_degrees()), "station_camber": list(|s| s.camber),
            "station_camber_pos": list(|s| s.camber_pos), "station_thickness": list(|s| s.thickness),
            "station_sweep": list(|s| s.sweep), "station_lean": list(|s| s.lean), "first_cell_height": 7e-5,
            "topology": "c_grid", "c_grid_construction": "offset_seam", "growth": 1.2, "n_up": 10, "n_chord": 28, "n_down": 14,
            "n_side": 10, "n_nose": 3, "n_core": 2, "n_span": 21, "n_gap": 9, "n_bl": 3
        }},
        "physics": {"nu": 1.5e-5, "rho": 1.2},
        "boundaries": {
            "inlet": {
                "velocity": "fixed", "velocity_value": [0.0, 0.0, cz], "velocity_expression_x": format!("{w:?} [1/s] * y"),
                "velocity_expression_y": format!("-{w:?} [1/s] * x")
            },
            "outlet": {"velocity": "zero_gradient", "pressure": "fixed"},
            "hub": {"velocity": "fixed"},
            "blade": {"velocity": "fixed"},
            "shroud": {"velocity": "moving_wall", "wall_rotation_rate": -w, "wall_velocity_projection": "tangential"}
        },
        "sources": {"frame": {
            "type": "rotating_frame", "rotation_axis": [0.0, 0.0, 1.0], "angular_velocity": w, "centrifugal": true
        }},
        "solver": {"algorithm": "simplec", "convection": "upwind"}
    })
}

/// The keys that a suggestion names, as an object.
fn advice(d: &Value) -> Value {
    let text = d["suggestion"].as_str().unwrap();
    let toml: String = text.split_once(", write ").unwrap().1.replace(", ", "\n");
    serde_json::to_value(toml::from_str::<toml::Value>(&toml).unwrap_or_else(|e| panic!("{e}: {toml}"))).unwrap()
}

#[test]
fn f1_f2_both_fans_are_warned_and_the_advice_is_accepted() {
    for (name, f, flow) in [
        ("default", ComputerFan::default(), 0.065025),
        ("rom_reference", ComputerFan::rom_reference(), 0.018_368_35),
    ] {
        let mut case = fan(&f, flow);
        let found = rp106(&case);
        println!("F1 {name}: {found:#?}");
        assert_eq!(found.len(), 1);
        let d = &found[0];
        assert_eq!(d["severity"], "warning");
        assert_eq!(d["check"], "rotor");
        assert_eq!(d["path"], "boundaries.outlet.pressure");
        let message = d["message"].as_str().unwrap();
        for part in ["'outlet'", " may ", "4.08", "7.73", "ADR 1402", "ADR 1412"] {
            assert!(message.contains(part), "{part}");
        }
        let keys = advice(d);
        assert_eq!(keys["bc_kind"], "radial_equilibrium_outlet");
        assert_eq!(keys["radial_frame_rate"], case["sources"]["frame"]["angular_velocity"]);
        case["boundaries"]["outlet"] = keys;
        Case::from_json(&case).unwrap_or_else(|e| panic!("F2 {name}: {e:?}"));
        assert_eq!(rp106(&case), Vec::<Value>::new(), "F2 {name}");
    }
}

/// Air at 1 m/s through a ring from 20 to 60 mm in a frame at `rate`. Condition 4 holds from `sqrt(0.03 / 0.0032)` = 3.062 rad/s on.
fn duct(rate: f64) -> Value {
    json!({
        "mesh": {"generator": "annulus_3d", "nx": 16, "ny": 3, "nz": 2, "r_in": 0.02, "r_out": 0.06, "lz": 0.05},
        "physics": {"nu": 1.5e-5, "rho": 1.2},
        "boundaries": {
            "zmin": {"velocity": "fixed", "velocity_value": [0.0, 0.0, 1.0]},
            "zmax": {"velocity": "zero_gradient", "pressure": "fixed"},
            "inner": {"velocity": "fixed"},
            "outer": {"velocity": "fixed"}
        },
        "sources": {"spin": {"type": "rotating_frame", "rotation_axis": [0.0, 0.0, 1.0], "angular_velocity": rate}},
        "solver": {"algorithm": "simplec"}
    })
}

fn with(mut case: Value, path: &str, value: Value) -> Value {
    let (at, key) = path.rsplit_once('/').unwrap();
    case.pointer_mut(at).unwrap()[key] = value;
    case
}

#[test]
fn f3_it_is_silent_where_it_does_not_apply() {
    let fast = duct(100.0);
    assert_eq!(rp106(&fast).len(), 1, "the case from which the silent ones differ");
    let outlet = |v: Value| with(fast.clone(), "/boundaries/zmax", v);
    let mut still = fast.clone();
    still.as_object_mut().unwrap().remove("sources");
    let mut sideways = outlet(json!({"velocity": "fixed"}));
    sideways["boundaries"]["outer"] = json!({"velocity": "zero_gradient", "pressure": "fixed"});
    let mut square = fast.clone();
    square["mesh"] = json!({"generator": "box_3d", "nx": 4, "ny": 4, "nz": 2, "lx": 0.1, "ly": 0.1, "lz": 0.05});
    square["boundaries"] = json!({
        "zmin": {"velocity": "fixed", "velocity_value": [0.0, 0.0, 1.0]},
        "zmax": {"velocity": "zero_gradient", "pressure": "fixed"},
        "xmin": {"velocity": "fixed"}, "xmax": {"velocity": "fixed"}, "ymin": {"velocity": "fixed"}, "ymax": {"velocity": "fixed"}
    });
    square["sources"]["spin"]["rotation_origin"] = json!([-0.05, -0.05, 0.0]);
    // `coupled` has no hook for a rotating_frame, but takes an mrf zone
    let mut coupled = fast.clone();
    coupled["sources"]["spin"]["type"] = json!("mrf");
    coupled["sources"]["spin"]["zone"] = json!("all");
    coupled["sources"]["spin"]["transient_coupled"] = json!(true);
    assert_eq!(rp106(&coupled).len(), 1, "the same zone with simplec");
    coupled["solver"]["algorithm"] = json!("coupled");
    let along = json!({"velocity": "fixed", "velocity_value": [0.0, 0.0, 1.0]});
    let stage = json!({
        "mesh": {"generator": "annulus_3d_stage", "nx": 24, "ny": 4, "nz": 2, "nz_right": 3, "r_in": 0.5, "r_out": 1.0, "lz": 0.8},
        "physics": {"nu": 0.1},
        "boundaries": {
            "inner": along, "outer": along, "zmin": along, "plane_in": along,
            "plane_out": {"velocity": "zero_gradient", "pressure": "fixed"},
            "zmax": {"bc_kind": "radial_equilibrium_outlet"}
        },
        "solver": {"algorithm": "simplec"},
        "sources": {"rotor": {
            "type": "mrf", "rotation_axis": [0.0, 0.0, 1.0], "angular_velocity": 5.0, "zone": "box",
            "box_min": [-2.0, -2.0, -1.0], "box_max": [2.0, 2.0, 0.4]
        }},
        "mixing_plane": {"enabled": true, "upstream_patch": "plane_out", "downstream_patch": "plane_in", "bands": 4}
    });
    for (name, case) in [
        ("no source", still),
        ("rate 0", duct(0.0)),
        ("just too slow", duct(3.03)),
        ("a square outlet", square),
        ("the patch before a mixing plane", stage),
        ("an outlet around the axis", sideways),
        (
            "the mean of the pressure only",
            outlet(json!({"bc_kind": "pressure_outlet", "pressure_average": "area"})),
        ),
        ("coupled", coupled),
    ] {
        Case::from_json(&case).unwrap_or_else(|e| panic!("F3 {name}: {e:?}"));
        assert_eq!(rp106(&case), Vec::<Value>::new(), "F3 {name}");
    }
}

#[test]
fn f4_it_fires_for_every_kind_of_rotor_and_uniform_outlet() {
    let fast = duct(100.0);
    let outlet = |v: Value| with(fast.clone(), "/boundaries/zmax", v);
    let mut zone = fast.clone();
    zone["sources"]["spin"]["type"] = json!("mrf");
    zone["sources"]["spin"]["zone"] = json!("box");
    zone["sources"]["spin"]["box_min"] = json!([-1.0, -1.0, -1.0]);
    zone["sources"]["spin"]["box_max"] = json!([1.0, 1.0, 0.025]);
    let mut sliding = fast.clone();
    sliding.as_object_mut().unwrap().remove("sources");
    sliding["mesh"] = json!({
        "generator": "annulus_3d_cylindrical_interface", "nx": 24, "ny": 2, "nz": 2, "nx_right": 20, "ny_right": 2, "nz_right": 2,
        "r_in": 0.02, "r_interface": 0.04, "r_out": 0.06, "lz": 0.05, "sliding": {"angular_velocity": 100.0}
    });
    sliding["solver"] = json!({"algorithm": "piso", "time_scheme": "euler", "dt": 1e-4});
    let mut unread = duct(1.0);
    unread["boundaries"]["zmin"] = json!({"velocity": "fixed", "velocity_expression_z": "1 [m/s]"});
    for (name, case, key, framed) in [
        ("just fast enough", duct(3.09), "pressure", true),
        (
            "pressure_outlet",
            outlet(json!({"bc_kind": "pressure_outlet"})),
            "bc_kind",
            true,
        ),
        ("opening", outlet(json!({"bc_kind": "opening"})), "bc_kind", true),
        (
            "target_mass_flow_outlet",
            outlet(json!({"bc_kind": "target_mass_flow_outlet", "target_mass_flow": 0.01})),
            "bc_kind",
            true,
        ),
        ("mrf", zone, "pressure", false),
        ("sliding", sliding, "pressure", false),
        ("a speed that is not read", unread, "pressure", true),
        (
            "a potential start",
            with(fast.clone(), "/initial", json!({"method": "potential"})),
            "pressure",
            true,
        ),
    ] {
        Case::from_json(&case).unwrap_or_else(|e| panic!("F4 {name}: {e:?}"));
        let found = rp106(&case);
        assert_eq!(found.len(), 1, "F4 {name}");
        assert_eq!(found[0]["path"], format!("boundaries.zmax.{key}"), "F4 {name}");
        // the rate goes into the advice only where the outlet lies in the frame
        assert_eq!(
            advice(&found[0]).get("radial_frame_rate").is_some(),
            framed,
            "F4 {name}"
        );
    }
}

/// C1, C2: the findings of every tracked case file. Run once with the rule and once without it, and compare.
#[test]
#[ignore = "reads every tracked case file; writes to F1345_OUT"]
fn every_tracked_case_file() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(&root)
            .args(args)
            .output()
            .unwrap();
        String::from_utf8(out.stdout).unwrap()
    };
    let mut all = serde_json::Map::new();
    for file in git(&["ls-files", "*.toml", "*.json"]).lines() {
        let path = root.join(file);
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let is_json = file.ends_with(".json");
        let tree: Option<Value> = if is_json {
            serde_json::from_str(&text).ok()
        } else {
            toml::from_str::<toml::Value>(&text)
                .ok()
                .and_then(|t| serde_json::to_value(t).ok())
        };
        let Some(tree) = tree else { continue };
        if !tree["mesh"].is_object() || !tree["boundaries"].is_object() || tree["materials"].is_object() {
            continue;
        }
        // the seeds of F-1032, F-1033 and F-1079 name meshes that their tests copy beside them
        let meshes = root.join("crates/rcfd-io/tests/data/region_roles");
        let text = text.replace("../meshes/", &format!("{}/", meshes.display()).replace('\\', "/"));
        let t0 = std::time::Instant::now();
        let found = findings(&text, is_json, path.parent().unwrap());
        let n = found.iter().filter(|d| d["code"] == "RP106").count();
        println!(
            "{file}: {} findings, RP106 {n}, {:.1} s",
            found.len(),
            t0.elapsed().as_secs_f64()
        );
        all.insert(file.into(), json!(found));
    }
    let out = std::env::var("F1345_OUT").expect("F1345_OUT");
    std::fs::write(out, serde_json::to_string_pretty(&Value::Object(all)).unwrap()).unwrap();
}
