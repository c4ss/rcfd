// ADR 1470: the record of this file, the primary ADR of its tests.
//! F-1379 (ADR 1470): the small 120 mm fan on a mesh of `offset_seam_refinable` and on one of `offset_seam_settled` with the same
//! counts, on Windows and on Linux. No validation: no measured data of this fan exist. In the suite: the cases (P1) and the rules
//! (P2). Ignored: one flow run (`F1379_RUN` is the construction, `F1379_OUT` the folder of its results, `F1379_ITER` the length of
//! each part) and the comparison of the four runs, whose results lie in `F1379_RESULTS`.
//!
//! The case and the criterion are those of `fan_radial_outlet_f1338.rs`, which is not edited.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_mesh::fan::Station;
use rcfd_mesh::fan_design::ComputerFan;
use rcfd_mesh::quality::check_mesh;
use rcfd_post::remap::RemapMethod;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Instant;

const RHO: f64 = 1.2;
const NU: f64 = 1.5e-5;
const RPM: f64 = 3000.0;
const BLADES: f64 = 7.0;
/// Volume flow of the whole fan [m^3/s], and the total rise of the reduced-order model there [Pa], the scale of the static rise.
const FLOW: f64 = 0.018_368_35;
const SCALE: f64 = 32.6437;
/// Iterations over which a run has to stand still, and the length of each part of a run.
const WINDOW: usize = 1000;
const LENGTH: usize = 3000;
/// Largest range of the torque over the window, and of the static rise as a share of [`SCALE`].
const RANGE: f64 = 5e-3;

const KEYS: [&str; 9] = [
    "n_up", "n_chord", "n_down", "n_side", "n_nose", "n_core", "n_span", "n_gap", "n_bl",
];
/// Mesh A of ADR 1427.
const COUNTS: [usize; 9] = [8, 28, 16, 8, 4, 2, 20, 12, 4];
const TODAY: &str = "offset_seam_refinable";
const SETTLED: &str = "offset_seam_settled";

fn omega() -> f64 {
    RPM * std::f64::consts::TAU / 60.0
}

/// One part of a run: the construction, and `U` (`upwind`) or `T` (`tvd_minmod`).
#[derive(Clone, Copy)]
struct Run<'a> {
    construction: &'a str,
    part: &'a str,
}

