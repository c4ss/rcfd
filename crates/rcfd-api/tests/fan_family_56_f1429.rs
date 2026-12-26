// ADR 1546: the record of this file, the primary ADR of its tests.
//! F-1429 (ADR 1546): whether the 120 mm fan of the library is independent of the mesh with 56 cells across its passage, and the
//! smallest mesh that is enough. Case and method are those of ADR 1535. No validation: no measured data of this fan exist. In
//! the suite: the cases (P1), the coarsest mesh (M1), the rules on made-up numbers (P4), the criterion and a run in parts (P5).
//! Ignored: the other meshes, the answers from the results of the runs (`F1429_RESULTS`, a folder), and the flow runs, one test
//! that reads its run from the environment:
//!
//! `F1429_RUN` (the mesh), `F1429_OUT` (folder of case, tables, results and restart files), `F1429_FROM` (folder of an earlier
//! part of the same run, which then goes on), `F1429_ITER` (the longest run, 6000), `F1429_MINUTES` (the run stops itself).

use rcfd_api::case::Case;
use rcfd_api::sim::{build_mesh, Simulation};
use rcfd_mesh::fan::Station;
use rcfd_mesh::fan_design::ComputerFan;
use rcfd_mesh::quality::check_mesh;
use rcfd_mesh::Mesh;
use rcfd_post::remap::RemapMethod;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const RHO: f64 = 1.2;
const NU: f64 = 1.5e-5;
const RPM: f64 = 3000.0;
const BLADES: f64 = 7.0;
/// Volume flow of the whole fan [m^3/s].
const FLOW: f64 = 0.065025;
/// Iterations over which a run has to stand still, the length at which a settled run stops, the longest run, the longest start
/// with `upwind`, and how often a run saves its state.
const WINDOW: usize = 1000;
const LOOK: usize = 3000;
const LONGEST: usize = 6000;
const START: usize = 1000;
const SAVE: usize = 500;
/// Largest range over the window: of the mean, and for the static rise of the total rise of the reduced-order model [Pa].
const RANGE: f64 = 5e-3;
const MODEL_RISE: f64 = 69.32;
/// Ten times the tip speed.
const FASTEST: f64 = 180.0;
/// Refinement ratio of the family.
const RATIO: f64 = 1.414;
/// G1 for torque and total rise, relative, and G2 for the static rise [Pa] (ADR 1423).
const LIMITS: [f64; 3] = [0.03, 0.03, 2.08];
/// Torque [N m], total and static rise [Pa] of the runs of ADR 1535 that are read here: R, Y20, Y28, Y40 and Y56, which is F1.
const EARLIER: [(&str, usize, [f64; 3]); 5] = [
    ("R", 77316, [1.301094e-2, 50.7021, 11.3406]),
    ("Y20", 102516, [1.322071e-2, 52.1334, 12.3385]),
    ("Y28", 136116, [1.343034e-2, 53.3707, 13.1393]),
    ("Y40", 186516, [1.356976e-2, 54.1794, 13.6163]),
    ("F1", 253716, [1.361369e-2, 54.4743, 13.7856]),
];
/// Farther than this the mean radius of the flow moves only if the flow is another one [m].
const OTHER_FLOW: f64 = 2e-3;

fn omega() -> f64 {
    RPM * std::f64::consts::TAU / 60.0
}

/// One run of ADR 1546; `start`: its first iterations with `upwind`.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Run<'a> {
    mesh: &'a str,
    start: bool,
}

/// The new meshes of ADR 1546 with the cells that the generator's formula gives, the two that decide first.
const MESHES: [(&str, usize); 5] = [
    ("F0", 87545),
    ("F2", 704916),
    ("X", 366060),
    ("Z", 356419),
    ("R", 77316),
];

