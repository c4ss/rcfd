//! F-1325 (ADR 1399): when the wall layers do not fit the tip gap, `mesh.fan` names a first cell height that fits, or the largest
//! `n_bl` that does, and what the height means for the wall treatment. Rows A1, A3, T1, T2, N1, N2, Y1 to Y3 and C1 of the ADR; row W is
//! in `crates/rcfd-mesh/tests/fan_gap_f1325.rs`, row C2 in `crates/rcfd-cli/tests/fan_tip_gap_check_f1325.rs`.

use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::fan_case::{cgrid_spec_of, fan_of, spec_of, tip_gap_problem};
use rcfd_api::runctl::{check_only, exit};
use rcfd_api::sim::build_mesh;
use rcfd_mesh::fan::{FanError, Station};
use rcfd_mesh::fan_cgrid::{build_cgrid_mesh_with, CGridOptions};
use rcfd_mesh::fan_design::ComputerFan;
use rcfd_mesh::fan_mesh::{build_sector_mesh_with, SectorOptions};
use serde_json::{json, Value};
use std::time::Instant;

const KEY: &str = "mesh.fan.n_gap";
const RPM: f64 = 3000.0;

fn case_of(fan: &Value, more: &Value) -> Case {
    let mut c = json!({"mesh": {"source": "generator", "generator": "axial_fan_sector", "fan": fan}});
    for (k, v) in more.as_object().unwrap() {
        c[k] = v.clone();
    }
    Case::from_json(&c).unwrap_or_else(|e| panic!("the case must parse, as before: {e:?}"))
}

fn with(fan: &Value, keys: &Value) -> Value {
    let mut f = fan.clone();
    for (k, v) in keys.as_object().unwrap() {
        f[k] = v.clone();
    }
    f
}

/// The number the text names after `key = `.
fn named(text: &str, key: &str) -> Option<f64> {
    let rest = text.split(&format!("{key} = ")).nth(1)?;
    let word = rest.split([' ', ':', ',', ';']).next()?;
    Some(
        word.trim_end_matches('.')
            .parse()
            .unwrap_or_else(|_| panic!("'{word}' in {text}")),
    )
}

/// The settings the message proposes, as keys of `mesh.fan`.
fn proposed(text: &str) -> Value {
    let said = text
        .split("Set ")
        .nth(1)
        .or_else(|| text.split(": set ").nth(1))
        .unwrap_or("");
    let mut keys = json!({});
    if let Some(n) = said.starts_with("n_bl").then(|| named(said, "n_bl")).flatten() {
        keys["n_bl"] = json!(n as u64);
    }
    if let Some(h) = named(said, "first_cell_height") {
        keys["first_cell_height"] = json!(h);
    }
    keys
}

/// The one diagnostic at the key.
fn message(e: &[Diagnostic]) -> String {
    assert_eq!(e.len(), 1, "{e:?}");
    assert_eq!(e[0].path, KEY, "{e:?}");
    e[0].message.clone()
}

/// The 120 mm fan of the library as `mesh.fan` keys (as in ADR 1381); every mesh key at its default.
fn library_fan(f: &ComputerFan) -> Value {
    let f = f.axial_fan(0, 0.03, 0.04);
    let list = |get: fn(&Station) -> f64| -> Vec<f64> { f.stations.iter().map(get).collect() };
    json!({
        "n_blades": f.n_blades, "r_hub": f.r_hub, "r_tip": f.r_tip, "tip_clearance": f.tip_clearance,
        "axial_extent": f.axial_extent, "z_le_root": f.z_le_root,
        "station_radius": list(|s| s.radius), "station_chord": list(|s| s.chord),
        "station_stagger": list(|s| s.stagger.to_degrees()), "station_camber": list(|s| s.camber),
        "station_camber_pos": list(|s| s.camber_pos), "station_thickness": list(|s| s.thickness),
        "station_sweep": list(|s| s.sweep), "station_lean": list(|s| s.lean)
    })
}

#[test]
fn a1_default_keys_with_one_millimetre_name_a_height_that_builds() {
    let fan = json!({"tip_clearance": 0.001});
    let text = message(&build_mesh(&case_of(&fan, &json!({}))).unwrap_err());
    println!("A1 {text}");
    assert!(
        text.contains("n_bl = 5") && text.contains("first_cell_height = "),
        "{text}"
    );
    let keys = proposed(&text);
    assert!(
        keys["first_cell_height"].is_f64() && keys.get("n_bl").is_none(),
        "{keys}"
    );
    let m = build_mesh(&case_of(&with(&fan, &keys), &json!({}))).unwrap_or_else(|e| panic!("{keys}: {e:?}"));
    println!("A1 with {keys}: {} cells", m.n_cells());
    // negative control: just too thick still stops there
    let stack: f64 = (0..5).map(|q| 1.2f64.powi(q)).sum();
    let thick = json!({"first_cell_height": 1.25 * 0.001 / (2.0 * stack)});
    message(&build_mesh(&case_of(&with(&fan, &thick), &json!({}))).unwrap_err());
}