impl Run<'_> {
    /// Axial speed of the inflow [m/s].
    fn inflow(&self) -> f64 {
        let f = ComputerFan::rom_reference();
        let r = f.r_tip + f.tip_gap;
        FLOW / (std::f64::consts::PI * (r * r - f.r_hub * f.r_hub))
    }

    fn mesh_keys(&self) -> Value {
        let f = ComputerFan::rom_reference().axial_fan(0, 0.03, 0.04);
        let list = |get: fn(&Station) -> f64| -> Vec<f64> { f.stations.iter().map(get).collect() };
        let mut keys = json!({
            "topology": "c_grid", "c_grid_construction": self.construction,
            "n_blades": f.n_blades, "r_hub": f.r_hub, "r_tip": f.r_tip, "tip_clearance": f.tip_clearance,
            "axial_extent": f.axial_extent, "z_le_root": f.z_le_root,
            "station_radius": list(|s| s.radius), "station_chord": list(|s| s.chord),
            "station_stagger": list(|s| s.stagger.to_degrees()), "station_camber": list(|s| s.camber),
            "station_camber_pos": list(|s| s.camber_pos), "station_thickness": list(|s| s.thickness),
            "station_sweep": list(|s| s.sweep), "station_lean": list(|s| s.lean),
            "first_cell_height": 5e-5, "growth": 1.2
        });
        for (k, n) in KEYS.iter().zip(COUNTS) {
            keys[*k] = json!(n);
        }
        keys
    }

    fn case_text(&self) -> String {
        let (w, cz) = (omega(), self.inflow());
        let f = ComputerFan::rom_reference();
        let k = 1.5 * (0.01 * cz).powi(2);
        let length = 0.07 * 2.0 * (f.r_tip + f.tip_gap - f.r_hub);
        let (ex, ey) = (format!("{w:?} [1/s] * y"), format!("-{w:?} [1/s] * x"));
        let moment = |p: &str| json!({"type": "moment", "patch": p, "direction": [0.0, 0.0, 1.0]});
        let on = |t: &str, p: &str| json!({"type": t, "patch": p});
        let scheme = if self.part == "T" { "tvd_minmod" } else { "upwind" };
        let c = json!({
            "title": format!("rom_reference at {FLOW} m^3/s and {RPM} rpm, one passage, {} (F-1379, not validated)", self.construction),
            "mesh": {"source": "generator", "generator": "axial_fan_sector", "fan": self.mesh_keys()},
            "physics": {"nu": NU, "rho": RHO},
            "turbulence": {"model": "k_omega_sst"},
            "initial": {"velocity": [0.0, 0.0, cz], "velocity_expression_x": ex, "velocity_expression_y": ey},
            "boundaries": {
                "inlet": {
                    "velocity": "fixed", "velocity_value": [0.0, 0.0, cz], "velocity_expression_x": ex,
                    "velocity_expression_y": ey, "turbulence": "inlet", "turbulence_spec": "values", "k_value": k,
                    "omega_value": k.sqrt() / (0.09f64.powf(0.25) * length)
                },
                "outlet": {
                    "bc_kind": "radial_equilibrium_outlet", "radial_reference": "area_average", "bc_pressure": 0.0,
                    "radial_frame_rate": w
                },
                "hub": {"velocity": "fixed"},
                "blade": {"velocity": "fixed"},
                "shroud": {
                    "velocity": "moving_wall", "wall_rotation_rate": -w, "wall_velocity_projection": "tangential",
                    "turbulence": "wall"
                }
            },
            "sources": {"frame": {
                "type": "rotating_frame", "rotation_axis": [0.0, 0.0, 1.0], "angular_velocity": w, "centrifugal": true
            }},
            "solver": {
                "algorithm": "simplec", "convection": scheme, "max_iterations": 100_000, "tolerance_u": 1e-9, "tolerance_p": 1e-9
            },
            "reports": {
                "m_blade": moment("blade"), "m_hub": moment("hub"), "m_shroud": moment("shroud"),
                "m_in": on("mass_flow", "inlet"), "m_out": on("mass_flow", "outlet"),
                "p_in": on("area_average", "inlet"), "p_out": on("area_average", "outlet"),
                "yp_blade": {"type": "y_plus", "patch": "blade", "statistic": "max"}
            }
        });
        Case::from_json(&c).unwrap_or_else(|e| panic!("{e:?}")).to_toml()
    }
}

fn largest(x: &[f64]) -> f64 {
    x.iter().fold(f64::NEG_INFINITY, |a, b| a.max(*b))
}

fn range(x: &[f64]) -> f64 {
    largest(x) + largest(&x.iter().map(|v| -v).collect::<Vec<_>>())
}

fn mean(x: &[f64]) -> f64 {
    x.iter().sum::<f64>() / x.len() as f64
}

/// Flow, mass-averaged absolute total pressure [Pa] and flux of angular momentum [N m] of the whole fan through a patch, in +z,
/// and the share of the flow that goes the other way.
fn through(sim: &Simulation, patch: &str) -> [f64; 4] {
    let g = &sim.geom;
    let (cf, sf) = (g.mesh.face_centres(), g.mesh.face_area_vectors());
    let ub = sim.velocity().boundary_values(g);
    let pb = sim.boundary_field("p").unwrap();
    let phi = sim.flux();
    let (mut q, mut e, mut l, mut back) = (0.0, 0.0, 0.0, 0.0);
    for f in g.mesh.patch(patch).unwrap().faces() {
        let b = f - g.n_internal;
        let s = phi[f] * sf[f][2].signum();
        let (x, w) = (cf[f], ub[b]);
        let c = [w[0] - omega() * x[1], w[1] + omega() * x[0], w[2]];
        q += s;
        e += s * (pb[b] + 0.5 * (c[0] * c[0] + c[1] * c[1] + c[2] * c[2]));
        l += s * (x[0] * c[1] - x[1] * c[0]);
        back += (-s).max(0.0);
    }
    [BLADES * q, RHO * e / q, BLADES * RHO * l, back / q]
}

