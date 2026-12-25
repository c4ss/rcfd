// ADR 1423: the record of this file, the primary ADR of its tests.
//! F-1344 (ADR 1423): how far the pressure rise of the 120 mm fan of the library depends on the mesh, on the family N1 to
//! N4 (`offset_seam_refinable`, amendment 2) and before it S1, S2, S3 (`offset_seam`, ADR 1417), with `tvd_minmod` and an outlet in radial equilibrium. No validation: no measured data of this fan exist. In the
//! suite: the cases (P1), the meshes (P2, P3), the grid convergence index (P4) and the criterion with its stop (P5). Heavy and
//! ignored: the finest meshes of both families, and the flow runs, one test that reads its run from the environment:
//!
//! `F1344_RUN` (mesh/arm/outlet, as `S2/T/radial`), `F1344_START` (`upwind`, `rest` or a restart file), `F1344_BEFORE`
//! (iterations of the parts before, with a restart file), `F1344_ITER`, `F1344_MINUTES` (the run stops itself), `F1344_OUT`
//! (folder of the case files, the tables of every iteration and the restart files).

use rcfd_api::case::Case;
use rcfd_api::sim::{build_mesh, Simulation};
use rcfd_mesh::fan::Station;
use rcfd_mesh::fan_design::ComputerFan;
use rcfd_mesh::quality::check_mesh;
use rcfd_post::remap::RemapMethod;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::PathBuf;
use std::time::Instant;

const RHO: f64 = 1.2;
const NU: f64 = 1.5e-5;
const RPM: f64 = 3000.0;
const BLADES: f64 = 7.0;
/// Volume flow of the whole fan [m^3/s].
const FLOW: f64 = 0.065025;
/// Iterations over which a run has to stand still, the least length of a run that can be judged, the length at which a settled
/// run stops, and the longest.
const WINDOW: usize = 1000;
const LEAST: usize = 2000;
const LOOK: usize = 3000;
const LONGEST: usize = 6000;
/// Largest range over the window: of the mean, and for the static rise of the total rise of the reduced-order model [Pa].
const RANGE: f64 = 5e-3;
const MODEL_RISE: f64 = 69.32;
/// Ten times the tip speed.
const FASTEST: f64 = 180.0;

fn omega() -> f64 {
    RPM * std::f64::consts::TAU / 60.0
}

/// One run of ADR 1423.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Run<'a> {
    mesh: &'a str,
    arm: &'a str,
    outlet: &'a str,
}