impl<'a> Run<'a> {
    fn of(mesh: &'a str) -> Run<'a> {
        Run { mesh, start: false }
    }

    fn tag(&self) -> String {
        format!("{}-{}", self.mesh, if self.start { "U" } else { "T" })
    }

    /// Axial speed of the inflow [m/s].
    fn inflow(&self) -> f64 {
        let f = ComputerFan::default();
        let r = f.r_tip + f.tip_gap;
        FLOW / (std::f64::consts::PI * (r * r - f.r_hub * f.r_hub))
    }

    fn mesh_keys(&self) -> Value {
        // n_up, n_chord, n_down, n_side, n_nose, n_core, n_span, n_gap, n_bl; first cell; growth
        let (counts, first, growth) = match self.mesh {
            "F0" => ([10, 21, 14, 40, 3, 1, 21, 8, 3], 7.07e-5, 1.2942),
            "F1" => ([14, 30, 20, 56, 4, 2, 30, 12, 4], 5e-5, 1.2),
            "F2" => ([20, 42, 28, 79, 6, 3, 42, 17, 6], 3.54e-5, 1.1376),
            "X" => ([20, 42, 28, 56, 6, 2, 30, 12, 4], 5e-5, 1.2),
            "Z" => ([14, 30, 20, 56, 4, 2, 42, 17, 4], 5e-5, 1.2),
            "R" => ([14, 30, 20, 14, 4, 2, 30, 12, 4], 5e-5, 1.2),
            m => panic!("unknown mesh {m}"),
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
            "first_cell_height": first, "topology": "c_grid", "c_grid_construction": "offset_seam_settled", "growth": growth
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
        json!({
            "algorithm": "simplec", "convection": if self.start { "upwind" } else { "tvd_minmod" }, "max_iterations": 100_000,
            "tolerance_u": 1e-9, "tolerance_p": 1e-9
        })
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
            "title": format!("ComputerFan::default() at {FLOW} m^3/s and {RPM} rpm, one passage, {} (F-1429, not validated)", self.tag()),
            "mesh": {"source": "generator", "generator": "axial_fan_sector", "fan": self.mesh_keys()},
            "physics": {"nu": NU, "rho": RHO},
            "turbulence": {
                "model": "k_omega_sst", "wall_omega": "automatic",
                "convection": "upwind"
            },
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

/// The columns of a table: residuals, wall torque of the rotor and balance torque [N m], total and static rise [Pa], share of the
/// flow that comes back, moment on the casing, mass flows, largest speed, largest and mean y+ on the blade.
const COLUMNS: [&str; 14] = [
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
    "speed",
    "yp_max",
    "yp_mean",
];
const TORQUE: usize = 3;
const BALANCE: usize = 4;
const TOTAL: usize = 5;
const RISE: usize = 6;

/// What a run gives, one row per iteration, over all its parts.
#[derive(Default, Clone, Debug, PartialEq)]
struct History(Vec<[f64; COLUMNS.len()]>);

impl History {
    fn column(&self, c: usize) -> Vec<f64> {
        self.0.iter().map(|r| r[c]).collect()
    }

    /// Mean and range of a column over the window at the end.
    fn window(&self, c: usize) -> (f64, f64) {
        let w = &self.column(c)[self.0.len().saturating_sub(WINDOW)..];
        let (lo, hi) = w
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(*v), b.max(*v)));
        (w.iter().sum::<f64>() / w.len() as f64, hi - lo)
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
        let row = |l: &str| {
            let v: Vec<f64> = l.split(',').skip(1).map(|x| x.parse().unwrap()).collect();
            v.try_into().unwrap()
        };
        History(text.lines().skip(1).map(row).collect())
    }
}

/// How far a column may move [its unit]: a share of `mean`, for the static rise of [`MODEL_RISE`].
fn band(column: usize, mean: f64) -> f64 {
    RANGE * if column == RISE { MODEL_RISE } else { mean.abs() }
}

/// Whether a run stands still by the criterion of ADR 1397; `grown`: the message of F-1315 stands at the end.
fn stands_still(h: &History, grown: bool) -> bool {
    let inside = |c| {
        let (mean, range) = h.window(c);
        range <= band(c, mean)
    };
    h.0.len() >= 2 * WINDOW && !grown && [TORQUE, BALANCE, TOTAL, RISE].into_iter().all(inside)
}

/// Whether a run ends now because it has settled, `look` iterations after its start at the earliest.
fn ends_here(h: &History, grown: bool, look: usize) -> bool {
    h.0.len() >= look && stands_still(h, grown)
}

/// The first iteration after which torque and static rise stay near their last value until the end (ADR 1470).
fn iterations_to_rest(h: &History) -> usize {
    let after = |c: usize| {
        let x = h.column(c);
        let end = *x.last().unwrap();
        x.iter()
            .rposition(|v| (v - end).abs() > band(c, end))
            .map_or(1, |i| i + 2)
    };
    after(TORQUE).max(after(RISE))
}

/// Wall torque [N m], total rise and static rise [Pa]; mean radius of the flow behind the blade and before the outlet [m].
#[derive(Debug, Clone, Copy)]
struct Outcome {
    values: [f64; 3],
    radius: [f64; 2],
    settled: bool,
}

impl Outcome {
    /// The change from `self` to `other`, or why there is none.
    fn step(&self, other: &Outcome) -> Result<[f64; 3], &'static str> {
        if !(self.settled && other.settled) {
            return Err("a run has not settled");
        }
        if self
            .radius
            .iter()
            .zip(other.radius)
            .any(|(a, b)| (a - b).abs() > OTHER_FLOW)
        {
            return Err("the flow is another one");
        }
        Ok([0, 1, 2].map(|i| other.values[i] - self.values[i]))
    }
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

/// The index on the finest of three runs over the limits of [`LIMITS`], torque and total rise relative, static rise in Pa.
fn index(runs: [&Outcome; 3]) -> Result<[f64; 3], &'static str> {
    runs[0].step(runs[1])?;
    runs[1].step(runs[2])?;
    Ok([0, 1, 2].map(|i| {
        let [a, b, c] = runs.map(|r| r.values[i]);
        let relative = convergence(a, b, c, RATIO).1;
        if i == 2 {
            relative * c.abs()
        } else {
            relative
        }
    }))
}

/// Whether an index keeps the limits.
fn keeps(index: [f64; 3]) -> bool {
    index.iter().zip(LIMITS).all(|(x, l)| *x <= l)
}

/// Whether a mesh is enough: its distance to the finest one plus the index there stays within the limits.
fn enough(mesh: &Outcome, finest: &Outcome, on_finest: [f64; 3]) -> Result<bool, &'static str> {
    let d = mesh.step(finest)?;
    let away = [0, 1, 2].map(|i| on_finest[i] + d[i].abs() / if i == 2 { 1.0 } else { finest.values[i].abs() });
    Ok(keeps(away))
}