/// Every setting of a case with its path.
fn flat(at: &str, v: &Value, out: &mut BTreeMap<String, Value>) {
    match v {
        Value::Object(o) => o.iter().for_each(|(k, v)| flat(&format!("{at}.{k}"), v, out)),
        v => {
            out.insert(at.trim_start_matches('.').to_string(), v.clone());
        }
    }
}

/// One row per iteration: the larger residual, torque [N m], total and static rise [Pa].
type History = Vec<[f64; 4]>;

fn column(h: &[[f64; 4]], c: usize) -> Vec<f64> {
    h.iter().map(|r| r[c]).collect()
}

/// Whether the last [`WINDOW`] iterations stand still.
fn settled(h: &History) -> bool {
    let w = &h[h.len().saturating_sub(WINDOW)..];
    let (t, r) = (column(w, 1), column(w, 3));
    h.len() >= 2 * WINDOW
        && largest(&column(w, 0)) <= 1e-4
        && range(&t) / mean(&t).abs() <= RANGE
        && range(&r) / SCALE <= RANGE
}

/// The first iteration after which torque and static rise stay near their last values.
fn at_rest(h: &History) -> usize {
    let end = h[h.len() - 1];
    let near = |r: &[f64; 4]| (r[1] / end[1] - 1.0).abs() <= RANGE && (r[3] - end[3]).abs() / SCALE <= RANGE;
    h.iter().rposition(|r| !near(r)).map_or(1, |i| i + 2)
}

/// What one part of a run gives: torque [N m], total and static rise [Pa].
type Values = [f64; 3];

/// F1: whether two constructions agree within a tenth of the discretisation error.
fn agree(a: Values, b: Values) -> bool {
    (a[0] / b[0] - 1.0).abs() <= 1.6e-3 && (a[1] / b[1] - 1.0).abs() <= 6.4e-3 && (a[2] - b[2]).abs() <= 0.27
}

/// The largest difference of two runs: torque and total rise as shares, the static rise as a share of [`SCALE`].
fn apart(a: Values, b: Values) -> f64 {
    let share = |i: usize| (a[i] / b[i] - 1.0).abs();
    share(0).max(share(1)).max((a[2] - b[2]).abs() / SCALE)
}

/// F2.
fn same_on_both(a: Values, b: Values) -> bool {
    apart(a, b) <= 1e-4
}

/// F3: whether the control differs by enough more.
fn control_differs(control: f64, settled: f64) -> bool {
    control >= 10.0 * settled
}

#[test]
fn p1_the_two_cases_differ_in_the_construction_only() {
    for part in ["U", "T"] {
        let of = |construction: &str| {
            let text = Run { construction, part }.case_text();
            let c = Case::parse_toml(&text).unwrap_or_else(|e| panic!("{e:?}"));
            assert_eq!(c.to_toml(), text);
            let mut all = BTreeMap::new();
            flat("", &c.tree.to_json(), &mut all);
            all
        };
        let (a, b) = (of(TODAY), of(SETTLED));
        assert!(a.keys().eq(b.keys()));
        let differ: Vec<&str> = a
            .iter()
            .filter(|(k, v)| b[*k] != **v)
            .map(|(k, _)| k.as_str())
            .collect();
        assert_eq!(differ, ["mesh.fan.c_grid_construction", "title"], "P1 {part}");
        assert_eq!(b["mesh.fan.c_grid_construction"], SETTLED);
        for (k, n) in KEYS.iter().zip(COUNTS) {
            assert_eq!(b[&format!("mesh.fan.{k}")], n, "P1 {k}");
        }
        assert_eq!(
            b["solver.convection"],
            if part == "U" { "upwind" } else { "tvd_minmod" }
        );
    }
}

