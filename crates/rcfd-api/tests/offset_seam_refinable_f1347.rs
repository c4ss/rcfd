// ADR 1422: the record of this file, the primary ADR of its tests.
//! F-1347 (ADR 1422): the offset-seam passage of both 120 mm fans with `c_grid_construction = "offset_seam_refinable"`: its
//! largest angle does not grow as the mesh is refined (Q), and the flow on it agrees with that on `offset_seam` (F). The limits
//! are those registered there. No validation: no measured data of these fans exist.

use rcfd_api::case::Case;
use rcfd_api::fan_case::{cgrid_spec_of, fan_of, tip_gap_problem};
use rcfd_api::mesh_preview::cell_estimate;
use rcfd_api::sim::{build_mesh, Simulation};
use rcfd_fv::FvGeometry;
use rcfd_mesh::fan::{AxialFan, Station};
use rcfd_mesh::fan_design::ComputerFan;
use rcfd_mesh::fan_offset::{build_offset_seam_mesh, build_refinable_offset_seam_mesh};
use rcfd_mesh::quality::{check_mesh, compute_metrics};
use serde_json::{json, Value};
use std::path::Path;
use std::sync::Arc;

#[path = "offset_seam_common/mod.rs"]
#[allow(dead_code)]
mod common;
use common::{dot, norm, pairs, sub, turn};

const KEYS: [&str; 9] = [
    "n_up", "n_chord", "n_down", "n_side", "n_nose", "n_core", "n_span", "n_gap", "n_bl",
];
const OLD: &str = "offset_seam";
const NEW: &str = "offset_seam_refinable";

/// Counts, growth and first cell height.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Counts([usize; 9], f64, f64);

const M: Counts = Counts([14, 40, 20, 14, 4, 2, 30, 12, 4], 1.2, 5e-5);
/// The finest mesh of ADR 1397.
const F: Counts = Counts([20, 56, 28, 20, 6, 3, 42, 17, 5], 1.2, 3.5e-5);
/// The family of ADR 1422, each mesh 1.41 times as fine as the one before.
const FAMILY: [(&str, Counts); 4] = [
    ("R1", Counts([11, 30, 16, 11, 3, 2, 23, 9, 3], 1.2752, 6.67e-5)),
    ("R2", Counts([15, 42, 22, 15, 4, 2, 32, 13, 4], 1.1876, 4.71e-5)),
    ("R3", Counts([21, 60, 30, 21, 6, 3, 45, 18, 6], 1.1292, 3.33e-5)),
    ("R4", Counts([30, 85, 42, 30, 8, 4, 64, 25, 8], 1.0897, 2.36e-5)),
];

/// M times `scale` by the rule of ADR 1417, with the growth `1.2^(1 / scale)` of ADR 1422 or a constant one.
fn scaled(scale: f64, constant_growth: bool) -> Counts {
    let round = |x: f64| (x * scale + 0.5).floor().max(1.0) as usize;
    let mut n = M.0.map(|v| round(v as f64));
    n[2] = 2 * round(M.0[2] as f64 / 2.0);
    let growth = if constant_growth {
        1.2
    } else {
        1.2_f64.powf(1.0 / scale)
    };
    Counts(
        n,
        format!("{growth:.4}").parse().unwrap(),
        format!("{:.2e}", 5e-5 / scale).parse().unwrap(),
    )
}