/// The smallest of the meshes that is enough, the finest one (the last of `family`) included; `None` if the index misses.
fn smallest(family: [&Outcome; 3], others: &[(usize, Outcome)]) -> Result<Option<Option<usize>>, &'static str> {
    let on_finest = index(family)?;
    if !keeps(on_finest) {
        return Ok(None);
    }
    let cells = others
        .iter()
        .filter(|(_, o)| enough(o, family[2], on_finest) == Ok(true))
        .map(|(n, _)| *n)
        .min();
    Ok(Some(cells))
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

/// Area and centroid of the polygon with these corners in a plane of constant z, which come in any order and may repeat; the
/// polygon is one that its middle sees whole.
fn polygon(corners: &[[f64; 2]]) -> (f64, [f64; 2]) {
    if corners.len() < 3 {
        return (0.0, [0.0; 2]);
    }
    let n = corners.len() as f64;
    let middle = [0, 1].map(|d| corners.iter().map(|c| c[d]).sum::<f64>() / n);
    let mut c: Vec<[f64; 2]> = corners.iter().map(|c| [c[0] - middle[0], c[1] - middle[1]]).collect();
    c.sort_by(|a, b| a[1].atan2(a[0]).total_cmp(&b[1].atan2(b[0])));
    let (mut area, mut at) = (0.0, [0.0; 2]);
    for (i, a) in c.iter().enumerate() {
        let b = c[(i + 1) % c.len()];
        let part = 0.5 * (a[0] * b[1] - a[1] * b[0]);
        area += part;
        for d in 0..2 {
            at[d] += part * (a[d] + b[d]) / 3.0;
        }
    }
    if area > 0.0 {
        (area, [0, 1].map(|d| middle[d] + at[d] / area))
    } else {
        (0.0, middle)
    }
}