#[test]
fn p2_the_rules_on_made_up_numbers() {
    let run = |torque: &dyn Fn(f64) -> f64, res: f64| -> History {
        (0..LENGTH)
            .map(|n| [res, 3e-3 * torque(n as f64), 30.0, 16.0])
            .collect()
    };
    let swings = |n: f64| 1.0 + 0.005 * (std::f64::consts::TAU * n / 53.0).sin();
    assert!(settled(&run(&|_| 1.0, 1e-6)));
    assert!(
        !settled(&run(&|_| 1.0, 2e-4)) && !settled(&run(&|n| 1.0 + 1e-5 * n, 1e-6)) && !settled(&run(&swings, 1e-6))
    );
    // a step at iteration 1200 is over from iteration 1201 on
    let late = run(&|n| if n < 1200.0 { 1.1 } else { 1.0 }, 1e-6);
    assert_eq!((at_rest(&late), at_rest(&run(&|_| 1.0, 1e-6))), (1201, 1));
    let drifts = run(&|n| 1.0 + 1e-4 * n, 1e-6);
    assert!(at_rest(&drifts) > LENGTH - 100, "{}", at_rest(&drifts));
    let v: Values = [3e-3, 30.0, 16.0];
    let with = |i: usize, change: f64| {
        let mut a = v;
        a[i] += change;
        a
    };
    for (i, limit) in [(0, 1.6e-3 * v[0]), (1, 6.4e-3 * v[1]), (2, 0.27)] {
        for sign in [1.0, -1.0] {
            assert!(
                agree(with(i, 0.99 * sign * limit), v) && !agree(with(i, 1.01 * sign * limit), v),
                "F1 {i}"
            );
        }
    }
    for (i, limit) in [(0, 1e-4 * v[0]), (1, 1e-4 * v[1]), (2, 1e-4 * SCALE)] {
        assert!(
            same_on_both(with(i, 0.99 * limit), v) && !same_on_both(with(i, 1.01 * limit), v),
            "F2 {i}"
        );
    }
    assert!(control_differs(1.01e-4, 1e-5) && !control_differs(0.99e-4, 1e-5));
}

/// Runs one part and writes its table; the values of the last window.
fn march(sim: &mut Simulation, r: Run, iterations: usize, out: &Path) -> Value {
    let cz = r.inflow();
    let tag = format!("{}-{}-{}", std::env::consts::OS, r.construction, r.part);
    let mut h = History::new();
    let mut csv = String::from("iteration,residual,torque,total,static\n");
    let t0 = Instant::now();
    for i in 1..=iterations {
        let st = sim.step();
        let m = |k: &str| sim.monitors.last(k).unwrap_or(f64::NAN);
        let row = [
            st.res_u.max(st.res_p),
            -BLADES * (m("m_blade") + m("m_hub")),
            through(sim, "outlet")[1] - through(sim, "inlet")[1],
            RHO * (m("p_out") - m("p_in") - 0.5 * cz * cz),
        ];
        assert!(row.iter().all(|v| v.is_finite()), "{tag} {i}: {row:?}");
        csv += &format!("{i},{:e},{:e},{:e},{:e}\n", row[0], row[1], row[2], row[3]);
        h.push(row);
        if i % 200 == 0 {
            println!(
                "{tag} {i}: torque {:.6e} N m, total {:.4} static {:.4} Pa, residual {:.1e}",
                row[1], row[2], row[3], row[0]
            );
        }
    }
    let seconds = t0.elapsed().as_secs_f64() / iterations as f64;
    std::fs::write(out.join(format!("{tag}.csv")), csv).unwrap();
    let w = &h[h.len().saturating_sub(WINDOW)..];
    let m = |k: &str| sim.monitors.last(k).unwrap_or(f64::NAN);
    json!({
        "values": [mean(&column(w, 1)), mean(&column(w, 2)), mean(&column(w, 3))],
        "settled": settled(&h), "at_rest": at_rest(&h), "seconds": seconds, "residual": largest(&column(w, 0)),
        "range": [range(&column(w, 1)) / mean(&column(w, 1)), range(&column(w, 3)) / SCALE],
        "mass": (m("m_in") + m("m_out")).abs() / m("m_in").abs()
    })
}

