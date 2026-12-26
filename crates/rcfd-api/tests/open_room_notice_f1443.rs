// ADR 1580: the record of this file, the primary ADR of its tests.
//! F-1443 (ADR 1580): a steady `simplec` run whose boundary sets the pressure says once that its pressure swings and grows, and
//! names `solver.simplec_boundary_compensation`. The ignored test runs the cases of a list, `F1443_LIST`: one case file a line.

use rcfd_api::case::Case;
use rcfd_api::pressure_mode::{ModeWatch, OPEN_KEY};
use rcfd_api::runctl::{self, RunOptions, RunOutcome};
use rcfd_api::sim::Simulation;
use serde_json::{json, Value};
use std::sync::Mutex;

fn sim(c: &Value) -> Simulation {
    Simulation::new(&Case::from_json(c).unwrap_or_else(|e| panic!("{e:?}"))).unwrap_or_else(|e| panic!("{e:?}"))
}

/// Runs to the end: the outcome, the `pressure_mode` events and the run.
fn drive(sim: Simulation) -> (RunOutcome, Vec<Value>, Simulation) {
    let sim = Mutex::new(sim);
    let mut seen = Vec::new();
    let out = runctl::drive(&sim, &RunOptions::default(), &|| false, &mut |e| {
        if e["event"] == "warning" && e["kind"] == "pressure_mode" {
            seen.push(e.clone());
        }
    });
    (out, seen, sim.into_inner().unwrap())
}

/// `box20` of ADR 1570: a plane box with a jet and an equal suction in one wall and three open sides.
fn open_box() -> Value {
    let u = "if(y > 0.3 [m] && y < 0.4 [m], 1 [m/s], if(y > 0.6 [m] && y < 0.7 [m], -1 [m/s], 0 [m/s]))";
    json!({
        "mesh": {"source": "generator", "generator": "box_2d", "nx": 20, "ny": 20, "lx": 1.0, "ly": 1.0},
        "physics": {"nu": 1e-3, "rho": 1.2},
        "boundaries": {
            "xmin": {"velocity": "fixed", "velocity_expression_x": u},
            "xmax": {"bc_kind": "opening"}, "ymin": {"bc_kind": "opening"}, "ymax": {"bc_kind": "opening"}
        },
        "solver": {
            "algorithm": "simplec", "convection": "upwind", "max_iterations": 3000, "tolerance_u": 1e-9, "tolerance_p": 1e-9
        }
    })
}

/// A plane channel; `end`: the condition of its outlet.
fn channel(end: Value) -> Value {
    json!({
        "mesh": {"source": "generator", "generator": "box_2d", "nx": 40, "ny": 20, "lx": 4.0, "ly": 1.0},
        "physics": {"nu": 0.01, "rho": 1.2},
        "boundaries": {
            "xmin": {"velocity": "fixed", "velocity_value": [1.0, 0.0, 0.0]},
            "xmax": end, "ymin": {"velocity": "fixed"}, "ymax": {"velocity": "fixed"}
        },
        "solver": {
            "algorithm": "simplec", "convection": "upwind", "max_iterations": 3000, "tolerance_u": 1e-8, "tolerance_p": 1e-8
        }
    })
}

fn fixed() -> Value {
    json!({"velocity": "zero_gradient", "pressure": "fixed"})
}

#[test]
fn n1_n2_the_open_box_is_noticed_before_it_breaks_and_silent_with_the_key() {
    let (out, seen, _) = drive(sim(&open_box()));
    println!("N1: {} at {}; {seen:?}", out.state, out.iterations);
    assert_eq!(out.state, "diverged");
    assert_eq!(seen.len(), 1);
    let e = &seen[0];
    assert!(e["iteration"].as_u64().unwrap() < out.iterations as u64);
    assert!(e["growth"].as_f64().unwrap() >= 100.0 && e["since"].as_u64().unwrap() <= 12);
    assert_eq!(e["fix"], json!({"path": OPEN_KEY, "value": true}));
    let m = e["message"].as_str().unwrap();
    assert!(m.contains("solver.simplec_boundary_compensation = true"), "{m}");
    assert!(!m.contains("face_flux") && !m.contains("steep"), "{m}");

    let mut cured = open_box();
    cured["solver"]["simplec_boundary_compensation"] = json!(true);
    let (out, seen, _) = drive(sim(&cured));
    println!("N2: {} at {}; {seen:?}", out.state, out.iterations);
    assert!(out.state == "converged" && seen.is_empty());
}

#[test]
fn n5_channels_that_come_to_rest_are_silent() {
    let mut cases = vec![("fixed pressure", channel(fixed()))];
    for kind in ["pressure_outlet", "opening", "vent"] {
        cases.push((kind, channel(json!({"bc_kind": kind}))));
    }
    let mut second = channel(fixed());
    second["solver"]["convection"] = json!("linear_upwind");
    cases.push(("linear_upwind", second));
    for (name, case) in &cases {
        let start = sim(case);
        assert!(start.uncompensated_simplec(false), "{name}: the notice can come");
        let (out, seen, _) = drive(start);
        println!("N5 {name}: {} at {}; {seen:?}", out.state, out.iterations);
        assert!(out.state == "converged" && seen.is_empty(), "{name}");
    }
    // goes on from its own converged state with a sharper tolerance
    let (_, _, rest) = drive(sim(&cases[0].1));
    let file = std::env::temp_dir().join(format!("rcfd-f1443-{}.rcfd", std::process::id()));
    rest.save_checkpoint(&file).unwrap();
    let mut on = channel(fixed());
    on["solver"]["tolerance_u"] = json!(1e-11);
    on["solver"]["tolerance_p"] = json!(1e-11);
    let mut on = sim(&on);
    on.load_checkpoint(&file).unwrap();
    std::fs::remove_file(&file).unwrap();
    let (out, seen, _) = drive(on);
    println!("N5 goes on: {} at {}; {seen:?}", out.state, out.iterations);
    assert!(out.state == "converged" && seen.is_empty());
}

