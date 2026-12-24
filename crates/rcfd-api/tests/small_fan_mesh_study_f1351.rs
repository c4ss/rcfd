// ADR 1427: the record of this file, the primary ADR of its tests.
//! F-1351 (ADR 1427): the small 120 mm fan at its design point on three similar meshes of `offset_seam_refinable`, ratio 1.5, with
//! an outlet in radial equilibrium: does its pressure rise converge? No validation: no measured data of this fan exist. In the
//! suite: the cases (P1), the family (M1 for the mesh A, M2), the grid convergence index (P2), the criterion and the rules (P3).
//! Ignored: the finer meshes, and the flow runs, one test that reads its run from the environment:
//!
//! `F1351_RUN` (mesh/arm, as `K/U`), `F1351_FROM` (a folder with the restart file and the table of the part before, or, for the first
//! part of the arm `T`, of the arm `U`), `F1351_ITER` (the last iteration of this part), `F1351_MINUTES` (the run stops itself),
//! `F1351_OUT` (folder of the case file, the table of every iteration, the restart file and the fields).
//!
//! The case, the criterion and the flow through a patch are those of `fan_radial_outlet_f1338.rs`, which is not edited.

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
use std::time::{Duration, Instant};

const RHO: f64 = 1.2;
const NU: f64 = 1.5e-5;
const RPM: f64 = 3000.0;
const BLADES: f64 = 7.0;
/// Volume flow of the whole fan [m^3/s], and the total rise of the reduced-order model there [Pa], the scale of the static rise.
const FLOW: f64 = 0.018_368_35;
const SCALE: f64 = 32.6437;
/// Iterations over which a run has to stand still, the least length of a run that can be judged, the first look and the end.
const WINDOW: usize = 1000;
const LEAST: usize = 2000;
const LOOK: usize = 3000;
const LONGEST: usize = 6000;
/// Iterations over which the change of the flow in every cell is taken.
const SPAN: usize = 500;
/// Ten times the tip speed.
const FASTEST: f64 = 180.0;
/// The static rise from M to F of ADR 1412 [Pa], and 3 % of the scale.
const JUMP: f64 = 5.32;
const SMALL: f64 = 0.03 * SCALE;

const KEYS: [&str; 9] = [
    "n_up", "n_chord", "n_down", "n_side", "n_nose", "n_core", "n_span", "n_gap", "n_bl",
];

/// Counts, first cell [m] and growth.
#[derive(Clone, Copy)]
struct Mesh([usize; 9], f64, f64);

/// The family of ADR 1427, ratio 1.5 in every length.
const FAMILY: [(&str, Mesh); 3] = [
    ("A", Mesh([8, 28, 16, 8, 4, 2, 20, 12, 4], 5e-5, 1.2)),
    ("B", Mesh([12, 42, 24, 12, 6, 3, 30, 18, 6], 3.3333e-5, 1.1169)),
    ("K", Mesh([18, 63, 36, 18, 9, 4, 45, 27, 9], 2.2222e-5, 1.0720)),
];

fn omega() -> f64 {
    RPM * std::f64::consts::TAU / 60.0
}

/// One run: the mesh and the arm, `U` (`upwind`) or `T` (`tvd_minmod`).
#[derive(Clone, Copy)]
struct Run<'a> {
    mesh: &'a str,
    arm: &'a str,
}