impl<'a> Run<'a> {
    fn parse(s: &'a str) -> Run<'a> {
        let v: Vec<&str> = s.split('/').collect();
        assert_eq!(v.len(), 3, "{s}: mesh/arm/outlet");
        Run {
            mesh: v[0],
            arm: v[1],
            outlet: v[2],
        }
    }

    fn tag(&self) -> String {
        format!("{}-{}-{}", self.mesh, self.arm, self.outlet)
    }

    /// Axial speed of the inflow [m/s].
    fn inflow(&self) -> f64 {
        let f = ComputerFan::default();
        let r = f.r_tip + f.tip_gap;
        FLOW / (std::f64::consts::PI * (r * r - f.r_hub * f.r_hub))
    }

    fn mesh_keys(&self) -> Value {
        // the second construction, with a stack of wall layers of about the same height on every mesh
        let refined = self.mesh.starts_with('N');
        let (counts, first) = match self.mesh {
            "N1" => ([10, 21, 14, 10, 3, 1, 21, 8, 3], 7.07e-5),
            "N2" => ([14, 30, 20, 14, 4, 2, 30, 12, 4], 5e-5),
            "N3" => ([20, 42, 28, 20, 6, 3, 42, 17, 6], 3.54e-5),
            "N4" => ([28, 60, 40, 28, 8, 4, 60, 24, 8], 2.5e-5),
            "NX" => ([20, 42, 28, 14, 6, 2, 30, 12, 4], 5e-5),
            "NY" => ([14, 30, 20, 20, 4, 3, 30, 12, 4], 5e-5),
            "NZ" => ([14, 30, 20, 14, 4, 2, 42, 17, 4], 5e-5),
            "S1" => ([10, 21, 14, 10, 3, 1, 21, 8, 3], 7.07e-5),
            "S2" => ([14, 30, 20, 14, 4, 2, 30, 12, 4], 5e-5),
            "S3" => ([20, 42, 28, 20, 6, 3, 42, 17, 6], 3.54e-5),
            // mesh M of ADR 1397
            "M" => ([14, 40, 20, 14, 4, 2, 30, 12, 4], 5e-5),
            // S2 with the counts of S3 in one direction: along the flow, across the passage, along the span
            "X" => ([20, 42, 28, 14, 6, 2, 30, 12, 4], 5e-5),
            "Y" => ([14, 30, 20, 20, 4, 3, 30, 12, 4], 5e-5),
            "Z" => ([14, 30, 20, 14, 4, 2, 42, 17, 4], 5e-5),
            m => panic!("unknown mesh {m}"),
        };
        let growth = match self.mesh {
            "N1" => 1.2942,
            "N3" => 1.1376,
            "N4" => 1.0954,
            _ => 1.2,
        };
        let f = ComputerFan::default().axial_fan(0, 0.03, 0.04);
        let list = |get: fn(&Station) -> f64| -> Vec<f64> { f.stations.iter().map(get).collect() };
        let mut keys = json!({
            "n_blades": f.n_blades, "r_hub": f.r_hub, "r_tip": f.r_tip, "tip_clearance": f.tip_clearance,
            "axial_extent": f.axial_extent, "z_le_root": f.z_le_root,
            "station_radius": list(|s| s.radius), "station_chord": list(|s| s.chord),
            "station_stagger": list(|s| s.stagger.to_degrees()), "station_camber": list(|s| s.camber),
            "station_camber_pos": list(|s| s.camber_pos), "station_thickness": list(|s| s.thickness),
            "station_sweep": list(|s| s.sweep), "station_lean": list(|s| s.lean),
            "first_cell_height": first, "topology": "c_grid", "c_grid_construction": if refined { "offset_seam_refinable" } else { "offset_seam" }, "growth": growth
        });
        let names = [
            "n_up", "n_chord", "n_down", "n_side", "n_nose", "n_core", "n_span", "n_gap", "n_bl",
        ];
        for (k, n) in names.iter().zip(counts) {
            keys[*k] = json!(n);
        }
        keys
    }

    fn solver(&self) -> Value {
        let mut s = json!({
            "algorithm": "simplec", "convection": "upwind", "max_iterations": 100_000, "tolerance_u": 1e-9, "tolerance_p": 1e-9
        });
        match self.arm {
            "U" => {}
            "T" => s["convection"] = json!("tvd_minmod"),
            "L" => {
                s["convection"] = json!("linear_upwind");
                s["linear_upwind_limiter"] = json!("barth_jespersen");
            }
            n => panic!("unknown arm {n}"),
        }
        s
    }

    fn outlet(&self) -> Value {
        match self.outlet {
            "radial" => json!({
                "bc_kind": "radial_equilibrium_outlet", "radial_reference": "area_average", "bc_pressure": 0.0,
                "radial_frame_rate": omega()
            }),
            // that of ADR 1397
            "uniform" => json!({"velocity": "zero_gradient", "pressure": "fixed"}),
            n => panic!("unknown outlet {n}"),
        }
    }

    /// The text of the case file.
    fn case_text(&self) -> String {
        let (w, cz, f) = (omega(), self.inflow(), ComputerFan::default());
        let k = 1.5 * (0.01 * cz).powi(2);
        let length = 0.07 * 2.0 * (f.r_tip + f.tip_gap - f.r_hub);
        let (ex, ey) = (format!("{w:?} [1/s] * y"), format!("-{w:?} [1/s] * x"));
        let moment = |p: &str| json!({"type": "moment", "patch": p, "direction": [0.0, 0.0, 1.0]});
        let on = |t: &str, p: &str| json!({"type": t, "patch": p});
        let case = json!({
            "title": format!("ComputerFan::default() at {FLOW} m^3/s and {RPM} rpm, one passage, {} (F-1344, not validated)", self.tag()),
            "mesh": {"source": "generator", "generator": "axial_fan_sector", "fan": self.mesh_keys()},
            "physics": {"nu": NU, "rho": RHO},
            "turbulence": {
                "model": "k_omega_sst", "wall_omega": "automatic"
            },
            "initial": {"velocity": [0.0, 0.0, cz], "velocity_expression_x": ex, "velocity_expression_y": ey},
            "boundaries": {
                "inlet": {
                    "velocity": "fixed", "velocity_value": [0.0, 0.0, cz], "velocity_expression_x": ex,
                    "velocity_expression_y": ey, "turbulence": "inlet", "turbulence_spec": "values", "k_value": k,
                    "omega_value": k.sqrt() / (0.09f64.powf(0.25) * length)
                },
                "outlet": self.outlet(),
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
            "solver": self.solver(),
            "reports": {
                "m_blade": moment("blade"), "m_hub": moment("hub"), "m_shroud": moment("shroud"),
                "m_in": on("mass_flow", "inlet"), "m_out": on("mass_flow", "outlet"),
                "p_in": on("area_average", "inlet"), "p_out": on("area_average", "outlet"),
                "yp_blade": {"type": "y_plus", "patch": "blade", "statistic": "max"},
                "yp_mean": {"type": "y_plus", "patch": "blade", "statistic": "average"}
            }
        });
        Case::from_json(&case)
            .unwrap_or_else(|e| panic!("{}: {e:?}", self.tag()))
            .to_toml()
    }

    fn case(&self) -> Case {
        Case::parse_toml(&self.case_text()).unwrap_or_else(|e| panic!("{}: {e:?}", self.tag()))
    }
}

/// What the criterion looks at, one entry per iteration: rotor torque of the walls, balance torque [N m], total rise and static
/// rise [Pa].
type Monitors = [Vec<f64>; 4];

/// Mean and range over the window.
fn window(x: &[f64]) -> (f64, f64) {
    let w = &x[x.len().saturating_sub(WINDOW)..];
    let (lo, hi) = w
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(*v), b.max(*v)));
    (w.iter().sum::<f64>() / w.len() as f64, hi - lo)
}