#[test]
fn only_simplec_without_the_key_and_with_a_set_pressure_can_be_noticed() {
    let with = |key: &str, v: Value| {
        let mut c = channel(fixed());
        c["solver"][key] = v;
        sim(&c)
    };
    assert!(!with("simplec_boundary_compensation", json!(true)).uncompensated_simplec(false));
    assert!(!with("algorithm", json!("simple")).uncompensated_simplec(false));
    let closed = channel(json!({"velocity": "fixed", "velocity_value": [1.0, 0.0, 0.0]}));
    assert!(!sim(&closed).uncompensated_simplec(false));
    let mut periodic = channel(fixed());
    periodic["mesh"]["periodic_x"] = json!(true);
    let b = periodic["boundaries"].as_object_mut().unwrap();
    b.remove("xmin");
    b.remove("xmax");
    let periodic = sim(&periodic);
    assert!(periodic.uncompensated_simplec(true) && !periodic.uncompensated_simplec(false));
}

/// A pressure that swings and grows by 30 % an iteration, on ramps of 20 and 60 degrees.
#[test]
fn n6_the_mesh_and_the_boundary_choose_the_words() {
    let ramp = |angle: f64| {
        let mut c = channel(fixed());
        c["mesh"] = json!({
            "source": "generator", "generator": "wedge_2d", "nx": 40, "ny": 20, "lx": 4.0,
            "ly": 3.5 * angle.to_radians().tan() + 1.0, "ramp_angle": angle, "ramp_start": 0.5
        });
        sim(&c)
    };
    for (angle, open, face_flux, want) in [
        (20.0, false, false, None),
        (20.0, true, false, Some(OPEN_KEY)),
        (60.0, true, false, Some("solver.velocity_correction")),
        (60.0, true, true, Some(OPEN_KEY)),
    ] {
        let s = ramp(angle);
        let mut w = ModeWatch::default();
        (w.open, w.face_flux) = (open, face_flux);
        let mut p = vec![0.0; s.geom.n_cells()];
        let said = (1..=100).filter(|n| {
            p.iter_mut()
                .enumerate()
                .for_each(|(c, p)| *p += (1.0 + c as f64) * (-1.3f64).powi(*n));
            w.observe(*n as usize, &p, &s.geom)
        });
        let times = said.count();
        let fix = w.found().map(|n| n.to_json()["fix"]["path"].clone());
        println!("N6 {angle} {open} {face_flux}: {:?}", w.found());
        assert_eq!(fix, want.map(|k| json!(k)), "{angle} {open} {face_flux}");
        assert_eq!(times, usize::from(want.is_some()));
        if angle == 60.0 && !face_flux {
            assert_eq!(
                w.found().unwrap().iteration,
                39,
                "as without an open boundary (ADR 1421)"
            );
        }
    }
}

/// The seam of a periodic mesh is no place that helps: the nearest other patch is named.
#[test]
fn n10_the_patch_named_is_not_a_seam() {
    let mut c = channel(fixed());
    c["mesh"]["periodic_y"] = json!(true);
    let b = c["boundaries"].as_object_mut().unwrap();
    b.remove("ymin");
    b.remove("ymax");
    let s = sim(&c);
    let mut w = ModeWatch::default();
    w.open = true;
    let mut p = vec![0.0; s.geom.n_cells()];
    let said = (1..=100).any(|n| {
        p.iter_mut()
            .enumerate()
            .for_each(|(c, p)| *p += (1.0 + c as f64) * (-1.3f64).powi(n));
        w.observe(n as usize, &p, &s.geom)
    });
    // cell 799 is the corner: its centre is 0.025 m from the seam `ymax` and 0.05 m from the outlet
    let n = w.found().unwrap();
    assert!(said && n.cell == 799);
    assert_eq!(n.patch.as_deref(), Some("xmax"));
}

#[test]
#[ignore = "N5 of ADR 1580: the shipped cases, one file a line in F1443_LIST"]
fn n5_cases_of_a_list() {
    for file in std::fs::read_to_string(std::env::var("F1443_LIST").unwrap())
        .unwrap()
        .lines()
    {
        let t0 = std::time::Instant::now();
        let case = Case::load(std::path::Path::new(file)).unwrap_or_else(|e| panic!("{file}: {e:?}"));
        let start = Simulation::new(&case).unwrap_or_else(|e| panic!("{file}: {e:?}"));
        let can = start.uncompensated_simplec(false);
        let (out, seen, _) = drive(start);
        println!(
            "N5 {file}: {} at {}, can be noticed {can}, notices {seen:?}, {:.0} s",
            out.state,
            out.iterations,
            t0.elapsed().as_secs_f64()
        );
    }
}