/// The cells that the plane at `z` cuts: number, area and centroid of the cut.
fn section(mesh: &Mesh, z: f64) -> Vec<(usize, f64, [f64; 3])> {
    let mut corners: BTreeMap<usize, Vec<[f64; 2]>> = BTreeMap::new();
    for f in 0..mesh.n_faces() {
        let points: Vec<[f64; 3]> = mesh.face_points(f).iter().map(|&p| mesh.points()[p]).collect();
        let mut cut = Vec::new();
        for (i, a) in points.iter().enumerate() {
            let b = points[(i + 1) % points.len()];
            // a point on the plane counts as above it, so an edge is cut once or not at all
            if (a[2] < z) != (b[2] < z) {
                let s = (z - a[2]) / (b[2] - a[2]);
                cut.push([a[0] + s * (b[0] - a[0]), a[1] + s * (b[1] - a[1])]);
            }
        }
        for c in std::iter::once(mesh.owner()[f]).chain(mesh.neighbour().get(f).copied()) {
            corners.entry(c).or_default().extend(&cut);
        }
    }
    corners
        .iter()
        .map(|(c, p)| {
            let (area, at) = polygon(p);
            (*c, area, [at[0], at[1], z])
        })
        .filter(|c| c.1 > 0.0)
        .collect()
}

/// Mean radius of the flow through the plane at `z` [m], and the area of the cut over that of the annulus.
fn radius_of_the_flow(mesh: &Mesh, u: &[[f64; 3]], z: f64) -> (f64, f64) {
    let (mut flow, mut moment, mut area) = (0.0, 0.0, 0.0);
    for (c, a, x) in section(mesh, z) {
        area += a;
        flow += a * u[c][2];
        moment += a * u[c][2] * x[0].hypot(x[1]);
    }
    let f = ComputerFan::default();
    let r = f.r_tip + f.tip_gap;
    (
        moment / flow,
        BLADES * area / (std::f64::consts::PI * (r * r - f.r_hub * f.r_hub)),
    )
}