/// The verdict of ADR 1397 after `before` earlier iterations; `grown`: the message of F-1315 stands at the end.
fn verdict(h: &Monitors, stop: &str, grown: bool, before: usize) -> (&'static str, String) {
    if stop == "diverged" {
        return ("diverged", String::new());
    }
    if stop == "converged" {
        return ("settled", "residuals below the tolerance".into());
    }
    let n = h[0].len();
    if n + before < LEAST || n < WINDOW {
        return ("not settled", format!("only {n} iterations after {before}"));
    }
    let mut ranges = [0.0; 4];
    for (i, x) in h.iter().enumerate() {
        let (mean, range) = window(x);
        ranges[i] = range / if i == 3 { MODEL_RISE } else { mean.abs() };
    }
    let ok = !grown && ranges.iter().all(|r| *r <= RANGE);
    (
        if ok { "settled" } else { "not settled" },
        format!("grown: {grown}; ranges over {WINDOW} iterations of torque, balance, total, static: {ranges:.6?}"),
    )
}

/// Order and grid convergence index (relative) on the finest of three meshes with the constant ratio `r`: the rule of ADR 1397.
fn convergence(coarse: f64, medium: f64, fine: f64, r: f64) -> (Option<f64>, f64) {
    let (d1, d2) = (medium - fine, coarse - medium);
    let band = |factor: f64, p: f64| factor * (d1 / fine).abs() / (r.powf(p) - 1.0);
    if one_way(coarse, medium, fine) {
        let p = (d2 / d1).ln() / r.ln();
        (Some(p), band(1.25, p.min(2.0)))
    } else {
        (None, band(3.0, 2.0))
    }
}

/// Whether three values on ever finer meshes run one way with falling differences.
fn one_way(coarse: f64, medium: f64, fine: f64) -> bool {
    (coarse - medium) / (medium - fine) > 1.0
}