fn fans() -> [(&'static str, AxialFan); 2] {
    [
        ("default", ComputerFan::default().axial_fan(0, 0.03, 0.04)),
        ("rom_reference", ComputerFan::rom_reference().axial_fan(0, 0.03, 0.04)),
    ]
}

fn mesh_keys(construction: &str, f: &AxialFan, c: Counts) -> Value {
    let list = |get: fn(&Station) -> f64| -> Vec<f64> { f.stations.iter().map(get).collect() };
    let mut keys: Value = json!({
        "topology": "c_grid", "c_grid_construction": construction,
        "n_blades": f.n_blades, "r_hub": f.r_hub, "r_tip": f.r_tip, "tip_clearance": f.tip_clearance,
        "axial_extent": f.axial_extent, "z_le_root": f.z_le_root,
        "station_radius": list(|s| s.radius), "station_chord": list(|s| s.chord),
        "station_stagger": list(|s| s.stagger.to_degrees()), "station_camber": list(|s| s.camber),
        "station_camber_pos": list(|s| s.camber_pos), "station_thickness": list(|s| s.thickness),
        "station_sweep": list(|s| s.sweep), "station_lean": list(|s| s.lean),
        "growth": c.1, "first_cell_height": c.2
    });
    for (k, n) in KEYS.iter().zip(c.0) {
        keys[*k] = json!(n);
    }
    json!({"source": "generator", "generator": "axial_fan_sector", "fan": keys})
}

fn case_of(construction: &str, f: &AxialFan, c: Counts) -> Case {
    Case::from_json(&json!({"mesh": mesh_keys(construction, f, c)})).unwrap_or_else(|e| panic!("{e:?}"))
}

struct Quality {
    cells: usize,
    angle: f64,
    skewness: f64,
    across: f64,
}

/// Builds and measures; what misses rows Q1 to Q4 goes to `missed`.
fn measure(tag: &str, construction: &str, fan: &AxialFan, c: Counts, missed: &mut Vec<String>) -> Quality {
    let case = case_of(construction, fan, c);
    let build = if construction == OLD {
        build_offset_seam_mesh
    } else {
        build_refinable_offset_seam_mesh
    };
    let g = build(&fan_of(&case), &cgrid_spec_of(&case)).unwrap_or_else(|e| panic!("{tag}: {e:?}"));
    let (r, angles) = (check_mesh(&g.mesh), compute_metrics(&g.mesh).non_orthogonality);
    let worst = (0..angles.len()).fold(0, |a, b| if angles[b] > angles[a] { b } else { a });
    let at = g.cell_tags[g.mesh.owner()[worst]];
    let columns = (g.h - g.seam_nodes_from_nose.0, g.h + g.seam_nodes_from_nose.1);
    let geom = FvGeometry::new(Arc::new(g.mesh)).unwrap();
    let across = pairs(&geom, fan.sector_angle())
        .into_iter()
        .map(|(f, h, angle)| {
            let m = &geom.mesh;
            let d = sub(
                turn(m.cell_centres()[m.owner()[h]], -angle),
                m.cell_centres()[m.owner()[f]],
            );
            let s = m.face_area_vectors()[f];
            (dot(d, s) / (norm(d) * norm(s))).clamp(-1.0, 1.0).acos().to_degrees()
        })
        .fold(0.0, f64::max);
    println!(
        "{tag} {construction} {c:?}: {} cells, angle {:.2}, skewness {:.2}, across the seam {across:.2}, aspect ratio {:.0}; largest at (block, column, row, layer) {at:?}, u_s and u_p at columns {columns:?}",
        r.n_cells, r.max_non_orthogonality, r.max_skewness, r.max_aspect_ratio
    );
    for (row, value, limit) in [
        ("Q1", r.max_non_orthogonality, 70.0),
        ("Q2", r.max_skewness, 4.0),
        ("Q3", across, 70.0),
        ("Q4", r.max_aspect_ratio, 1000.0),
        ("Q4 errors", r.errors.len() as f64, 0.0),
    ] {
        if value.is_nan() || value > limit {
            missed.push(format!("{row} {tag}: {value} above {limit}"));
        }
    }
    Quality {
        cells: r.n_cells,
        angle: r.max_non_orthogonality,
        skewness: r.max_skewness,
        across,
    }
}

/// Rows Q1 to Q6 on the first `n` meshes of the family.
fn family(n: usize) {
    let mut missed = Vec::new();
    for (fan_name, fan) in fans() {
        let mut before: Option<Quality> = None;
        let mut coarsest = 0.0;
        for (q, (name, counts)) in FAMILY[..n].iter().enumerate() {
            assert_eq!(
                scaled(0.75 * 2_f64.powf(q as f64 / 2.0), false),
                *counts,
                "{name}: the rule"
            );
            let m = measure(&format!("{name} {fan_name}"), NEW, &fan, *counts, &mut missed);
            assert!(m.skewness > 0.0 && m.across > 0.0);
            match &before {
                None => {
                    coarsest = m.angle;
                    if !(40_000..=60_000).contains(&m.cells) {
                        missed.push(format!("Q5 {name} {fan_name}: {} cells", m.cells));
                    }
                }
                Some(b) => {
                    let ratio = (m.cells as f64 / b.cells as f64).cbrt();
                    let growth = m.angle - coarsest;
                    println!("Q5, Q6 {name} {fan_name}: ratio in length {ratio:.3}, growth of the angle {growth:.2}");
                    if !(1.35..=1.48).contains(&ratio) {
                        missed.push(format!("Q5 {name} {fan_name}: ratio {ratio}"));
                    }
                    if growth.is_nan() || growth > 5.0 {
                        missed.push(format!("Q6 {name} {fan_name}: the angle grows by {growth}"));
                    }
                }
            }
            if q == 3 && m.cells < 600_000 {
                missed.push(format!("Q5 {name} {fan_name}: {} cells", m.cells));
            }
            before = Some(m);
        }
    }
    assert!(missed.is_empty(), "{missed:?}");
}

#[test]
fn q_the_family_keeps_the_limits_and_its_angle() {
    family(2);
}

#[test]
#[ignore = "eight meshes up to 1.2 million cells, minutes; run once for ADR 1422 (F-1347)"]
fn q_the_whole_family_keeps_the_limits_and_its_angle() {
    family(4);
}

/// Q7 on M.
#[test]
fn q7_the_angle_of_the_default_fan_falls() {
    let mut missed = Vec::new();
    let fan = &fans()[0].1;
    let [old, new] = [OLD, NEW].map(|c| measure("Q7 M default", c, fan, M, &mut missed).angle);
    println!("Q7: {:.2} degrees less", old - new);
    if (old - new).is_nan() || old - new < 8.0 {
        missed.push(format!("Q7: {old} before, {new} now"));
    }
    assert!(missed.is_empty(), "{missed:?}");
}

/// Q7 on the finest mesh of the fan studies.
#[test]
#[ignore = "two meshes of about 300000 cells; run once for ADR 1422 (F-1347)"]
fn q7_the_finest_mesh_of_the_fan_studies() {
    let mut missed = Vec::new();
    for (name, fan) in fans() {
        let angle = measure(&format!("Q7 F {name}"), NEW, &fan, F, &mut missed).angle;
        if angle.is_nan() || angle > 62.0 {
            missed.push(format!("Q7 F {name}: {angle}"));
        }
    }
    assert!(missed.is_empty(), "{missed:?}");
}

/// W1: meshes that were not probed before the registration.
#[test]
#[ignore = "18 meshes, minutes; run once for ADR 1422 (F-1347)"]
fn w1_the_scales_between_keep_the_limits() {
    let mut missed = Vec::new();
    for (constant, scales) in [
        (false, &[0.6, 0.85, 0.95, 1.2, 1.35, 1.7][..]),
        (true, &[0.88, 1.15, 1.3]),
    ] {
        for &scale in scales {
            for (name, fan) in fans() {
                measure(
                    &format!("W1 {scale} {name}"),
                    NEW,
                    &fan,
                    scaled(scale, constant),
                    &mut missed,
                );
            }
        }
    }
    assert!(missed.is_empty(), "{missed:?}");
}

/// P1: the count before meshing, a refused option and the advice for a tight gap are those of `offset_seam`.
#[test]
fn p1_the_case_path_knows_the_construction() {
    let small = Counts([8, 24, 12, 10, 3, 1, 10, 7, 3], 1.2, 1e-4);
    for (name, fan) in fans() {
        let of = |construction: &str, c: Counts, key: &str, value: Value| {
            let mut mesh = mesh_keys(construction, &fan, c);
            mesh["fan"][key] = value;
            Case::from_json(&json!({"mesh": mesh})).unwrap_or_else(|e| panic!("{e:?}"))
        };
        let case = of(NEW, small, "growth", json!(1.2));
        let mesh = build_mesh(&case).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        assert_eq!(cell_estimate(&case), Some(mesh.n_cells() as u64), "P1 {name}: cells");
        assert_eq!(Case::parse_toml(&case.to_toml()).unwrap().to_toml(), case.to_toml());
        let refused = |construction| {
            let e = build_mesh(&of(construction, small, "c_grid_grading", json!("wake_geometric"))).unwrap_err();
            format!("{e:?}")
        };
        assert!(refused(NEW).contains("mesh.fan.c_grid_grading"), "{}", refused(NEW));
        assert_eq!(refused(NEW).replace(NEW, OLD), refused(OLD), "P1 {name}: the message");
        let tight = |construction| {
            let c = Counts([8, 24, 12, 10, 3, 1, 14, 7, 5], 1.2, 1e-4);
            tip_gap_problem(&of(construction, c, "growth", json!(1.2))).map(|d| d.message)
        };
        assert!(tight(NEW).is_some(), "P1 {name}");
        assert_eq!(tight(NEW), tight(OLD), "P1 {name}: the tip gap");
    }
}

/// The largest angles of a mesh for staggers that differ in the last digits: `1 + k 2.3e-16` for `k` in `-most..=most`.
fn last_digits(construction: &str, fan: &AxialFan, c: Counts, most: i32) -> Vec<f64> {
    let spec = cgrid_spec_of(&case_of(construction, fan, c));
    let build = if construction == OLD {
        build_offset_seam_mesh
    } else {
        build_refinable_offset_seam_mesh
    };
    (-most..=most)
        .map(|k| {
            let mut f = fan.clone();
            for s in &mut f.stations {
                s.stagger *= 1.0 + 2.3e-16 * f64::from(k);
            }
            check_mesh(&build(&f, &spec).unwrap_or_else(|e| panic!("{e:?}")).mesh).max_non_orthogonality
        })
        .collect()
}

fn spread(v: &[f64]) -> f64 {
    v.iter().fold(f64::MIN, |a, b| a.max(*b)) - v.iter().fold(f64::MAX, |a, b| a.min(*b))
}

/// The coarsest mesh of the study family of ADR 1417.
const S1: Counts = Counts([10, 21, 14, 10, 3, 1, 21, 8, 3], 1.2, 7.07e-5);

/// X1: the largest angle does not hang on the last digit of the input.
#[test]
fn x1_the_last_digit_does_not_move_the_angle() {
    let v = last_digits(NEW, &fans()[0].1, S1, 2);
    println!("X1 S1 default: {v:.4?}");
    assert!(spread(&v) <= 0.1, "X1: {v:?}");
}

#[test]
#[ignore = "76 meshes, minutes; run once for ADR 1422 (F-1347)"]
fn x1_the_last_digit_does_not_move_the_angle_of_four_meshes() {
    let mut missed = Vec::new();
    for (name, fan) in fans() {
        for (mesh, c) in [("S1", S1), ("R1", FAMILY[0].1)] {
            let v = last_digits(NEW, &fan, c, 9);
            println!("X1 {mesh} {name}: {v:.4?}");
            if spread(&v).is_nan() || spread(&v) > 0.1 {
                missed.push(format!("X1 {mesh} {name}: {}", spread(&v)));
            }
        }
    }
    assert!(missed.is_empty(), "{missed:?}");
}

/// X2, the control: with `offset_seam` the same change moves the angle of S1 by degrees. Which digits do it depends on the system.
#[test]
#[ignore = "prints 25 angles; the control of X1, a record of ADR 1422 (F-1347)"]
fn x2_the_last_digit_moves_the_angle_of_offset_seam() {
    let v = last_digits(OLD, &fans()[0].1, S1, 12);
    println!("X2 S1 default: {v:.2?}");
    assert!(spread(&v) >= 1.0, "X2: {v:?}");
}

const RHO: f64 = 1.2;
const NU: f64 = 1.5e-5;
const BLADES: f64 = 7.0;
/// Design flow of the default fan [m^3/s] (ADR 1381).
const FLOW: f64 = 0.065025;
/// Total rise of the reduced-order model [Pa], the scale of the static rise in the criterion of ADR 1397.
const MODEL_RISE: f64 = 69.32;
const ITERATIONS: usize = 3000;
const WINDOW: usize = 1000;

fn omega() -> f64 {
    3000.0 * std::f64::consts::TAU / 60.0
}

/// The design point of the default fan on mesh M: arm T of ADR 1397.
fn flow_case(construction: &str) -> Case {
    let f = ComputerFan::default();
    let r = f.r_tip + f.tip_gap;
    let cz = FLOW / (std::f64::consts::PI * (r * r - f.r_hub * f.r_hub));
    let (w, k) = (omega(), 1.5 * (0.01 * cz).powi(2));
    let length = 0.07 * 2.0 * (r - f.r_hub);
    let (ex, ey) = (format!("{w:?} [1/s] * y"), format!("-{w:?} [1/s] * x"));
    let moment = |p: &str| json!({"type": "moment", "patch": p, "direction": [0.0, 0.0, 1.0]});
    let on = |t: &str, p: &str| json!({"type": t, "patch": p});
    let case = json!({
        "title": format!("ComputerFan::default() at its design flow, one passage, {construction} (F-1347, not validated)"),
        "mesh": mesh_keys(construction, &fans()[0].1, M),
        "physics": {"nu": NU, "rho": RHO},
        "turbulence": {"model": "k_omega_sst", "wall_omega": "automatic"},
        "initial": {"velocity": [0.0, 0.0, cz], "velocity_expression_x": ex, "velocity_expression_y": ey},
        "boundaries": {
            "inlet": {
                "velocity": "fixed", "velocity_value": [0.0, 0.0, cz], "velocity_expression_x": ex,
                "velocity_expression_y": ey, "turbulence": "inlet", "turbulence_spec": "values", "k_value": k,
                "omega_value": k.sqrt() / (0.09f64.powf(0.25) * length)
            },
            "outlet": {"velocity": "zero_gradient", "pressure": "fixed"},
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
            "algorithm": "simplec", "convection": "tvd_minmod", "max_iterations": 100_000, "tolerance_u": 1e-9,
            "tolerance_p": 1e-9
        },
        "reports": {
            "m_blade": moment("blade"), "m_hub": moment("hub"), "m_shroud": moment("shroud"),
            "m_in": on("mass_flow", "inlet"), "m_out": on("mass_flow", "outlet"),
            "p_in": on("area_average", "inlet"), "p_out": on("area_average", "outlet")
        }
    });
    Case::from_json(&case).unwrap_or_else(|e| panic!("{e:?}"))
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

/// Rotor torque of the walls and balance torque of the whole fan [N m], total and static rise [Pa]; then the largest range of
/// the four over the window by the criterion of ADR 1397, the mass balance, and 1 where the residuals have grown (F-1315).
fn run(construction: &str, out: &Path) -> [f64; 7] {
    let file = out.join(format!("{construction}.json"));
    if let Ok(text) = std::fs::read_to_string(&file) {
        println!("F {construction}: read from {}", file.display());
        return serde_json::from_str(&text).unwrap();
    }
    let mut sim = Simulation::new(&flow_case(construction)).unwrap_or_else(|e| panic!("{e:?}"));
    let cz = {
        let f = ComputerFan::default();
        let r = f.r_tip + f.tip_gap;
        FLOW / (std::f64::consts::PI * (r * r - f.r_hub * f.r_hub))
    };
    let mut history: [Vec<f64>; 4] = Default::default();
    let t0 = std::time::Instant::now();
    for i in 1..=ITERATIONS {
        let st = sim.step();
        let m = |k: &str| sim.monitors.last(k).unwrap_or(f64::NAN);
        let (from, to) = (through(&sim, "inlet"), through(&sim, "outlet"));
        let values = [
            -BLADES * (m("m_blade") + m("m_hub")),
            to[2] - from[2] + BLADES * m("m_shroud"),
            to[1] - from[1],
            RHO * (m("p_out") - m("p_in") - 0.5 * cz * cz),
        ];
        assert!(
            values.iter().all(|v| v.is_finite()),
            "F {construction}: diverged at {i}"
        );
        history.iter_mut().zip(values).for_each(|(h, v)| h.push(v));
        if i % 100 == 0 {
            println!(
                "F {construction} {i}: {values:.5?}, u {:.1e} p {:.1e}, {:.0} s",
                st.res_u,
                st.res_p,
                t0.elapsed().as_secs_f64()
            );
        }
    }
    let mut result = [0.0; 7];
    for (i, h) in history.iter().enumerate() {
        let w = &h[ITERATIONS - WINDOW..];
        let mean = w.iter().sum::<f64>() / WINDOW as f64;
        let range = w.iter().fold(f64::MIN, |a, b| a.max(*b)) - w.iter().fold(f64::MAX, |a, b| a.min(*b));
        result[i] = mean;
        result[4] = result[4].max(range / if i == 3 { MODEL_RISE } else { mean.abs() });
    }
    let m = |k: &str| sim.monitors.last(k).unwrap();
    result[5] = ((m("m_in") + m("m_out")) / m("m_in")).abs();
    result[6] = f64::from(sim.residual_growth().is_some() || sim.steady_divergence().is_some());
    std::fs::create_dir_all(out).unwrap();
    std::fs::write(&file, serde_json::to_string(&result).unwrap()).unwrap();
    result
}

#[test]
#[ignore = "two flow runs of 3000 iterations, hours; run once for ADR 1422 (F-1347); F1347_OUT is the folder of the results, F1347_ONLY one construction"]
fn f_the_flow_agrees_with_that_on_the_mesh_of_today() {
    let out = std::env::var("F1347_OUT").expect("F1347_OUT");
    // one construction alone: its result stays in the folder and is read when both are compared
    if let Ok(only) = std::env::var("F1347_ONLY") {
        assert!([OLD, NEW].contains(&only.as_str()), "F1347_ONLY: {only}");
        println!("F {only}: {:?}", run(&only, Path::new(&out)));
        return;
    }
    let [old, new] = [OLD, NEW].map(|c| {
        let v = run(c, Path::new(&out));
        println!(
            "F {c}: torque {:.6} balance {:.6} N m, false part {:.2} %, total {:.3} static {:.3} Pa, efficiency {:.4}; range {:.1e}, mass {:.1e}, grown {}",
            v[0],
            v[1],
            100.0 * (v[1] - v[0]) / v[0],
            v[2],
            v[3],
            FLOW * v[2] / (v[0] * omega()),
            v[4],
            v[5],
            v[6]
        );
        v
    });
    let change = |i: usize| (new[i] - old[i]).abs() / old[i].abs();
    println!(
        "F1: torque differs by {:.2} %, total rise by {:.2} %",
        100.0 * change(0),
        100.0 * change(2)
    );
    for v in [old, new] {
        assert!(v[4] <= 5e-3 && v[6] == 0.0, "F2: not settled, {v:?}");
        assert!(v[5] <= 1e-3, "F2: mass balance {}", v[5]);
    }
    assert!(change(0) <= 0.03 && change(2) <= 0.03, "F1: {old:?} {new:?}");
}