/// The planes 5 mm behind the last edge of the blade and 5 mm before the outlet.
fn planes(mesh: &Mesh) -> [f64; 2] {
    let z = |patch: &str| {
        let faces = mesh.patch(patch).unwrap().faces();
        faces
            .flat_map(|f| mesh.face_points(f).iter().map(|&p| mesh.points()[p][2]))
            .fold(f64::MIN, f64::max)
    };
    [z("blade") + 5e-3, z("outlet") - 5e-3]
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

fn settings(mesh: &str) -> BTreeMap<String, Value> {
    let text = Run::of(mesh).case_text();
    let c = Case::parse_toml(&text).unwrap_or_else(|e| panic!("{mesh}: {e:?}"));
    assert_eq!(c.to_toml(), text, "{mesh}");
    let mut all = BTreeMap::new();
    flat("", &serde_json::from_str(&c.to_json_string()).unwrap(), &mut all);
    all
}

#[test]
fn p1_every_mesh_changes_what_it_says() {
    let along = ["n_up", "n_chord", "n_down", "n_nose"];
    let span = ["n_span", "n_gap"];
    let rest = ["n_side", "n_core", "n_bl", "first_cell_height", "growth"];
    let all = [&along[..], &span[..], &rest[..]].concat();
    for (mesh, keys) in [
        ("X", &along[..]),
        ("Z", &span[..]),
        ("F0", &all),
        ("F2", &all),
        ("R", &["n_side"]),
    ] {
        let keys: Vec<String> = keys.iter().map(|k| format!("mesh.fan.{k}")).collect();
        differ_in(mesh, "F1", &keys.iter().map(String::as_str).collect::<Vec<_>>());
    }
    // the ratio of the family, as near as whole numbers allow; one count of F0 is 1
    let (f0, f1, f2) = (settings("F0"), settings("F1"), settings("F2"));
    for k in ["n_up", "n_chord", "n_down", "n_side", "n_span", "n_gap"] {
        let n = |s: &BTreeMap<String, Value>| s[&format!("mesh.fan.{k}")].as_f64().unwrap();
        for ratio in [n(&f1) / n(&f0), n(&f2) / n(&f1)] {
            assert!((ratio / RATIO - 1.0).abs() <= 0.07, "P1 {k}: {ratio}");
        }
    }
}

/// The two cases differ in the title and in all of `keys`, and in nothing else.
fn differ_in(name: &str, against: &str, keys: &[&str]) {
    let (a, b) = (settings(name), settings(against));
    let mut differ: Vec<&str> = (a.keys().chain(b.keys()))
        .filter(|k| a.get(*k) != b.get(*k) && *k != "title")
        .map(String::as_str)
        .collect();
    differ.sort_unstable();
    differ.dedup();
    let mut want = keys.to_vec();
    want.sort_unstable();
    assert_eq!(differ, want, "P1 {name} against {against}");
}

fn measured(mesh: &str, cells: usize) {
    let t0 = Instant::now();
    let q = match build_mesh(&Run::of(mesh).case()) {
        Ok(m) => check_mesh(&m),
        Err(e) => panic!("M1 {mesh}: refused after {:.0} s, {e:?}", t0.elapsed().as_secs_f64()),
    };
    let (angle, skewness) = (q.max_non_orthogonality, q.max_skewness);
    println!(
        "MESH {mesh}: {} cells, {angle:.2} degrees, skewness {skewness:.3}, {:.1} s",
        q.n_cells,
        t0.elapsed().as_secs_f64()
    );
    assert!(angle <= 70.0 && skewness <= 4.0, "M1 {mesh}: {angle} {skewness}");
    assert_eq!(q.n_cells, cells, "M1 {mesh}: the formula");
}

#[test]
fn m1_the_coarsest_mesh() {
    measured(MESHES[0].0, MESHES[0].1);
}

#[test]
#[ignore = "builds one larger mesh, chosen by F1429_RUN, some minutes"]
fn m1_one_mesh() {
    let mesh = std::env::var("F1429_RUN").expect("F1429_RUN");
    let (m, n) = MESHES.iter().find(|m| m.0 == mesh).expect("a mesh of ADR 1546");
    measured(m, *n);
}

/// Writes the case file of F1, to compare it with the one that ADR 1535 ran.
#[test]
#[ignore = "writes the case of F1 into F1429_OUT"]
fn p1_the_case_of_the_middle_mesh() {
    let out = PathBuf::from(std::env::var("F1429_OUT").expect("F1429_OUT"));
    std::fs::create_dir_all(&out).unwrap();
    std::fs::write(out.join("F1-T.toml"), Run::of("F1").case_text()).unwrap();
}

fn made_up(torque: f64, total: f64, rise: f64) -> Outcome {
    Outcome {
        values: [torque, total, rise],
        radius: [0.045, 0.043],
        settled: true,
    }
}

#[test]
fn p4_the_rules_on_made_up_numbers() {
    // NASA Glenn, "Examining Spatial (Grid) Convergence": 0.97050, 0.96854, 0.96178 with a ratio of 2
    let (p, i) = convergence(0.96178, 0.96854, 0.97050, 2.0);
    assert!(
        (p.unwrap() - 1.786170).abs() < 5e-7 && (100.0 * i - 0.103083).abs() < 5e-7,
        "P4 {p:?} {i}"
    );
    let finest = made_up(0.013, 50.0, 12.0);
    // each quantity alone, just inside and just outside: 1 % or 1 Pa of index and the rest as distance
    let on_finest = [0.01, 0.01, 1.0];
    for sign in [1.0, -1.0] {
        for (q, d) in [(0, 0.013 * 0.02), (1, 50.0 * 0.02), (2, 1.08)] {
            for (share, want) in [(0.99, true), (1.01, false)] {
                let mut m = finest;
                m.values[q] += sign * share * d;
                assert_eq!(enough(&m, &finest, on_finest), Ok(want), "P4: quantity {q}, {share}");
            }
        }
    }
    let mut m = finest;
    m.settled = false;
    assert!(enough(&m, &finest, on_finest).is_err(), "P4: not settled");
    // a family whose steps halve, so that the index is 1.25 times the last step: 2.5 % of the total rise, or 3.75 %
    let family = |last: f64| {
        let at = |k: f64| made_up(0.013, 50.0 * (1.0 - k * last), 12.0);
        [at(3.0), at(1.0), at(0.0)]
    };
    let f = family(0.02);
    let runs = [&f[0], &f[1], &f[2]];
    let near = |d: f64| made_up(0.013, 50.0 * (1.0 - d), 12.0);
    let others = [(100, near(0.0052)), (200, near(0.0048)), (300, near(0.001))];
    assert_eq!(smallest(runs, &others), Ok(Some(Some(200))), "P4: 0.5 % are left");
    assert_eq!(smallest(runs, &others[..1]), Ok(Some(None)), "P4: only the finest");
    let g = family(0.03);
    assert_eq!(
        smallest([&g[0], &g[1], &g[2]], &others),
        Ok(None),
        "P4: the index misses"
    );
    // a run that has not settled, or another flow, enters nothing
    let mut bad = f;
    bad[1].settled = false;
    assert!(smallest([&bad[0], &bad[1], &bad[2]], &others).is_err());
    let mut other = f;
    other[2].radius[1] += 1.9e-3;
    assert!(index([&other[0], &other[1], &other[2]]).is_ok());
    other[2].radius[1] += 0.2e-3;
    assert!(index([&other[0], &other[1], &other[2]]).is_err(), "P4: another flow");
}

/// A table whose four judged columns follow `f`; the static rise moves by it on its scale.
fn table(n: usize, column: usize, f: &dyn Fn(f64) -> f64) -> History {
    let row = |i: usize| {
        let mut row = [1e-6; COLUMNS.len()];
        for (c, mean) in [(TORQUE, 0.013), (BALANCE, 0.0131), (TOTAL, 50.0), (RISE, 11.0)] {
            row[c] = mean;
        }
        row[column] += f(i as f64) * if column == RISE { MODEL_RISE } else { row[column] };
        row
    };
    History((0..n).map(row).collect())
}

#[test]
fn p5_the_criterion_the_rest_and_a_run_in_parts() {
    for c in [TORQUE, BALANCE, TOTAL, RISE] {
        let settling = table(LOOK, c, &|n| (-n / 200.0).exp());
        assert!(ends_here(&settling, false, LOOK), "{c}");
        assert!(!ends_here(&settling, false, LOOK + 1), "{c}: a longer run is asked for");
        assert!(!ends_here(&settling, true, LOOK), "{c}: grown");
        assert!(!ends_here(&table(LOOK, c, &|n| 1e-5 * n), false, LOOK), "{c}: drifts");
        assert!(
            !ends_here(&table(LOOK, c, &|n| 0.005 * (n / 9.0).sin()), false, LOOK),
            "{c}: swings"
        );
    }
    let still = table(LOOK, TOTAL, &|_| 0.0);
    assert!(!ends_here(&History(still.0[..LOOK - 1].to_vec()), false, LOOK));
    assert!(
        !stands_still(&History(still.0[..2 * WINDOW - 1].to_vec()), false),
        "too short"
    );
    // the rest: exp(-n/200) falls below 0.005 at n = 1059.7, the 1061st row
    for c in [TORQUE, RISE] {
        let rest = iterations_to_rest(&table(LOOK, c, &|n| (-n / 200.0).exp()));
        assert!((1059..=1063).contains(&rest), "{c}: {rest}");
    }
    assert_eq!(iterations_to_rest(&still), 1);
    // a run in parts is judged as one
    let whole = table(LOOK, TORQUE, &|n| 0.1 * (-n / 200.0).exp());
    let mut parts = History::read(&History(whole.0[..2200].to_vec()).text());
    parts.0.extend_from_slice(&whole.0[2200..]);
    assert_eq!(parts, whole);
    assert!(ends_here(&parts, false, LOOK));
}

/// The result of a run as the flow test writes it.
fn read_result(folder: &Path, tag: &str) -> Option<Outcome> {
    let text = std::fs::read_to_string(folder.join(format!("{tag}.json"))).ok()?;
    let v: Value = serde_json::from_str(&text).unwrap();
    let of = |k: &str| v[k].as_f64().unwrap();
    Some(Outcome {
        values: ["torque", "total", "static"].map(of),
        radius: ["radius_blade", "radius_outlet"].map(of),
        settled: v["settled"].as_bool().unwrap(),
    })
}

#[test]
#[ignore = "reads the results of the flow runs of ADR 1546"]
fn tell_the_answers() {
    let folder = PathBuf::from(std::env::var("F1429_RESULTS").expect("F1429_RESULTS"));
    let get = |tag: &str| read_result(&folder, &format!("{tag}-T"));
    // the radii of these runs lie within 0.07 mm of each other (ADR 1535)
    let earlier = |mesh: &str| {
        let e = EARLIER.iter().find(|e| e.0 == mesh).unwrap();
        Outcome {
            values: e.2,
            radius: [43.436e-3, 43.764e-3],
            settled: true,
        }
    };
    if let Some(r) = get("R") {
        let d = r.values.iter().zip(earlier("R").values);
        println!("R0: R against ADR 1535 {:?}", d.map(|(a, b)| a - b).collect::<Vec<_>>());
    }
    let f1 = earlier("F1");
    for mesh in ["F0", "X", "Z", "F2"] {
        println!("D1: F1 to {mesh} {:?}", get(mesh).map(|m| f1.step(&m)));
    }
    let (Some(f0), Some(f2)) = (get("F0"), get("F2")) else {
        return;
    };
    let family = [&f0, &f1, &f2];
    let i = index(family);
    println!(
        "G1, G2: index of torque, total rise, static rise [Pa] on F2 {i:?}, met {:?}",
        i.map(keeps)
    );
    let mut others: Vec<(usize, Outcome)> = EARLIER.iter().map(|e| (e.1, earlier(e.0))).collect();
    for (mesh, cells) in MESHES.iter().filter(|m| ["F0", "X", "Z"].contains(&m.0)) {
        others.extend(get(mesh).map(|m| (*cells, m)));
    }
    others.sort_by_key(|o| o.0);
    if let Ok(i) = i {
        for (cells, o) in &others {
            println!(
                "E1: {cells} cells enough {:?}, step to F2 {:?}",
                enough(o, &f2, i),
                o.step(&f2)
            );
        }
    }
    println!("E1: the smallest that is enough {:?}", smallest(family, &others));
}

/// The state of a run on disk: its table and its restart file, enough for a later part to go on.
fn save(sim: &mut Simulation, h: &History, out: &Path, tag: &str) {
    std::fs::write(out.join(format!("{tag}.csv")), h.text()).unwrap();
    sim.save_restart(&out.join(format!("{tag}.rcfd"))).unwrap();
}

/// How far a run may go: the most iterations, and the time.
struct Until {
    most: usize,
    end: Instant,
}

/// Runs a simulation after the rows of `h` and says what it gives. Returns how it stopped.
fn march(sim: &mut Simulation, r: &Run, h: &mut History, until: &Until, out: &Path) -> &'static str {
    let (tag, cz, before) = (r.tag(), r.inflow(), h.0.len());
    let t0 = Instant::now();
    let mut stop = "iterations";
    for i in before + 1..=until.most {
        let st = sim.step();
        let u = &sim.simple_solver().unwrap().u.values;
        let speed = u.iter().map(|v| v[0].hypot(v[1]).hypot(v[2])).fold(0.0, f64::max);
        let m = |k: &str| sim.monitors.last(k).unwrap_or(f64::NAN);
        let (from, to) = (through(sim, "inlet"), through(sim, "outlet"));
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
            m("yp_mean"),
        ];
        h.0.push(row);
        if i % 100 == 0 || st.done {
            println!(
                "{tag} {i:5}: torque {:.5e} balance {:.5e} N m, total {:.4} static {:.4} Pa, u {:.2e} p {:.2e}, speed {speed:.1} | {:.0} s",
                row[TORQUE],
                row[BALANCE],
                row[TOTAL],
                row[RISE],
                st.res_u,
                st.res_p,
                t0.elapsed().as_secs_f64()
            );
        }
        let broken = sim.steady_divergence().is_some() || sim.failure().is_some();
        if !row.iter().all(|x| x.is_finite()) || speed > FASTEST || broken {
            stop = "diverged";
            break;
        }
        if st.done {
            stop = if st.converged { "converged" } else { "done" };
            break;
        }
        if !r.start && ends_here(h, sim.residual_growth().is_some(), LOOK) {
            stop = "settled";
            break;
        }
        if Instant::now() > until.end {
            stop = "time";
            break;
        }
        if i % SAVE == 0 {
            save(sim, h, out, &tag);
        }
    }
    if stop == "diverged" {
        std::fs::write(out.join(format!("{tag}.csv")), h.text()).unwrap();
    } else {
        save(sim, h, out, &tag);
    }
    // for the workflow: whether another part is needed
    std::fs::write(out.join("stop"), stop).unwrap();
    let settled = stop == "converged" || (stop != "diverged" && stands_still(h, sim.residual_growth().is_some()));
    let seconds = t0.elapsed().as_secs_f64();
    tell(sim, r, h, settled, out);
    println!(
        "TIME {tag}: stop {stop}, iterations {} to {} in {seconds:.0} s, {:.3} s each, at rest after {}",
        before + 1,
        h.0.len(),
        seconds / (h.0.len() - before) as f64,
        iterations_to_rest(h)
    );
    if let Some(d) = sim
        .steady_divergence_message()
        .or(sim.residual_growth().map(|g| g.message(true)))
    {
        println!("GUARD {tag}: {d}");
    }
    stop
}