/// `Q dp_t / (T omega)`.
fn efficiency(flow: f64, total_rise: f64, torque: f64) -> f64 {
    flow * total_rise / (torque * omega())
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

/// Every value of a case by its key.
fn flat(at: &str, v: &Value, out: &mut BTreeMap<String, Value>) {
    match v {
        Value::Object(o) => o.iter().for_each(|(k, v)| flat(&format!("{at}.{k}"), v, out)),
        v => {
            out.insert(at.trim_start_matches('.').to_string(), v.clone());
        }
    }
}

#[test]
fn p1_every_run_is_a_case_file_with_its_own_changes() {
    let of = |name: &str| {
        let text = Run::parse(name).case_text();
        let c = Case::parse_toml(&text).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        assert_eq!(c.to_toml(), text, "{name}");
        let mut all = BTreeMap::new();
        flat("", &serde_json::from_str(&c.to_json_string()).unwrap(), &mut all);
        all
    };
    let new = of("M/T/radial");
    let outlet = |k: &str| new[&format!("boundaries.outlet.{k}")].clone();
    assert_eq!(outlet("bc_kind"), "radial_equilibrium_outlet");
    assert_eq!(outlet("radial_reference"), "area_average");
    assert_eq!(outlet("radial_frame_rate"), new["sources.frame.angular_velocity"], "P1");
    assert_eq!(new["sources.frame.centrifugal"], true);
    assert_eq!(new["solver.convection"], "tvd_minmod");
    // what a run may change against another one, and that it does change it
    for (name, against, keys) in [
        ("M/T/radial", "M/T/uniform", &["boundaries.outlet."][..]),
        ("N1/T/radial", "M/T/uniform", &["boundaries.outlet.", "mesh.fan."]),
        ("N2/T/radial", "S2/T/radial", &["mesh.fan.c_grid_construction"]),
        (
            "N3/T/radial",
            "S3/T/radial",
            &["mesh.fan.c_grid_construction", "mesh.fan.growth"],
        ),
        ("N4/T/radial", "N2/T/radial", &["mesh.fan."]),
        (
            "NX/T/radial",
            "N2/T/radial",
            &[
                "mesh.fan.n_up",
                "mesh.fan.n_chord",
                "mesh.fan.n_down",
                "mesh.fan.n_nose",
            ],
        ),
        ("NY/T/radial", "N2/T/radial", &["mesh.fan.n_side", "mesh.fan.n_core"]),
        ("NZ/T/radial", "N2/T/radial", &["mesh.fan.n_span", "mesh.fan.n_gap"]),
        ("S1/T/radial", "M/T/radial", &["mesh.fan."]),
        ("S2/T/radial", "M/T/radial", &["mesh.fan.n_chord"]),
        ("S3/T/radial", "M/T/radial", &["mesh.fan."]),
        (
            "X/T/radial",
            "S2/T/radial",
            &[
                "mesh.fan.n_up",
                "mesh.fan.n_chord",
                "mesh.fan.n_down",
                "mesh.fan.n_nose",
            ],
        ),
        ("Y/T/radial", "S2/T/radial", &["mesh.fan.n_side", "mesh.fan.n_core"]),
        ("Z/T/radial", "S2/T/radial", &["mesh.fan.n_span", "mesh.fan.n_gap"]),
        (
            "S3/L/radial",
            "S3/T/radial",
            &["solver.convection", "solver.linear_upwind_limiter"],
        ),
        ("S3/U/radial", "S3/T/radial", &["solver.convection"]),
    ] {
        let (a, b) = (of(name), of(against));
        let differ: Vec<&String> = a
            .keys()
            .chain(b.keys())
            .filter(|k| a.get(*k) != b.get(*k) && *k != "title")
            .collect();
        for k in &differ {
            assert!(
                keys.iter().any(|x| k.starts_with(x)),
                "P1 {name} against {against}: {k}"
            );
        }
        for x in keys {
            assert!(
                differ.iter().any(|k| k.starts_with(x)),
                "P1 {name} against {against}: {x} is the same"
            );
        }
    }
}

fn family_member(mesh: &str, cells: usize) {
    let c = Run::parse(&format!("{mesh}/T/radial")).case();
    let q = check_mesh(&build_mesh(&c).unwrap_or_else(|e| panic!("{e:?}")));
    let (angle, skewness) = (q.max_non_orthogonality, q.max_skewness);
    println!(
        "P2 P3 {mesh}: {} cells, {angle:.2} degrees, skewness {skewness:.3}",
        q.n_cells
    );
    assert_eq!(q.n_cells, cells, "P2 {mesh}");
    assert!(angle <= 70.0 && skewness <= 4.0, "P3 {mesh}: {angle} {skewness}");
}

#[test]
fn p2_the_two_coarser_meshes_of_the_family() {
    family_member("N1", 26645);
    family_member("N2", 77316);
    family_member("S1", 28617);
    family_member("S2", 83364);
}

#[test]
#[ignore = "builds 1.07 million cells in all, some minutes"]
fn p2_the_finest_meshes_of_the_family() {
    family_member("N3", 217576);
    family_member("N4", 618552);
    family_member("S3", 233624);
}

#[test]
fn p4_the_grid_convergence_index_of_a_published_example() {
    // NASA Glenn, "Examining Spatial (Grid) Convergence": 0.97050, 0.96854, 0.96178 with a ratio of 2
    let (p, index) = convergence(0.96178, 0.96854, 0.97050, 2.0);
    assert!((p.unwrap() - 1.786170).abs() < 5e-7, "P4 order {p:?}");
    assert!((100.0 * index - 0.103083).abs() < 5e-7, "P4 index {index}");
    // the total rise of ADR 1397 turns back; differences that grow
    assert!(!one_way(50.13, 49.73, 51.11), "P4 turns back");
    assert!(!one_way(50.00, 49.00, 49.50), "P4 turns back with falling differences");
    assert!(!one_way(47.23, 49.63, 52.13), "P4 grows");
    assert!(one_way(47.0, 49.0, 50.0) && one_way(50.0, 49.0, 48.5), "P4 one way");
}

#[test]
fn p5_the_criterion_and_the_stop_of_a_settled_run() {
    let series = |i: usize, f: &dyn Fn(f64) -> f64| -> Monitors {
        let mut h: Monitors = [0.013, 0.013, 50.0, 4.0].map(|m| vec![m; LOOK]);
        for (n, v) in h[i].iter_mut().enumerate() {
            *v += f(n as f64) * if i == 3 { MODEL_RISE } else { *v };
        }
        h
    };
    let stops = |h: &Monitors, grown| ends_here(h, grown, 0);
    for i in 0..4 {
        let settling = series(i, &|n| (-n / 200.0).exp());
        assert!(stops(&settling, false), "{i}");
        assert!(!stops(&settling, true), "{i}: grown");
        assert!(!stops(&series(i, &|n| 1e-5 * n), false), "{i}: drifts");
        assert!(!stops(&series(i, &|n| 0.005 * (n / 9.0).sin()), false), "{i}: swings");
    }
    let still = series(0, &|_| 0.0);
    let first = |n: usize| still.clone().map(|v| v[..n].to_vec());
    assert!(!stops(&first(LOOK - 1), false), "before the look");
    assert!(ends_here(&first(1000), false, 2000), "a continued run");
    assert_eq!(verdict(&first(1500), "time", false, 0).0, "not settled");
    assert_eq!(verdict(&first(900), "time", false, 5000).0, "not settled");
    assert_eq!(verdict(&still, "diverged", false, 0).0, "diverged");
}

/// Whether a run ends now because it has settled: not before [`LOOK`] iterations in all.
fn ends_here(h: &Monitors, grown: bool, before: usize) -> bool {
    h[0].len() + before >= LOOK && verdict(h, "look", grown, before).0 == "settled"
}

/// Runs a simulation, writes the table of every iteration and says what the run gives.
/// `before`: iterations of the parts before. Returns how it stopped.
fn march(
    sim: &mut Simulation,
    r: &Run,
    before: usize,
    iterations: usize,
    end: Instant,
    out: &std::path::Path,
) -> &'static str {
    let (tag, cz) = (r.tag(), r.inflow());
    let mut csv = String::from(
        "iteration,res_u,res_p,continuity,torque,balance,total,static,m_blade,m_hub,m_shroud,m_in,m_out,max_speed,alternation,change_p,change_u,at_r,at_z,backflow\n",
    );
    let mut h: Monitors = Default::default();
    let mut p0 = sim.simple_solver().unwrap().p.values.clone();
    let mut u0 = sim.velocity().values.clone();
    let mut dp0 = vec![0.0; p0.len()];
    let mut alternations = Vec::new();
    let t0 = Instant::now();
    let mut stop = "iterations";
    for i in before + 1..=iterations {
        let st = sim.step();
        let s = sim.simple_solver().unwrap();
        let dp: Vec<f64> = s.p.values.iter().zip(&p0).map(|(a, b)| a - b).collect();
        let norm = |v: &[f64]| v.iter().map(|x| x * x).sum::<f64>().sqrt();
        let dot: f64 = dp.iter().zip(&dp0).map(|(a, b)| a * b).sum();
        let alternation = dot / (norm(&dp) * norm(&dp0)).max(1e-300);
        let size = |v: [f64; 3]| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        let speed = s.u.values.iter().map(|v| size(*v)).fold(0.0, f64::max);
        let (cell, change) =
            s.u.values
                .iter()
                .zip(&u0)
                .map(|(a, b)| size([a[0] - b[0], a[1] - b[1], a[2] - b[2]]))
                .enumerate()
                .fold((0, 0.0), |a, b| if b.1 > a.1 { b } else { a });
        let at = sim.geom.mesh.cell_centres()[cell];
        let m = |k: &str| sim.monitors.last(k).unwrap_or(f64::NAN);
        let (from, to) = (through(sim, "inlet"), through(sim, "outlet"));
        let values = [
            -BLADES * (m("m_blade") + m("m_hub")),
            to[2] - from[2] + BLADES * m("m_shroud"),
            to[1] - from[1],
            RHO * (m("p_out") - m("p_in") - 0.5 * cz * cz),
        ];
        let _ = writeln!(
            csv,
            "{i},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{speed:e},{alternation:.4},{:e},{change:e},{:.5},{:.5},{:.5}",
            st.res_u,
            st.res_p,
            st.continuity,
            values[0],
            values[1],
            values[2],
            values[3],
            m("m_blade"),
            m("m_hub"),
            m("m_shroud"),
            m("m_in"),
            m("m_out"),
            norm(&dp) / (dp.len() as f64).sqrt(),
            at[0].hypot(at[1]),
            at[2],
            to[3]
        );
        for (x, v) in h.iter_mut().zip(values) {
            x.push(v);
        }
        alternations.push(alternation);
        if i % 100 == 0 || st.done {
            println!(
                "{tag} {i:5}: torque {:.5e} balance {:.5e} N m, total {:.3} static {:.3} Pa, u {:.2e} p {:.2e} c {:.2e}, speed {speed:.1}, \
                 alternation {alternation:.3}, change {change:.1e} at r {:.4} z {:.4} | {:.0} s",
                values[0],
                values[1],
                values[2],
                values[3],
                st.res_u,
                st.res_p,
                st.continuity,
                at[0].hypot(at[1]),
                at[2],
                t0.elapsed().as_secs_f64()
            );
        }
        p0.clone_from(&s.p.values);
        u0.clone_from(&s.u.values);
        dp0 = dp;
        let finite = values
            .iter()
            .chain([&st.res_u, &st.res_p, &speed])
            .all(|x| x.is_finite());
        if !finite || speed > FASTEST || sim.steady_divergence().is_some() || sim.failure().is_some() {
            stop = "diverged";
            break;
        }
        if st.done {
            stop = if st.converged { "converged" } else { "done" };
            break;
        }
        // the start with `upwind` has its own length
        if r.arm != "U" && ends_here(&h, sim.residual_growth().is_some(), before) {
            stop = "settled";
            break;
        }
        if Instant::now() > end {
            stop = "time";
            break;
        }
    }
    std::fs::write(out.join(format!("{tag}.csv")), &csv).unwrap();
    let grown = sim.residual_growth().map(|g| g.message(true));
    let (v, how) = verdict(&h, stop, grown.is_some(), before);
    let last = &alternations[alternations.len().saturating_sub(100)..];
    println!(
        "VERDICT {tag}: {v}, stop {stop} after {before} + {} in {:.0} s, alternation {:.3}; {how}",
        h[0].len(),
        t0.elapsed().as_secs_f64(),
        last.iter().sum::<f64>() / last.len() as f64
    );
    if let Some(d) = sim.steady_divergence_message().or(grown) {
        println!("GUARD {tag}: {d}");
    }
    let m = |k: &str| sim.monitors.last(k).unwrap_or(f64::NAN);
    let [t, b, total, rise] = [0, 1, 2, 3].map(|i| {
        if stop == "converged" || h[i].len() + before < LEAST || h[i].len() < WINDOW {
            *h[i].last().unwrap()
        } else {
            window(&h[i]).0
        }
    });
    println!(
        "VALUES {tag}: torque {t:.6e} balance {b:.6e} N m, false part {:.4e} N m, share {:.5}, total {total:.4} static {rise:.4} Pa, \
         efficiency {:.5}, static {:.5}, on the balance torque {:.5}",
        b - t,
        (b - t) / t,
        efficiency(FLOW, total, t),
        efficiency(FLOW, rise, t),
        efficiency(FLOW, total, b)
    );
    println!(
        "WALLS {tag}: blade {:.5e} hub {:.5e} shroud {:.5e} N m, y+ on the blade at most {:.2}, mean {:.2}; mass balance {:.2e}, \
         backflow at the outlet {:.4}",
        -BLADES * m("m_blade"),
        -BLADES * m("m_hub"),
        -BLADES * m("m_shroud"),
        m("yp_blade"),
        m("yp_mean"),
        (m("m_in") + m("m_out")).abs() / m("m_in").abs(),
        through(sim, "outlet")[3]
    );
    budget(sim, &tag, b - t);
    if stop != "diverged" {
        sim.save_restart(&out.join(format!("{tag}.rcfd"))).unwrap();
    }
    stop
}