#[test]
fn a3_the_library_fans_with_default_mesh_keys_build_with_the_named_height() {
    for (name, f) in [
        ("default", ComputerFan::default()),
        ("rom_reference", ComputerFan::rom_reference()),
    ] {
        let fan = library_fan(&f);
        let text = message(&build_mesh(&case_of(&fan, &json!({}))).unwrap_err());
        let keys = proposed(&text);
        let m = build_mesh(&case_of(&with(&fan, &keys), &json!({}))).unwrap_or_else(|e| panic!("{name} {keys}: {e:?}"));
        println!("A3 {name}: {text}\nA3 {name} with {keys}: {} cells", m.n_cells());
    }
}

/// Small counts with `nb` layers and `between` cells between the stacks of the gap.
fn small(clearance: f64, nb: u64, between: u64, kind: &str) -> Value {
    let mut f = json!({
        "tip_clearance": clearance, "n_bl": nb, "n_gap": 2 * nb + between, "n_span": 2 * nb + 10, "n_chord": 2 * nb + 8,
        "n_side": nb + 6, "n_up": nb + 4, "n_down": nb + 4, "n_mid": 1
    });
    match kind {
        "h_slit" => {}
        "capped" => f["span_grading"] = json!("capped"),
        how => {
            f = with(
                &f,
                &json!({"topology": "c_grid", "c_grid_construction": how, "n_chord": 16.max(2 * nb + 8), "n_side": 10, "n_nose": 4, "n_core": 1}),
            );
        }
    }
    f
}

/// What the generator itself says, called without the case's question.
fn generator(case: &Case, kind: &str) -> Result<(), Vec<FanError>> {
    let fan = fan_of(case);
    match kind {
        "h_slit" | "capped" => {
            let o = SectorOptions {
                span_capped: kind == "capped",
            };
            build_sector_mesh_with(&fan, &spec_of(case), &o).map(|_| ())
        }
        how => {
            let o = CGridOptions {
                radial_remap: how == "smoothed",
                smoothing: how == "smoothed",
                ..CGridOptions::default()
            };
            build_cgrid_mesh_with(&fan, &cgrid_spec_of(case), &o).map(|_| ())
        }
    }
}

/// The message comes exactly where the generator stops at the gap, and what it proposes builds. Returns whether it came.
fn row(clearance: f64, nb: u64, between: u64, kind: &str) -> bool {
    let fan = small(clearance, nb, between, kind);
    let tag = format!("{kind} {clearance} m, n_bl {nb}, {between} between");
    let case = case_of(&fan, &json!({}));
    let said = tip_gap_problem(&case);
    let own = generator(&case, kind);
    let at_gap = own.as_ref().is_err_and(|e| e.iter().any(|e| e.path == "n_gap"));
    assert_eq!(said.is_some(), at_gap, "{tag}: {said:?} but the generator: {own:?}");
    let Some(d) = said else {
        own.unwrap_or_else(|e| panic!("{tag}: {e:?}"));
        println!("{tag}: builds as it is");
        return false;
    };
    let keys = proposed(&d.message);
    let m = build_mesh(&case_of(&with(&fan, &keys), &json!({})));
    let m = m.unwrap_or_else(|e| panic!("{tag}: {}\n{keys}: {e:?}", d.message));
    println!("{tag}: {keys}, {} cells", m.n_cells());
    true
}

#[test]
fn t1_every_proposal_of_the_table_builds() {
    let mut said = 0;
    for clearance in [5e-4, 1e-3, 2e-3] {
        for nb in [1, 2, 5] {
            for between in [1, 2, 4] {
                said += usize::from(row(clearance, nb, between, "h_slit"));
            }
        }
    }
    println!("T1 27 of 27, {said} with a message");
    assert!(said >= 9, "the table must show the message: {said}");
}

#[test]
fn t2_the_other_kinds_with_an_unfitted_gap() {
    for kind in ["capped", "pursuit", "smoothed"] {
        for nb in [2, 5] {
            row(1e-3, nb, 4, kind);
        }
    }
}

#[test]
fn n1_no_height_fits_and_the_largest_n_bl_is_named() {
    let few = with(&small(1e-3, 5, 4, "h_slit"), &json!({"n_gap": 7}));
    let text = message(&build_mesh(&case_of(&few, &json!({}))).unwrap_err());
    println!("N1 {text}");
    assert!(text.contains("No first_cell_height fits with n_bl = 5"), "{text}");
    let keys = proposed(&text);
    assert_eq!(keys["n_bl"], 3, "{text}");
    build_mesh(&case_of(&with(&few, &keys), &json!({}))).unwrap_or_else(|e| panic!("{keys}: {e:?}"));
    let offset = json!({"topology": "c_grid", "c_grid_construction": "offset_seam", "tip_clearance": 1e-3, "n_bl": 5, "n_gap": 7});
    let text = message(&build_mesh(&case_of(&offset, &json!({}))).unwrap_err());
    println!("N1 offset_seam {text}");
    assert_eq!(proposed(&text)["n_bl"], 3, "{text}");
}