/// The lines and the file of the result at the end of a part.
fn tell(sim: &Simulation, r: &Run, h: &History, settled: bool, out: &Path) {
    let tag = r.tag();
    let last = h.0.last().unwrap();
    // a run too short for a window gives its last iteration
    let of = |c: usize| {
        if h.0.len() < 2 * WINDOW {
            (last[c], f64::NAN)
        } else {
            h.window(c)
        }
    };
    let [t, b, total, rise] = [TORQUE, BALANCE, TOTAL, RISE].map(of);
    let efficiency = FLOW * total.0 / (t.0 * omega());
    let mesh = &sim.geom.mesh;
    let at = planes(mesh).map(|z| radius_of_the_flow(mesh, &sim.velocity().values, z));
    println!(
        "VALUES {tag} at {}: settled {settled}; torque {:.6e} balance {:.6e} N m, false part {:.5} of the torque, total {:.4} static {:.4} Pa, \
         efficiency {efficiency:.5}; ranges {:.2e} {:.2e} N m {:.2e} {:.2e} Pa",
        h.0.len(), t.0, b.0, (b.0 - t.0) / t.0, total.0, rise.0, t.1, b.1, total.1, rise.1
    );
    println!(
        "WALLS {tag}: y+ on the blade at most {:.2}, mean {:.2}; mass balance {:.2e}, backflow at the outlet {:.4}; mean radius of the flow \
         behind the blade {:.3}, before the outlet {:.3} mm (area {:.4}, {:.4} of the annulus)",
        last[12], last[13], (last[9] + last[10]).abs() / last[9].abs(), last[7], 1e3 * at[0].0, 1e3 * at[1].0, at[0].1, at[1].1
    );
    let result = json!({
        "run": tag, "iterations": h.0.len(), "settled": settled, "torque": t.0, "balance": b.0, "total": total.0, "static": rise.0,
        "efficiency": efficiency, "radius_blade": at[0].0, "radius_outlet": at[1].0
    });
    std::fs::write(out.join(format!("{tag}.json")), format!("{result:#}\n")).unwrap();
}