#[test]
#[ignore = "one flow run of ADR 1423, chosen by the environment"]
fn run_one_mesh() {
    let env = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
    let name = env("F1344_RUN").expect("F1344_RUN");
    let r = Run::parse(&name);
    let start = env("F1344_START").expect("F1344_START");
    let iterations: usize = env("F1344_ITER").map_or(LONGEST, |v| v.parse().unwrap());
    let minutes: f64 = env("F1344_MINUTES").map_or(1e6, |v| v.parse().unwrap());
    let before: usize = env("F1344_BEFORE").map_or(0, |v| v.parse().unwrap());
    let end = Instant::now() + std::time::Duration::from_secs_f64(60.0 * minutes);
    let out = PathBuf::from(env("F1344_OUT").expect("F1344_OUT"));
    std::fs::create_dir_all(&out).unwrap();
    // every part starts from a case file
    let open = |r: &Run| {
        let file = out.join(format!("{}.toml", r.tag()));
        std::fs::write(&file, r.case_text()).unwrap();
        let c = Case::parse_toml(&std::fs::read_to_string(&file).unwrap()).unwrap();
        Simulation::new(&c).unwrap_or_else(|e| panic!("{e:?}"))
    };
    let from = match start.as_str() {
        "rest" => None,
        "upwind" => {
            let u = Run { arm: "U", ..r };
            assert_ne!(march(&mut open(&u), &u, 0, iterations.min(1000), end, &out), "diverged");
            Some(out.join(format!("{}.rcfd", u.tag())))
        }
        path => Some(PathBuf::from(path)),
    };
    let mut sim = open(&r);
    let q = check_mesh(&sim.geom.mesh);
    println!(
        "RUN {} from {start}: {} cells, {:.2} degrees, skewness {:.3}, {}",
        r.tag(),
        q.n_cells,
        q.max_non_orthogonality,
        q.max_skewness,
        std::env::consts::OS
    );
    if let Some(p) = from {
        sim.restart_from(&p, RemapMethod::Gradient, None).unwrap();
    }
    march(&mut sim, &r, before, iterations, end, &out);
}