#[test]
fn n2_without_room_for_three_cells_the_count_is_named() {
    let fan = with(&small(1e-3, 1, 1, "h_slit"), &json!({"n_gap": 2}));
    let text = message(&build_mesh(&case_of(&fan, &json!({}))).unwrap_err());
    println!("N2 {text}");
    assert!(text.contains("n_gap must be at least 3"), "{text}");
    assert_eq!(proposed(&text), json!({}), "{text}");
}

fn frame() -> Value {
    json!({"type": "rotating_frame", "angular_velocity": RPM * std::f64::consts::TAU / 60.0})
}

/// The message of the default 120 mm fan in a case with these further sections.
fn flow_message(more: &Value) -> String {
    let fan = library_fan(&ComputerFan::default());
    tip_gap_problem(&case_of(&fan, more)).expect("the message").message
}

/// The 120 mm fan's flow: air, SST, one frame at 3000 rpm; the inflow and the wall patch are what a RANS case needs to parse.
fn sst() -> Value {
    json!({
        "physics": {"nu": 1.5e-5}, "turbulence": {"model": "k_omega_sst"}, "sources": {"frame": frame()},
        "initial": {"velocity": [0.0, 0.0, 7.0]}, "boundaries": {"blade": {"velocity": "fixed"}}
    })
}

#[test]
fn y1_the_range_of_y_plus_is_the_flat_plate_estimate() {
    let text = flow_message(&sst());
    println!("Y1 {text}");
    let h = proposed(&text)["first_cell_height"].as_f64().unwrap();
    let f = ComputerFan::default().axial_fan(0, 0.03, 0.04);
    let y = |r: f64| {
        let (u, nu, chord) = (RPM * std::f64::consts::TAU / 60.0 * r, 1.5e-5, f.station_at(r).chord);
        let u_tau = u * (0.5 * 0.0576 * (u * chord / nu).powf(-0.2)).sqrt();
        let two: f64 = format!("{:.1e}", 0.5 * h * u_tau / nu).parse().unwrap();
        two
    };
    let want = format!("y+ of about {} to {} (hub to tip", y(f.r_hub), y(f.r_tip));
    assert!(text.contains(&want), "{want}: {text}");
    assert!(text.contains("in the viscous sublayer"), "{text}");
}

#[test]
fn y2_nothing_is_said_where_the_case_cannot_tell() {
    let mut no_frame = sst();
    no_frame["sources"] = json!({});
    let mut laminar = sst();
    laminar["turbulence"] = json!({"model": "laminar"});
    let mut two = sst();
    two["sources"]["other"] = frame();
    let mut tilted = sst();
    tilted["sources"]["frame"]["rotation_axis"] = json!([1.0, 0.0, 0.0]);
    for (name, more) in [
        ("no frame", no_frame),
        ("laminar", laminar),
        ("two frames", two),
        ("axis x", tilted),
    ] {
        let text = flow_message(&more);
        assert!(!text.contains("y+"), "{name}: {text}");
        assert!(text.contains("first_cell_height = "), "{name}: {text}");
    }
}

#[test]
fn y3_a_wall_treatment_that_contradicts_the_height_is_named() {
    let mut ke = sst();
    ke["turbulence"] = json!({"model": "k_epsilon", "wall_function": "standard"});
    let text = flow_message(&ke);
    println!("Y3 {text}");
    assert!(
        text.contains("turbulence.wall_function = \"standard\" is meant for the log layer"),
        "{text}"
    );
    // ten times the speed takes the range over 5
    let mut low = sst();
    low["sources"]["frame"]["angular_velocity"] = json!(4000.0);
    let text = flow_message(&low);
    assert!(text.contains("y+") && !text.contains("turbulence."), "{text}");
    low["turbulence"]["wall_omega"] = json!("low_re");
    let text = flow_message(&low);
    println!("Y3 {text}");
    assert!(
        text.contains("turbulence.wall_omega = \"low_re\" needs y+ of order 1"),
        "{text}"
    );
}

#[test]
fn c1_the_check_says_it_before_a_mesh_is_built() {
    let huge = with(
        &library_fan(&ComputerFan::default()),
        &json!({"n_up": 100_000, "n_chord": 100_000, "n_down": 100_000, "n_side": 100_000}),
    );
    let case = case_of(&huge, &json!({}));
    let t = Instant::now();
    let (code, ev) = check_only(&case);
    let s = t.elapsed().as_secs_f64();
    let built = message(&build_mesh(&case).unwrap_err());
    assert_eq!(code, exit::INVALID);
    assert_eq!(ev["diagnostics"][0]["path"], KEY);
    assert_eq!(ev["diagnostics"][0]["message"], json!(built));
    println!("C1 {s:.2} s for a mesh of {:e} cells", 300_000.0 * 200_003.0 * 48.0);
    assert!(s < 10.0, "{s} s");
}