#[test]
#[ignore = "one flow run of ADR 1546 or a part of it, chosen by the environment"]
fn run_one_mesh() {
    let env = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
    let name = env("F1429_RUN").expect("F1429_RUN");
    let r = Run::of(&name);
    let minutes: f64 = env("F1429_MINUTES").map_or(1e6, |v| v.parse().unwrap());
    let most = env("F1429_ITER").map_or(LONGEST, |v| v.parse().unwrap());
    let end = Instant::now() + Duration::from_secs_f64(60.0 * minutes);
    let out = PathBuf::from(env("F1429_OUT").expect("F1429_OUT"));
    std::fs::create_dir_all(&out).unwrap();
    // every part starts from a case file
    let open = |r: &Run| {
        let file = out.join(format!("{}.toml", r.tag()));
        std::fs::write(&file, r.case_text()).unwrap();
        let c = Case::parse_toml(&std::fs::read_to_string(&file).unwrap()).unwrap();
        let t0 = Instant::now();
        let sim = Simulation::new(&c).unwrap_or_else(|e| panic!("{e:?}"));
        println!(
            "SETUP {}: {:.1} s for case and mesh",
            r.tag(),
            t0.elapsed().as_secs_f64()
        );
        sim
    };
    let mut h = History::default();
    let from = match env("F1429_FROM").map(PathBuf::from) {
        Some(d) => {
            h = History::read(&std::fs::read_to_string(d.join(format!("{}.csv", r.tag()))).unwrap());
            d.join(format!("{}.rcfd", r.tag()))
        }
        None => {
            let u = Run { start: true, ..r };
            let until = Until {
                most: START.min(most),
                end,
            };
            assert_ne!(
                march(&mut open(&u), &u, &mut History::default(), &until, &out),
                "diverged"
            );
            out.join(format!("{}.rcfd", u.tag()))
        }
    };
    let mut sim = open(&r);
    println!(
        "RUN {} from {}, after {} iterations: {} cells, {}",
        r.tag(),
        from.display(),
        h.0.len(),
        sim.geom.n_cells(),
        std::env::consts::OS
    );
    sim.restart_from(&from, RemapMethod::Gradient, None).unwrap();
    assert!(h.0.len() < most, "the run has its {most} iterations already");
    march(&mut sim, &r, &mut h, &Until { most, end }, &out);
}