/// Where the torque that does not come from the walls arises (the budget of ADR 1381). Every momentum equation is multiplied by
/// the arm `z x x_P` of its cell and all are summed, with the face fluxes, velocities and pressures of the solver. A flux that
/// two cells share then leaves its value times the difference of their arms, which has no counterpart at a wall; the Coriolis
/// sources should add up to the flux of `omega r^2` through the ends. [N m] of the whole fan; `rest` is the viscous part, the
/// residual and the arms at the walls.
fn budget(sim: &Simulation, tag: &str, excess: f64) {
    let g = &sim.geom;
    let m = &g.mesh;
    let (cc, cf, sf, vol) = (
        m.cell_centres(),
        m.face_centres(),
        m.face_area_vectors(),
        m.cell_volumes(),
    );
    let (own, nei) = (m.owner(), m.neighbour());
    let (u, phi) = (&sim.velocity().values, sim.flux());
    let p = &sim.simple_solver().unwrap().p.values;
    let k = BLADES * RHO;
    let about_z = |x: [f64; 3], v: [f64; 3]| x[0] * v[1] - x[1] * v[0];
    let r2 = |x: [f64; 3]| x[0] * x[0] + x[1] * x[1];
    let mix = |w: f64, a: [f64; 3], b: [f64; 3]| [0, 1, 2].map(|i| w * a[i] + (1.0 - w) * b[i]);
    // axial bins: before, within and behind the blade
    let (z0, z1) = m
        .patch("blade")
        .unwrap()
        .faces()
        .fold((f64::MAX, f64::MIN), |(a, b), f| (a.min(cf[f][2]), b.max(cf[f][2])));
    let bin = |z: f64| usize::from(z >= z0) + usize::from(z > z1);
    let [mut upwind, mut linear, mut pressure, mut coriolis] = [[[0.0; 3]; 2]; 4];
    let mut turned = vec![0.0; g.n_cells()];
    for f in 0..g.n_internal {
        let (o, n, w, b) = (own[f], nei[f], g.weights[f], bin(cf[f][2]));
        let arms = |v: [f64; 3]| about_z(cc[o], v) - about_z(cc[n], v);
        upwind[0][b] -= k * phi[f] * arms(if phi[f] > 0.0 { u[o] } else { u[n] });
        linear[0][b] -= k * phi[f] * arms(mix(w, u[o], u[n]));
        pressure[0][b] -= k * (w * p[o] + (1.0 - w) * p[n]) * arms(sf[f]);
        turned[o] += phi[f] * r2(cf[f]);
        turned[n] -= phi[f] * r2(cf[f]);
    }
    for pair in g.periodic_pairs().unwrap() {
        for (f, h, w) in [(pair.f, pair.g, pair.w), (pair.g, pair.f, 1.0 - pair.w)] {
            // the partner's velocity in the sector of `f`: turned by the angle between the two faces
            let (a, c) = (own[f], own[h]);
            let turn = cf[f][1].atan2(cf[f][0]) - cf[h][1].atan2(cf[h][0]);
            let (s, co) = turn.sin_cos();
            let v = u[c];
            let other = [co * v[0] - s * v[1], s * v[0] + co * v[1], v[2]];
            let b = bin(cf[f][2]);
            upwind[1][b] -= k * phi[f] * about_z(cc[a], if phi[f] > 0.0 { u[a] } else { other });
            linear[1][b] -= k * phi[f] * about_z(cc[a], mix(w, u[a], other));
            pressure[1][b] -= k * (w * p[a] + (1.0 - w) * p[c]) * about_z(cc[a], sf[f]);
            turned[a] += phi[f] * r2(cf[f]);
        }
    }
    for f in ["inlet", "outlet"].iter().flat_map(|n| m.patch(n).unwrap().faces()) {
        turned[own[f]] += phi[f] * r2(cf[f]);
    }
    let mut at_wall = vec![false; g.n_cells()];
    for f in ["blade", "hub", "shroud"]
        .iter()
        .flat_map(|n| m.patch(n).unwrap().faces())
    {
        at_wall[own[f]] = true;
    }
    for c in 0..g.n_cells() {
        // what the fluxes turn, less what the source at the cell centre gives
        let radial = u[c][0] * cc[c][0] + u[c][1] * cc[c][1];
        coriolis[usize::from(at_wall[c])][bin(cc[c][2])] += k * omega() * (turned[c] - 2.0 * vol[c] * radial);
    }
    let sum = |x: &[[f64; 3]; 2]| x.iter().flatten().sum::<f64>();
    for (name, x, halves) in [
        ("momentum, upwind", &upwind, ["inside", "seam"]),
        ("momentum, linear", &linear, ["inside", "seam"]),
        ("pressure", &pressure, ["inside", "seam"]),
        ("Coriolis", &coriolis, ["cells off the walls", "cells at walls"]),
    ] {
        println!(
            "BUDGET {tag}: {name} {:.4e} N m; before, within, behind the blade: {} {:.7?}, {} {:.7?}",
            sum(x),
            halves[0],
            x[0],
            halves[1],
            x[1]
        );
    }
    // what the scheme leaves: with `upwind` close to the line "momentum, upwind"
    println!(
        "BUDGET {tag}: not from the walls {excess:.4e}, less pressure and Coriolis {:.4e} N m",
        excess - sum(&pressure) - sum(&coriolis)
    );
}