impl<'a> Run<'a> {
    fn parse(name: &'a str) -> Run<'a> {
        let (mesh, arm) = name.split_once('/').expect("mesh/arm");
        assert!(["U", "T"].contains(&arm), "{name}");
        Run { mesh, arm }
    }

    fn tag(&self) -> String {
        format!("{}-{}", self.mesh, self.arm)
    }

    /// Axial speed of the inflow [m/s].
    fn inflow(&self) -> f64 {
        let f = ComputerFan::rom_reference();
        let r = f.r_tip + f.tip_gap;
        FLOW / (std::f64::consts::PI * (r * r - f.r_hub * f.r_hub))
    }

    fn mesh_keys(&self) -> Value {
        let f = ComputerFan::rom_reference().axial_fan(0, 0.03, 0.04);
        let list = |get: fn(&Station) -> f64| -> Vec<f64> { f.stations.iter().map(get).collect() };
        let Mesh(counts, first, growth) = FAMILY
            .iter()
            .find(|m| m.0 == self.mesh)
            .unwrap_or_else(|| panic!("{}", self.mesh))
            .1;
        let mut keys = json!({
            "topology": "c_grid", "c_grid_construction": "offset_seam_refinable",
            "n_blades": f.n_blades, "r_hub": f.r_hub, "r_tip": f.r_tip, "tip_clearance": f.tip_clearance,
            "axial_extent": f.axial_extent, "z_le_root": f.z_le_root,
            "station_radius": list(|s| s.radius), "station_chord": list(|s| s.chord),
            "station_stagger": list(|s| s.stagger.to_degrees()), "station_camber": list(|s| s.camber),
            "station_camber_pos": list(|s| s.camber_pos), "station_thickness": list(|s| s.thickness),
            "station_sweep": list(|s| s.sweep), "station_lean": list(|s| s.lean),
            "first_cell_height": first, "growth": growth
        });
        for (k, n) in KEYS.iter().zip(counts) {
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
        let scheme = if self.arm == "T" { "tvd_minmod" } else { "upwind" };
        let c = json!({
            "title": format!("rom_reference at {FLOW} m^3/s and {RPM} rpm, one passage, mesh {} (F-1351, not validated)", self.mesh),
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
        Case::from_json(&c)
            .unwrap_or_else(|e| panic!("{}: {e:?}", self.tag()))
            .to_toml()
    }
}

/// The run `design/C` of ADR 1412, its numbers copied from the case file of that run and not computed here.
fn design_c() -> Case {
    let turn = 314.1592653589793;
    let (ex, ey) = ("314.1592653589793 [1/s] * y", "-314.1592653589793 [1/s] * x");
    let moment = |p: &str| json!({"type": "moment", "patch": p, "direction": [0.0, 0.0, 1.0]});
    let c = json!({
        "title": "rom_reference at 0.01836835 m^3/s and 3000 rpm, one passage, mesh C (F-1312, not validated)",
        "mesh": {"source": "generator", "generator": "axial_fan_sector", "fan": {
            "topology": "c_grid", "c_grid_construction": "offset_seam", "n_blades": 7, "r_hub": 0.0215, "r_tip": 0.058,
            "tip_clearance": 0.001, "axial_extent": 0.095, "z_le_root": 0.032, "first_cell_height": 7e-5, "growth": 1.2,
            "station_radius": [0.0215, 0.03975, 0.058], "station_chord": [0.016, 0.029, 0.036],
            "station_stagger": [69.8, 75.4, 77.6], "station_camber": [0.0, 0.0, 0.0], "station_camber_pos": [0.4, 0.4, 0.4],
            "station_thickness": [0.055, 0.042, 0.035], "station_sweep": [0.0, 0.0, 0.0],
            "station_lean": [0.0, 0.002775073510670984, 0.00809832772925369],
            "n_up": 10, "n_chord": 28, "n_down": 14, "n_side": 10, "n_nose": 3, "n_core": 2, "n_span": 21, "n_gap": 9, "n_bl": 3
        }},
        "physics": {"nu": 1.5e-5, "rho": 1.2},
        "turbulence": {"model": "k_omega_sst"},
        "initial": {"velocity": [0.0, 0.0, 1.9368372332535086], "velocity_expression_x": ex, "velocity_expression_y": ey},
        "boundaries": {
            "inlet": {
                "velocity": "fixed", "velocity_value": [0.0, 0.0, 1.9368372332535086], "velocity_expression_x": ex,
                "velocity_expression_y": ey, "turbulence": "inlet", "turbulence_spec": "values",
                "k_value": 0.000562700770217566, "omega_value": 8.249332790299926
            },
            "outlet": {
                "bc_kind": "radial_equilibrium_outlet", "radial_reference": "area_average", "bc_pressure": 0.0,
                "radial_frame_rate": turn
            },
            "hub": {"velocity": "fixed"},
            "blade": {"velocity": "fixed"},
            "shroud": {
                "velocity": "moving_wall", "wall_rotation_rate": -turn, "wall_velocity_projection": "tangential",
                "turbulence": "wall"
            }
        },
        "sources": {"frame": {
            "type": "rotating_frame", "rotation_axis": [0.0, 0.0, 1.0], "angular_velocity": turn, "centrifugal": true
        }},
        "solver": {
            "algorithm": "simplec", "convection": "upwind", "max_iterations": 100_000, "tolerance_u": 1e-9, "tolerance_p": 1e-9
        },
        "reports": {
            "m_blade": moment("blade"), "m_hub": moment("hub"), "m_shroud": moment("shroud"),
            "m_in": {"type": "mass_flow", "patch": "inlet"}, "m_out": {"type": "mass_flow", "patch": "outlet"},
            "p_in": {"type": "area_average", "patch": "inlet"}, "p_out": {"type": "area_average", "patch": "outlet"},
            "yp_blade": {"type": "y_plus", "patch": "blade", "statistic": "max"}
        }
    });
    Case::from_json(&c).unwrap_or_else(|e| panic!("{e:?}"))
}

/// The columns of the table, one row per iteration.
const COLUMNS: [&str; 13] = [
    "res_u",
    "res_p",
    "continuity",
    "torque",
    "balance",
    "total",
    "static",
    "back",
    "m_shroud",
    "m_in",
    "m_out",
    "max_speed",
    "yp_blade",
];
const RES_U: usize = 0;
const RES_P: usize = 1;
/// Rotor torque from the walls and from the balance of the angular momentum [N m].
const TORQUE: usize = 3;
const BALANCE: usize = 4;
/// Total and static rise [Pa].
const TOTAL: usize = 5;
const RISE: usize = 6;
/// Flow back through the outlet as a share of the net flow.
const BACK: usize = 7;

/// What a run gives, one row per iteration, over all its parts.
#[derive(Default, Clone)]
struct History(Vec<[f64; 13]>);

impl History {
    fn last(&self, column: usize, n: usize) -> Vec<f64> {
        self.0[self.0.len().saturating_sub(n)..]
            .iter()
            .map(|r| r[column])
            .collect()
    }

    fn text(&self) -> String {
        let mut text = format!("iteration,{}\n", COLUMNS.join(","));
        for (i, row) in self.0.iter().enumerate() {
            let _ = write!(text, "{}", i + 1);
            for v in row {
                let _ = write!(text, ",{v:e}");
            }
            text.push('\n');
        }
        text
    }

    fn read(text: &str) -> History {
        let row = |l: &str| -> [f64; 13] {
            let v: Vec<f64> = l.split(',').skip(1).map(|x| x.parse().unwrap()).collect();
            v.try_into().unwrap()
        };
        History(text.lines().skip(1).map(row).collect())
    }
}

/// The verdict of ADR 1381 on a run that stopped as `stop` says.
fn verdict(h: &History, stop: &str) -> &'static str {
    if stop == "diverged" {
        return "diverged";
    }
    if stop == "converged" {
        return "settled";
    }
    if h.0.len() < LEAST {
        return "not settled";
    }
    let of = |c: usize| h.last(c, WINDOW);
    let (t, r) = (of(TORQUE), of(RISE));
    let ok = largest(&of(RES_U)) <= 1e-4
        && largest(&of(RES_P)) <= 1e-4
        && range(&t) / mean(&t).abs() <= 5e-3
        && range(&r) / SCALE <= 5e-3;
    if ok {
        "settled"
    } else {
        "not settled"
    }
}

/// Whether a run ends now because it has settled: at the first look and at every thousandth iteration after it.
fn ends_here(h: &History) -> bool {
    let n = h.0.len();
    n >= LOOK && n % 1000 == 0 && verdict(h, "look") == "settled"
}

/// The error band of a quantity on the finest of three meshes, each with whether its run settled: none if one did not.
fn band(runs: [(f64, bool); 3], r: f64) -> Option<(Option<f64>, f64)> {
    runs.iter()
        .all(|x| x.1)
        .then(|| convergence(runs[0].0, runs[1].0, runs[2].0, r))
}

/// The answer of J1 for one change of the static rise [Pa].
fn jump_of(change: f64) -> &'static str {
    if change > 0.5 * JUMP {
        "found again"
    } else if change.abs() <= SMALL {
        "not found"
    } else {
        "neither"
    }
}

/// The answer of J1 for the ranges of the static rise on the middle and on the finest mesh.
fn jump(middle: [f64; 2], fine: [f64; 2]) -> &'static str {
    let (least, most) = (fine[0] - middle[1], fine[1] - middle[0]);
    // the answers change at three values of the change, so the ends and those values see every one between them
    let mut all = vec![jump_of(least), jump_of(most)];
    for at in [-SMALL, SMALL, 0.5 * JUMP] {
        if least < at && at < most {
            all.extend([jump_of(at - 1e-9), jump_of(at + 1e-9)]);
        }
    }
    if all.iter().all(|a| *a == all[0]) {
        all[0]
    } else {
        "open"
    }
}

/// Order and grid convergence index (relative) on the finest of three meshes with the constant ratio `r`: the rule of ADR 1397.
fn convergence(coarse: f64, medium: f64, fine: f64, r: f64) -> (Option<f64>, f64) {
    let (d1, d2) = (medium - fine, coarse - medium);
    let band = |factor: f64, p: f64| factor * (d1 / fine).abs() / (r.powf(p) - 1.0);
    if d2 / d1 > 1.0 {
        let p = (d2 / d1).ln() / r.ln();
        (Some(p), band(1.25, p.min(2.0)))
    } else {
        (None, band(3.0, 2.0))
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

/// The period of a series in iterations and the correlation at it (ADR 1402): the largest autocorrelation in the first positive
/// stretch away from 0; none below a correlation of 0.5 or a range of 5e-3 of `scale`.
fn period(x: &[f64], scale: f64) -> Option<(usize, f64)> {
    if range(x) < 5e-3 * scale {
        return None;
    }
    let m = mean(x);
    let at = |k: usize| {
        let n = x.len() - k;
        (0..n).map(|i| (x[i] - m) * (x[i + k] - m)).sum::<f64>() / n as f64
    };
    let c: Vec<f64> = (0..x.len() / 2).map(|k| at(k) / at(0)).collect();
    let down = c.iter().position(|v| *v < 0.0)?;
    let up = down + c[down..].iter().position(|v| *v > 0.0)?;
    let end = c[up..].iter().position(|v| *v <= 0.0).map_or(c.len(), |n| up + n);
    let best = (up..end).max_by(|a, b| c[*a].total_cmp(&c[*b]))?;
    (c[best] >= 0.5).then_some((best, c[best]))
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

fn settings(c: &Case) -> BTreeMap<String, Value> {
    let mut all = BTreeMap::new();
    flat("", &c.tree.to_json(), &mut all);
    all
}

#[test]
fn p1_every_run_differs_from_that_of_adr_1412_in_its_mesh_only() {
    let base = settings(&design_c());
    assert_eq!(
        base["boundaries.outlet.radial_frame_rate"],
        base["sources.frame.angular_velocity"]
    );
    for mesh in ["A", "B", "K"] {
        for arm in ["U", "T"] {
            let text = Run { mesh, arm }.case_text();
            let c = Case::parse_toml(&text).unwrap_or_else(|e| panic!("{mesh}/{arm}: {e:?}"));
            assert_eq!(c.to_toml(), text, "{mesh}/{arm}");
            let own = settings(&c);
            assert!(own.keys().eq(base.keys()), "{mesh}/{arm}: other keys");
            let differ: Vec<&str> = own
                .iter()
                .filter(|(k, v)| base[*k] != **v)
                .map(|(k, _)| k.as_str())
                .collect();
            let allowed = |k: &str| match k.strip_prefix("mesh.fan.") {
                Some(m) => KEYS.contains(&m) || ["first_cell_height", "growth", "c_grid_construction"].contains(&m),
                None => k == "title" || (k == "solver.convection" && arm == "T"),
            };
            println!("P1 {mesh}/{arm}: {differ:?}");
            assert!(differ.iter().all(|k| allowed(k)), "P1 {mesh}/{arm}: {differ:?}");
            assert!(differ.contains(&"mesh.fan.c_grid_construction"), "P1 {mesh}/{arm}");
            assert_eq!(differ.contains(&"solver.convection"), arm == "T", "P1 {mesh}/{arm}");
        }
    }
}

#[test]
#[ignore = "reads the case file of ADR 1412's run design/C from F1351_REFERENCE"]
fn p1_the_reference_is_the_case_file_of_adr_1412() {
    let file = std::env::var("F1351_REFERENCE").expect("F1351_REFERENCE");
    assert_eq!(
        design_c().to_toml(),
        std::fs::read_to_string(file).unwrap().replace("\r\n", "\n")
    );
}

/// The height of the stack of wall layers [m].
fn stack(m: Mesh) -> f64 {
    (0..m.0[8]).map(|q| m.1 * m.2.powi(q as i32)).sum()
}

#[test]
fn m2_the_meshes_differ_by_one_ratio() {
    for pair in FAMILY.windows(2) {
        let (a, b) = (pair[0].1, pair[1].1);
        for (i, k) in KEYS.iter().enumerate().filter(|(_, k)| **k != "n_core") {
            assert_eq!(2 * b.0[i], 3 * a.0[i], "M2 {k} of {}", pair[1].0);
        }
        let (first, height) = (a.1 / b.1, stack(b) / stack(a));
        println!(
            "M2 {} to {}: first cells {first:.6}, stacks {height:.6}",
            pair[0].0, pair[1].0
        );
        assert!((first / 1.5 - 1.0).abs() <= 1e-4, "M2 first cell {first}");
        assert!((height - 1.0).abs() <= 1e-3, "M2 stack {height}");
    }
}

/// Builds a mesh and measures it (M1); its cells.
fn measured(mesh: &str) -> usize {
    let c = Case::parse_toml(&Run { mesh, arm: "U" }.case_text()).unwrap();
    let q = check_mesh(&build_mesh(&c).unwrap_or_else(|e| panic!("{mesh}: {e:?}")));
    let (angle, skewness) = (q.max_non_orthogonality, q.max_skewness);
    println!(
        "M1 {mesh}: {} cells, {angle:.2} degrees, skewness {skewness:.3}, aspect ratio {:.0}, {}",
        q.n_cells,
        q.max_aspect_ratio,
        std::env::consts::OS
    );
    assert!(q.errors.is_empty(), "M1 {mesh}: {:?}", q.errors);
    assert!(
        angle <= 70.0 && skewness <= 4.0,
        "M1 {mesh}: {angle} degrees, skewness {skewness}"
    );
    q.n_cells
}

#[test]
fn m1_the_coarse_mesh_keeps_the_limits() {
    measured("A");
}

#[test]
#[ignore = "builds a mesh of about half a million cells, minutes"]
fn m1_the_whole_family_keeps_the_limits() {
    let cells = ["A", "B", "K"].map(measured);
    for w in cells.windows(2) {
        let ratio = (w[1] as f64 / w[0] as f64).cbrt();
        println!("M1 ratio in length {ratio:.4}");
        assert!((1.45..=1.55).contains(&ratio), "M1 ratio {ratio}");
    }
    assert!(cells[2] >= 342_000, "M1 K has {} cells", cells[2]);
}

#[test]
fn p2_the_grid_convergence_index_on_the_published_example() {
    // NASA Glenn, "Examining Spatial (Grid) Convergence": pressure recovery on three meshes, ratio 2
    let (p, gci) = convergence(0.96178, 0.96854, 0.97050, 2.0);
    assert!((p.unwrap() - 1.786170).abs() < 5e-7);
    assert!((100.0 * gci - 0.103083).abs() < 5e-7);
}

/// A made-up run: every column still but the torque, which `torque` gives as a share.
fn made_up(n: usize, torque: &dyn Fn(f64) -> f64) -> History {
    let row = |i: usize| {
        let mut r = [1e-6; 13];
        r[TORQUE] = 3e-3 * torque(i as f64);
        r[RISE] = 15.0;
        r
    };
    History((0..n).map(row).collect())
}

#[test]
fn p3_the_criterion_and_the_rules_on_made_up_numbers() {
    let still = made_up(LOOK, &|_| 1.0);
    assert_eq!(verdict(&still, "iterations"), "settled");
    assert!(ends_here(&still));
    assert!(!ends_here(&made_up(LOOK - 1, &|_| 1.0)) && !ends_here(&made_up(LOOK + 1, &|_| 1.0)));
    assert_eq!(verdict(&made_up(LEAST - 1, &|_| 1.0), "time"), "not settled");
    assert_eq!(
        verdict(&made_up(LOOK, &|n| 1.0 + 1e-5 * n), "iterations"),
        "not settled"
    );
    let swings = |n: f64| 1.0 + 0.005 * (std::f64::consts::TAU * n / 53.0).sin();
    assert_eq!(verdict(&made_up(LOOK, &swings), "iterations"), "not settled");
    assert_eq!(verdict(&still, "diverged"), "diverged");
    // no band unless all three runs settled
    let runs = [(15.0, true), (16.0, true), (16.4, true)];
    assert!(band(runs, 1.5).is_some());
    for i in 0..3 {
        let mut one = runs;
        one[i].1 = false;
        assert!(band(one, 1.5).is_none(), "{i}");
    }
    // the four answers
    let at = |x: f64| [x, x];
    for (change, answer) in [
        (2.67, "found again"),
        (2.65, "neither"),
        (0.99, "neither"),
        (0.97, "not found"),
        (-0.97, "not found"),
        (-0.99, "neither"),
        (-5.0, "neither"),
    ] {
        assert_eq!(jump(at(16.0), at(16.0 + change)), answer, "{change}");
    }
    assert_eq!(jump([15.9, 16.0], [20.95, 21.42]), "found again");
    assert_eq!(jump([14.0, 18.0], [20.95, 21.42]), "found again");
    assert_eq!(jump([14.0, 18.5], [20.95, 21.42]), "open");
    assert_eq!(jump([15.0, 17.0], [15.0, 17.0]), "open");
}

#[test]
fn p3_a_run_in_parts_is_judged_as_one() {
    // it settles late: a part that forgets the table before it would call it too short
    let whole = made_up(LOOK, &|n| 1.0 + 0.1 * (-n / 200.0).exp());
    let table = History(whole.0[..1700].to_vec()).text();
    let mut second = before(Some(&table));
    second.0.extend_from_slice(&whole.0[1700..]);
    assert_eq!(second.0, whole.0);
    assert_eq!(verdict(&second, "time"), "settled");
    assert_eq!(before(None).0.len(), 0);
}

/// The table of the parts of this run before this one.
fn before(table: Option<&str>) -> History {
    table.map_or_else(History::default, History::read)
}

/// What a run gives over its last window, or at its end if it converged: torque, total rise, efficiency, static rise.
fn values(h: &History, stop: &str) -> [f64; 4] {
    let of = |c: usize| mean(&h.last(c, if stop == "converged" { 1 } else { WINDOW }));
    let (t, p) = (of(TORQUE), of(TOTAL));
    [t, p, FLOW * p / (t * omega()), of(RISE)]
}

/// The lines of the window at the end of the table.
fn report(tag: &str, h: &History, stop: &str) {
    let of = |c: usize| h.last(c, WINDOW);
    let least = |x: &[f64]| largest(x) - range(x);
    let (t, r, b) = (of(TORQUE), of(RISE), of(BACK));
    let [torque, total, eta, rise] = values(h, stop);
    println!(
        "VERDICT {tag} at {}: {}, stop {stop}; residuals u {:.2e} p {:.2e} at most; range of torque {:.2e}, of static rise {:.2e} of the scale; period {:?}",
        h.0.len(),
        verdict(h, stop),
        largest(&of(RES_U)),
        largest(&of(RES_P)),
        range(&t) / mean(&t).abs(),
        range(&r) / SCALE,
        period(&r, SCALE)
    );
    let balance = mean(&of(BALANCE));
    println!(
        "VALUES {tag}: torque {torque:.6e} N m ({:.6e} to {:.6e}), total {total:.4} Pa, static {rise:.4} Pa ({:.4} to {:.4}), efficiency {eta:.5}, \
         backflow {:.4} ({:.4} to {:.4}), balance torque {balance:.6e} N m, false part {:.4} of the torque",
        least(&t),
        largest(&t),
        least(&r),
        largest(&r),
        mean(&b),
        least(&b),
        largest(&b),
        (balance - torque) / torque
    );
}

/// The smallest and the largest value of every velocity component in every cell over [`SPAN`] iterations.
struct Change {
    least: Vec<[f64; 3]>,
    most: Vec<[f64; 3]>,
    last: Option<Vec<f64>>,
}

impl Change {
    fn new(cells: usize) -> Change {
        Change {
            least: vec![[f64::MAX; 3]; cells],
            most: vec![[f64::MIN; 3]; cells],
            last: None,
        }
    }

    /// Takes the velocities of iteration `i`; at a multiple of [`SPAN`] the change is kept and a new span begins.
    fn take(&mut self, i: usize, u: &[[f64; 3]]) {
        for ((a, b), v) in self.least.iter_mut().zip(&mut self.most).zip(u) {
            for d in 0..3 {
                a[d] = a[d].min(v[d]);
                b[d] = b[d].max(v[d]);
            }
        }
        if i % SPAN == 0 {
            let span = |(a, b): (&[f64; 3], &[f64; 3])| (0..3).map(|d| (b[d] - a[d]).powi(2)).sum::<f64>().sqrt();
            let last = Some(self.least.iter().zip(&self.most).map(span).collect());
            *self = Change {
                last,
                ..Change::new(self.least.len())
            };
        }
    }

    /// Where the flow changes most, and the shares of the volume integral of the square of the change.
    fn report(&self, sim: &Simulation, tag: &str) {
        let Some(change) = &self.last else {
            println!("CHANGE {tag}: no complete span");
            return;
        };
        let m = &sim.geom.mesh;
        let (cc, cf, vol) = (m.cell_centres(), m.face_centres(), m.cell_volumes());
        let mut wall = vec!["not at a wall"; change.len()];
        for name in ["blade", "hub", "shroud"] {
            for f in m.patch(name).unwrap().faces() {
                wall[m.owner()[f]] = name;
            }
        }
        let (z0, z1) = m
            .patch("blade")
            .unwrap()
            .faces()
            .fold((f64::MAX, f64::MIN), |(a, b), f| (a.min(cf[f][2]), b.max(cf[f][2])));
        let f = ComputerFan::rom_reference();
        let (mut axial, mut radial, mut all) = ([0.0; 3], [0.0; 4], 0.0);
        let mut top = 0;
        for c in 0..change.len() {
            if change[c] > change[top] {
                top = c;
            }
            let part = vol[c] * change[c] * change[c];
            let r = cc[c][0].hypot(cc[c][1]);
            axial[usize::from(cc[c][2] >= z0) + usize::from(cc[c][2] > z1)] += part;
            radial[((3.0 * (r - f.r_hub) / (f.r_tip - f.r_hub)) as usize).min(3)] += part;
            all += part;
        }
        println!(
            "CHANGE {tag}: at most {:.3e} m/s at r {:.5} z {:.5}, {} (blade from z {z0:.5} to {z1:.5}); root of the mean square {:.3e} m/s; \
             shares before, within, behind the blade {:.3?}; inner, middle, outer third, gap {:.3?}",
            change[top],
            cc[top][0].hypot(cc[top][1]),
            cc[top][2],
            wall[top],
            (all / vol.iter().sum::<f64>()).sqrt(),
            axial.map(|v| v / all),
            radial.map(|v| v / all)
        );
    }
}

#[test]
#[ignore = "one flow run of ADR 1427 or a part of it, chosen by the environment"]
fn run_one_mesh() {
    let env = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
    let name = env("F1351_RUN").expect("F1351_RUN");
    let run = Run::parse(&name);
    let iterations: usize = env("F1351_ITER").map_or(LONGEST, |v| v.parse().unwrap());
    let minutes: f64 = env("F1351_MINUTES").map_or(1e6, |v| v.parse().unwrap());
    let end = Instant::now() + Duration::from_secs_f64(60.0 * minutes);
    let out = PathBuf::from(env("F1351_OUT").expect("F1351_OUT"));
    std::fs::create_dir_all(&out).unwrap();
    let (tag, cz) = (run.tag(), run.inflow());
    // the part before of this run, or for the arm `T` the end of the arm `U`
    let from = env("F1351_FROM").map(PathBuf::from);
    let own = from
        .as_ref()
        .map(|d| d.join(format!("{tag}.csv")))
        .filter(|f| f.exists());
    let table = own.as_ref().map(|f| std::fs::read_to_string(f).unwrap());
    let mut h = before(table.as_deref());
    let start = from.map(|d| {
        let of = if own.is_some() {
            tag.clone()
        } else {
            Run { arm: "U", ..run }.tag()
        };
        d.join(format!("{of}.rcfd"))
    });
    assert!(start.is_some() || run.arm == "U", "the arm T starts from the arm U");
    assert!(
        start.is_none() || own.is_some() || run.arm == "T",
        "a continued run needs its table"
    );
    let file = out.join(format!("{tag}.toml"));
    std::fs::write(&file, run.case_text()).unwrap();
    let mut sim = Simulation::new(&Case::parse_toml(&std::fs::read_to_string(&file).unwrap()).unwrap())
        .unwrap_or_else(|e| panic!("{e:?}"));
    let q = check_mesh(&sim.geom.mesh);
    println!(
        "RUN {tag} from {start:?} after {} iterations: {} cells, {:.2} degrees, skewness {:.3}, {}",
        h.0.len(),
        q.n_cells,
        q.max_non_orthogonality,
        q.max_skewness,
        std::env::consts::OS
    );
    if let Some(p) = start {
        sim.restart_from(&p, RemapMethod::Gradient, None).unwrap();
    }
    let mut change = Change::new(sim.geom.n_cells());
    let (t0, first) = (Instant::now(), h.0.len() + 1);
    let mut stop = "iterations";
    for i in first..=iterations {
        let st = sim.step();
        let u = &sim.simple_solver().unwrap().u.values;
        let speed = u.iter().map(|v| v[0].hypot(v[1]).hypot(v[2])).fold(0.0, f64::max);
        change.take(i, u);
        let m = |k: &str| sim.monitors.last(k).unwrap_or(f64::NAN);
        let (from, to) = (through(&sim, "inlet"), through(&sim, "outlet"));
        let row = [
            st.res_u,
            st.res_p,
            st.continuity,
            -BLADES * (m("m_blade") + m("m_hub")),
            to[2] - from[2] + BLADES * m("m_shroud"),
            to[1] - from[1],
            RHO * (m("p_out") - m("p_in") - 0.5 * cz * cz),
            to[3],
            m("m_shroud"),
            m("m_in"),
            m("m_out"),
            speed,
            m("yp_blade"),
        ];
        h.0.push(row);
        if i % 100 == 0 || st.done {
            println!(
                "{tag} {i:5}: torque {:.5e} N m, total {:.4} static {:.4} Pa, backflow {:.3}, u {:.2e} p {:.2e} c {:.2e}, speed {speed:.1} | {:.0} s",
                row[TORQUE],
                row[TOTAL],
                row[RISE],
                row[BACK],
                st.res_u,
                st.res_p,
                st.continuity,
                t0.elapsed().as_secs_f64()
            );
        }
        if !row.iter().all(|x| x.is_finite())
            || speed > FASTEST
            || sim.steady_divergence().is_some()
            || sim.failure().is_some()
        {
            stop = "diverged";
            break;
        }
        if st.done {
            stop = if st.converged { "converged" } else { "done" };
            break;
        }
        if ends_here(&h) {
            stop = "settled";
            break;
        }
        if Instant::now() > end {
            stop = "time";
            break;
        }
    }
    std::fs::write(out.join(format!("{tag}.csv")), h.text()).unwrap();
    report(&tag, &h, stop);
    change.report(&sim, &tag);
    if let Some(d) = sim.steady_divergence_message() {
        println!("GUARD {tag}: {d}");
    }
    let row = h.0.last().unwrap();
    println!(
        "MASS {tag}: balance {:.2e}, y+ on the blade at most {:.3}, iterations {first} to {} in {:.0} s",
        (row[9] + row[10]).abs() / row[9].abs(),
        row[12],
        h.0.len(),
        t0.elapsed().as_secs_f64()
    );
    // for the workflow: whether another part is needed
    std::fs::write(out.join("stop"), stop).unwrap();
    if stop != "diverged" {
        sim.save_restart(&out.join(format!("{tag}.rcfd"))).unwrap();
    }
    sim.export_vtu(&out, &tag).unwrap();
}