#[test]
#[ignore = "two flow runs of 3000 iterations, about an hour; one of the four runs of ADR 1470 (F-1379)"]
fn run_one_construction() {
    let construction = std::env::var("F1379_RUN").expect("F1379_RUN");
    assert!([TODAY, SETTLED].contains(&construction.as_str()), "{construction}");
    let iterations = std::env::var("F1379_ITER").map_or(LENGTH, |v| v.parse().unwrap());
    let out = PathBuf::from(std::env::var("F1379_OUT").expect("F1379_OUT"));
    std::fs::create_dir_all(&out).unwrap();
    let construction = construction.as_str();
    let mut result = json!({});
    let restart = out.join("U.rcfd");
    for part in ["U", "T"] {
        let r = Run { construction, part };
        let t0 = Instant::now();
        let mut sim = Simulation::new(&Case::parse_toml(&r.case_text()).unwrap()).unwrap_or_else(|e| panic!("{e:?}"));
        let q = check_mesh(&sim.geom.mesh);
        result["mesh"] = json!({
            "hash": format!("{:016x}", sim.geom.mesh.content_hash()), "cells": q.n_cells, "angle": q.max_non_orthogonality,
            "skewness": q.max_skewness, "seconds_to_set_up": t0.elapsed().as_secs_f64()
        });
        if part == "T" {
            sim.restart_from(&restart, RemapMethod::Gradient, None).unwrap();
        }
        result[part] = march(&mut sim, r, iterations, &out);
        if part == "U" {
            sim.save_restart(&restart).unwrap();
        }
    }
    println!("RESULT {} {construction}: {result}", std::env::consts::OS);
    let file = out.join(format!("{}-{construction}.json", std::env::consts::OS));
    std::fs::write(file, serde_json::to_string_pretty(&result).unwrap()).unwrap();
}

#[test]
#[ignore = "reads the four results of ADR 1470 (F-1379) from F1379_RESULTS"]
fn f_the_four_runs_agree() {
    let dir = PathBuf::from(std::env::var("F1379_RESULTS").expect("F1379_RESULTS"));
    let read = |os: &str, construction: &str| -> Value {
        let file = dir.join(format!("{os}-{construction}.json"));
        serde_json::from_str(&std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("{file:?}: {e}"))).unwrap()
    };
    let mut missed = Vec::new();
    let of = |v: &Value, part: &str| -> Values { serde_json::from_value(v[part]["values"].clone()).unwrap() };
    let [rl, sl, rw, sw] = [
        ("linux", TODAY),
        ("linux", SETTLED),
        ("windows", TODAY),
        ("windows", SETTLED),
    ]
    .map(|(os, c)| {
        let v = read(os, c);
        println!("{os} {c}: {v}");
        v
    });
    for part in ["U", "T"] {
        for (name, v) in [("RL", &rl), ("SL", &sl), ("RW", &rw), ("SW", &sw)] {
            let mass = v[part]["mass"].as_f64().unwrap_or(f64::NAN);
            if v[part]["settled"] != true || mass.is_nan() || mass > 1e-3 {
                missed.push(format!("R1 {name} {part}"));
            }
        }
        for (name, a, b) in [("Linux", &sl, &rl), ("Windows", &sw, &rw)] {
            let (a, b) = (of(a, part), of(b, part));
            println!(
                "F1 {part} {name}: torque {:+.4} %, total {:+.4} %, static {:+.4} Pa",
                100.0 * (a[0] / b[0] - 1.0),
                100.0 * (a[1] / b[1] - 1.0),
                a[2] - b[2]
            );
            if !agree(a, b) {
                missed.push(format!("F1 {part} {name}"));
            }
        }
        let (settled, control) = (apart(of(&sw, part), of(&sl, part)), apart(of(&rw, part), of(&rl, part)));
        println!("F2 F3 {part}: Windows against Linux {settled:.2e}, control {control:.2e}");
        if !same_on_both(of(&sw, part), of(&sl, part)) {
            missed.push(format!("F2 {part}: {settled}"));
        }
        if !control_differs(control, settled) {
            missed.push(format!("F3 {part}: {control} against {settled}"));
        }
    }
    assert!(missed.is_empty(), "{missed:?}");
}
