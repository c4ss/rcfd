// ADR 1535: the record of this file, the primary ADR of its tests.
//! F-1412 (ADR 1535): what makes the 120 mm fan of the library depend on the cells across its passage: their number, their
//! grading, the wall distance or a convection scheme; and the smallest mesh that is enough. The case is that of ADR 1423. No
//! validation: no measured data of this fan exist. In the suite: the cases (P1), the smaller meshes (P2), the wall layers (P3),
//! the rules on made-up numbers (P4), the criterion, its stop and a run in parts (P5), the section behind the blade (P6) and
//! the rings over the span (P7).
//! Ignored: the larger meshes, the answers from the results of the runs (`F1412_RESULTS`, a folder), and the flow runs, one
//! test that reads its run from the environment:
//!
//! `F1412_RUN` (mesh/arm, as `Y40/T`), `F1412_OUT` (folder of case, tables, results and restart files), `F1412_FROM` (folder of
//! an earlier part of the same run, which then goes on), `F1412_LOOK` (iterations at which a settled run may stop, 3000; a
//! settled run goes on with a larger number), `F1412_ITER` (the longest run, 6000), `F1412_MINUTES` (the run stops itself).

use rcfd_api::case::Case;
use rcfd_api::sim::{build_mesh, Simulation};
use rcfd_fv::{FvGeometry, VectorField};
use rcfd_mesh::fan::Station;
use rcfd_mesh::fan_design::ComputerFan;
use rcfd_mesh::quality::check_mesh;
use rcfd_mesh::Mesh;
use rcfd_post::integrals::wall_force_and_moment_face_viscosity;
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
/// Torque [N m], total and static rise [Pa] of N2 and N3 (ADR 1423, addendum 2).
const N2: [f64; 3] = [1.301100e-2, 50.7018, 11.3407];
const N3: [f64; 3] = [1.322876e-2, 52.3749, 12.5150];
/// Farther than this the mean radius of the flow moves only if the flow is another one [m].
const OTHER_FLOW: f64 = 2e-3;

fn omega() -> f64 {
    RPM * std::f64::consts::TAU / 60.0
}

/// One run of ADR 1535.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Run<'a> {
    mesh: &'a str,
    arm: &'a str,
}

/// Every mesh of ADR 1535 with the cells that the generator's formula gives, but for P2-40, which is refused (amendments 4, 5).
const MESHES: [(&str, usize); 13] = [
    ("R", 77316),
    ("G", 77316),
    ("C3", 77664),
    ("C4", 78012),
    ("W", 89330),
    ("W2", 102144),
    ("Y20", 102516),
    ("P0-28", 46945),
    ("P0-40", 63185),
    ("Y28", 136116),
    ("Y40", 186516),
    ("Y56", 253716),
    ("P2-28", 382776),
];
/// The first of [`MESHES`] that stay in the suite.
const SMALL: usize = 9;

impl<'a> Run<'a> {
    fn parse(s: &'a str) -> Run<'a> {
        let (mesh, arm) = s.split_once('/').expect("mesh/arm");
        Run { mesh, arm }
    }

    fn tag(&self) -> String {
        format!("{}-{}", self.mesh, self.arm)
    }

    /// Axial speed of the inflow [m/s].
    fn inflow(&self) -> f64 {
        let f = ComputerFan::default();
        let r = f.r_tip + f.tip_gap;
        FLOW / (std::f64::consts::PI * (r * r - f.r_hub * f.r_hub))
    }

    fn mesh_keys(&self) -> Value {
        // n_up, n_chord, n_down, n_side, n_nose, n_core, n_span, n_gap, n_bl; first cell; growth
        let coarse = |n_side| ([10, 21, 14, n_side, 3, 1, 21, 8, 3], 7.07e-5, 1.2942);
        let across = |n_side, n_core| ([14, 30, 20, n_side, 4, n_core, 30, 12, 4], 5e-5, 1.2);
        let fine = |n_side| ([20, 42, 28, n_side, 6, 3, 42, 17, 6], 3.54e-5, 1.1376);
        let (counts, first, growth) = match self.mesh {
            "R" | "N2" => across(14, 2),
            "Y20" => across(20, 2),
            "Y28" => across(28, 2),
            "Y40" => across(40, 2),
            "Y56" => across(56, 2),
            "C3" => across(14, 3),
            "C4" => across(14, 4),
            "G" => ([14, 30, 20, 14, 4, 2, 30, 12, 4], 5e-5, 1.4),
            // five layers in the height of four, one more cell at every wall
            "W" => ([14, 30, 20, 15, 4, 2, 32, 14, 5], 3.54e-5, 1.2095),
            // six layers in the same height, two more cells at every wall
            "W2" => ([14, 30, 20, 16, 4, 2, 34, 16, 6], 2.5e-5, 1.2310),
            "P0-28" => coarse(20),
            "P0-40" => coarse(28),
            "P2-28" => fine(40),
            "P2-40" => fine(57),
            // what may take its place, in this order (ADR 1535, amendments 4 and 5)
            "P2-40-58" => fine(58),
            "P2-40-59" => fine(59),
            "P2-40-56" => fine(56),
            "P2-40-57-7" => ([20, 42, 28, 57, 7, 3, 42, 17, 6], 3.54e-5, 1.1376),
            "P2-40-57-5" => ([20, 42, 28, 57, 5, 3, 42, 17, 6], 3.54e-5, 1.1376),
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
            "first_cell_height": first, "topology": "c_grid", "c_grid_construction": if self.mesh == "N2" { "offset_seam_refinable" } else { "offset_seam_settled" }, "growth": growth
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
            "T" | "K" => s["convection"] = json!("tvd_minmod"),
            "L" => {
                s["convection"] = json!("linear_upwind");
                s["linear_upwind_limiter"] = json!("barth_jespersen");
            }
            n => panic!("unknown arm {n}"),
        }
        s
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
            "title": format!("ComputerFan::default() at {FLOW} m^3/s and {RPM} rpm, one passage, {} (F-1412, not validated)", self.tag()),
            "mesh": {"source": "generator", "generator": "axial_fan_sector", "fan": self.mesh_keys()},
            "physics": {"nu": NU, "rho": RHO},
            "turbulence": {
                "model": "k_omega_sst", "wall_omega": "automatic",
                "convection": if self.arm == "K" { "tvd_van_leer" } else { "upwind" }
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

/// Whether an index keeps `share` of the limits.
fn keeps(index: [f64; 3], share: f64) -> bool {
    index.iter().zip(LIMITS).all(|(x, l)| *x <= share * l)
}

/// `n*` of ADR 1535 from R, Y20, Y28 and Y40.
fn enough_across(runs: [&Outcome; 4]) -> Result<Option<usize>, &'static str> {
    let on_40 = index([runs[1], runs[2], runs[3]])?;
    // without an index on Y28 that mesh cannot be the answer
    let on_28 = index([runs[0], runs[1], runs[2]]).is_ok_and(|x| keeps(x, 0.5));
    Ok(if on_28 {
        Some(28)
    } else if keeps(on_40, 1.0) {
        Some(40)
    } else {
        None
    })
}

/// The smallest mesh of a family that is enough: its place in P0, P1, P2.
fn enough_of(family: [&Outcome; 3]) -> Result<Option<usize>, &'static str> {
    let on_finest = index(family)?;
    if !keeps(on_finest, 1.0) {
        return Ok(None);
    }
    let fine = family[2].values;
    let near = |r: &Outcome| {
        let away = [0, 1, 2].map(|i| {
            let d = (r.values[i] - fine[i]).abs();
            on_finest[i] + if i == 2 { d } else { d / fine[i].abs() }
        });
        keeps(away, 1.0)
    };
    Ok(Some((0..2).find(|&k| near(family[k])).unwrap_or(2)))
}

/// The `n_side` from which every later step, its own included, changes torque and total rise by less than 1 % (amendment 2).
fn steady_from(row: &[(usize, Outcome)]) -> Result<Option<usize>, &'static str> {
    let mut from = None;
    for w in row.windows(2).rev() {
        let step = w[0].1.step(&w[1].1)?;
        if (0..2).any(|i| (step[i] / w[1].1.values[i]).abs() >= 0.01) {
            break;
        }
        from = Some(w[1].0);
    }
    Ok(from)
}

/// The answer to (a) from the share of G in the step of Y20 in total rise.
fn carried_by(share_of_g: f64) -> &'static str {
    if share_of_g >= 0.5 {
        "the grading"
    } else if share_of_g <= 0.25 {
        "the number of cells"
    } else {
        "both"
    }
}

/// Whether a share makes a cause of its own (the wall distance, `n_core`).
fn is_a_cause(share: f64) -> bool {
    share >= 0.25
}

/// The answer to (b) from the part of the step that goes with another scheme.
fn scheme_part(part: f64) -> &'static str {
    if part >= 0.5 {
        "mainly the scheme"
    } else if part <= 0.25 {
        "not the scheme"
    } else {
        "in part the scheme"
    }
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

/// Number of rings over the span, and the ring of a radius.
const RINGS: usize = 10;

fn ring(r: f64) -> usize {
    let f = ComputerFan::default();
    let s = (r - f.r_hub) / (f.r_tip + f.tip_gap - f.r_hub);
    ((s * RINGS as f64).max(0.0) as usize).min(RINGS - 1)
}

/// The flow through the plane at `z` in every ring: area of the cut [m^2], mean radius [m], mean axial and mean absolute
/// tangential velocity [m/s].
fn rings_of_the_flow(mesh: &Mesh, u: &[[f64; 3]], z: f64) -> [[f64; 4]; RINGS] {
    let mut out = [[0.0; 4]; RINGS];
    for (c, a, x) in section(mesh, z) {
        let r = x[0].hypot(x[1]);
        let round = (x[0] * u[c][1] - x[1] * u[c][0]) / r + omega() * r;
        for (sum, v) in out[ring(r)].iter_mut().zip([1.0, r, u[c][2], round]) {
            *sum += a * v;
        }
    }
    out.map(|[a, r, w, t]| [a, r / a, w / a, t / a])
}

/// Moment about z of the pressures `p` and of the stress with the viscosities `nu` on the blade, by ring [N m], one blade: the
/// reported moment with both set to zero outside the ring, in which it is linear.
fn rings_of_the_torque(g: &FvGeometry, u: &VectorField, p: &[f64], nu: &[f64]) -> [f64; RINGS] {
    let cf = g.mesh.face_centres();
    let mut out = [0.0; RINGS];
    for (k, sum) in out.iter_mut().enumerate() {
        let here = |f: usize| ring(cf[f][0].hypot(cf[f][1])) == k;
        let p: Vec<f64> = (p.iter().enumerate())
            .map(|(i, v)| if here(g.n_internal + i) { *v } else { 0.0 })
            .collect();
        let nu: Vec<f64> = (nu.iter().enumerate())
            .map(|(f, v)| if here(f) { *v } else { 0.0 })
            .collect();
        *sum = wall_force_and_moment_face_viscosity(g, "blade", u, &p, &nu, RHO, [0.0; 3])
            .unwrap()
            .1[2];
    }
    out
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

fn settings(name: &str) -> BTreeMap<String, Value> {
    let text = Run::parse(name).case_text();
    let c = Case::parse_toml(&text).unwrap_or_else(|e| panic!("{name}: {e:?}"));
    assert_eq!(c.to_toml(), text, "{name}");
    let mut all = BTreeMap::new();
    flat("", &serde_json::from_str(&c.to_json_string()).unwrap(), &mut all);
    all
}

#[test]
fn p1_every_run_changes_one_thing() {
    let family = [
        "n_up",
        "n_chord",
        "n_down",
        "n_nose",
        "n_core",
        "n_span",
        "n_gap",
        "n_bl",
        "first_cell_height",
        "growth",
    ];
    let family: Vec<String> = family.iter().map(|k| format!("mesh.fan.{k}")).collect();
    let family: Vec<&str> = family.iter().map(String::as_str).collect();
    // what a run may change against another one, and that it does change it
    let side = "mesh.fan.n_side";
    let layers = [
        "mesh.fan.n_side",
        "mesh.fan.n_span",
        "mesh.fan.n_gap",
        "mesh.fan.n_bl",
        "mesh.fan.first_cell_height",
        "mesh.fan.growth",
    ];
    let limited = ["solver.convection", "solver.linear_upwind_limiter"];
    for (name, against, keys) in [
        ("R/T", "N2/T", &["mesh.fan.c_grid_construction"][..]),
        ("Y20/T", "R/T", &[side]),
        ("Y28/T", "R/T", &[side]),
        ("Y40/T", "R/T", &[side]),
        ("Y56/T", "R/T", &[side]),
        ("G/T", "R/T", &["mesh.fan.growth"]),
        ("W/T", "R/T", &layers),
        ("W2/T", "R/T", &layers),
        ("C3/T", "R/T", &["mesh.fan.n_core"]),
        ("C4/T", "R/T", &["mesh.fan.n_core"]),
        ("R/L", "R/T", &limited),
        ("Y20/L", "Y20/T", &limited),
        ("R/K", "R/T", &["turbulence.convection"]),
        ("Y20/K", "Y20/T", &["turbulence.convection"]),
        ("R/U", "R/T", &["solver.convection"]),
        ("P0-40/T", "P0-28/T", &[side]),
        ("P2-40/T", "P2-28/T", &[side]),
    ] {
        differ_in(name, against, keys);
    }
    for (name, against) in [("P0-28/T", "Y28/T"), ("P2-28/T", "Y28/T")] {
        differ_in(name, against, &[&family[..], &[side]].concat());
    }
    let r = settings("R/T");
    for (key, want) in [
        ("boundaries.outlet.bc_kind", json!("radial_equilibrium_outlet")),
        ("boundaries.outlet.radial_reference", json!("area_average")),
        (
            "boundaries.outlet.radial_frame_rate",
            r["sources.frame.angular_velocity"].clone(),
        ),
        ("solver.convection", json!("tvd_minmod")),
        ("turbulence.convection", json!("upwind")),
        ("mesh.fan.c_grid_construction", json!("offset_seam_settled")),
    ] {
        assert_eq!(r[key], want, "P1 {key}");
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
    let c = Run { mesh, arm: "T" }.case();
    let t0 = Instant::now();
    let q = check_mesh(&build_mesh(&c).unwrap_or_else(|e| panic!("{mesh}: {e:?}")));
    let (angle, skewness) = (q.max_non_orthogonality, q.max_skewness);
    println!(
        "MESH {mesh}: {} cells, {angle:.2} degrees, skewness {skewness:.3}, {:.1} s",
        q.n_cells,
        t0.elapsed().as_secs_f64()
    );
    assert_eq!(q.n_cells, cells, "P2 {mesh}");
    assert!(angle <= 70.0 && skewness <= 4.0, "P2 {mesh}: {angle} {skewness}");
}

#[test]
fn p2_the_smaller_meshes() {
    MESHES[..SMALL].iter().for_each(|(m, n)| measured(m, *n));
}

#[test]
#[ignore = "builds 1.0 million cells in all, some minutes"]
fn p2_the_larger_meshes() {
    MESHES[SMALL..].iter().for_each(|(m, n)| measured(m, *n));
}

#[test]
#[ignore = "builds up to five meshes of 0.5 million cells, some minutes"]
fn p2_what_takes_the_place_of_a_refused_mesh() {
    let first = std::env::var("F1412_FIRST").map_or(0, |v| v.parse().unwrap());
    for mesh in ["P2-40-58", "P2-40-59", "P2-40-56", "P2-40-57-7", "P2-40-57-5"]
        .into_iter()
        .skip(first)
    {
        match build_mesh(&Run { mesh, arm: "T" }.case()) {
            Ok(m) => {
                let q = check_mesh(&m);
                println!(
                    "MESH {mesh}: {} cells, {:.2} degrees, skewness {:.3}",
                    q.n_cells, q.max_non_orthogonality, q.max_skewness
                );
            }
            Err(e) => println!("MESH {mesh}: refused, {e:?}"),
        }
    }
}

#[test]
fn p3_the_wall_layers_and_the_free_cells() {
    let of = |mesh: &str| {
        let k = Run { mesh, arm: "T" }.mesh_keys();
        let n = |name: &str| k[name].as_u64().unwrap() as i32;
        let (h, g, bl) = (
            k["first_cell_height"].as_f64().unwrap(),
            k["growth"].as_f64().unwrap(),
            n("n_bl"),
        );
        let stack: f64 = (0..bl).map(|q| h * g.powi(q)).sum();
        (
            stack,
            h,
            [n("n_side") - bl, n("n_span") - 2 * bl, n("n_gap") - 2 * bl],
            n("n_bl"),
        )
    };
    let (r, g) = (of("R"), of("G"));
    // the first free row, which sets the grading: nearly the same with W and W2, much higher with G
    let free = |mesh: &str, s: (f64, f64, [i32; 3], i32)| {
        s.1 * Run { mesh, arm: "T" }.mesh_keys()["growth"].as_f64().unwrap().powi(s.3)
    };
    for (mesh, finer) in [("W", 0.75), ("W2", 0.51)] {
        let w = of(mesh);
        assert!(
            (w.0 / r.0 - 1.0).abs() <= 1e-3,
            "P3 {mesh}: stack {} against {}",
            w.0,
            r.0
        );
        assert_eq!(w.2, r.2, "P3 {mesh}: free cells");
        assert!(w.1 < finer * r.1, "P3 {mesh}: first cell");
        assert!(
            (free(mesh, w) / free("R", r) - 1.0).abs() <= 0.2,
            "P3 {mesh}: first free row"
        );
    }
    assert!(free("G", g) / free("R", r) >= 1.8);
    assert_eq!((g.1, g.2, g.3), (r.1, r.2, r.3), "P3: G");
}

fn made_up(torque: f64, total: f64, rise: f64) -> Outcome {
    Outcome {
        values: [torque, total, rise],
        radius: [0.045, 0.043],
        settled: true,
    }
}

/// Four runs on ever finer meshes whose steps fall by `q` and that end `last` away from the one before, as shares of the limits.
fn series(q: f64, last: f64) -> [Outcome; 4] {
    let at = |k: i32| {
        // the sum of the steps still to come after mesh k
        let to_go: f64 = (k..3).map(|j| last / q.powi(2 - j)).sum();
        made_up(
            0.013 * (1.0 - 0.03 * to_go),
            52.0 * (1.0 - 0.03 * to_go),
            12.0 - 2.08 * to_go,
        )
    };
    [0, 1, 2, 3].map(at)
}

#[test]
fn p4_the_rules_on_made_up_numbers() {
    // NASA Glenn, "Examining Spatial (Grid) Convergence": 0.97050, 0.96854, 0.96178 with a ratio of 2
    let (p, i) = convergence(0.96178, 0.96854, 0.97050, 2.0);
    assert!(
        (p.unwrap() - 1.786170).abs() < 5e-7 && (100.0 * i - 0.103083).abs() < 5e-7,
        "P4 {p:?} {i}"
    );
    let star = |s: &[Outcome; 4]| enough_across([&s[0], &s[1], &s[2], &s[3]]);
    // the steps halve: order 2, the index is 1.25 times the last step
    assert_eq!(
        star(&series(0.5, 0.19)),
        Ok(Some(28)),
        "P4: the index on 28 is 0.475 of the limits"
    );
    assert_eq!(star(&series(0.5, 0.21)), Ok(Some(40)), "P4: 0.525 on 28");
    assert_eq!(star(&series(0.5, 0.39)), Ok(Some(40)), "P4: 0.49 on 40");
    assert_eq!(star(&series(0.5, 0.79)), Ok(Some(40)), "P4: the full limits on 40");
    assert_eq!(star(&series(0.5, 0.81)), Ok(None), "P4: 1.01 on 40");
    // one quantity alone decides
    let mut s = series(0.5, 0.19);
    s[3].values[2] += 2.08;
    assert_eq!(star(&s), Ok(Some(28)), "P4: the index on 28 does not see Y40");
    s[1].values[2] -= 2.08;
    assert_eq!(star(&s), Ok(None), "P4: the static rise alone");
    // a run that has not settled, or another flow, enters no index
    let mut s = series(0.5, 0.19);
    s[3].settled = false;
    assert!(star(&s).is_err(), "P4: not settled");
    let mut s = series(0.5, 0.19);
    s[3].radius[0] += 1.9e-3;
    assert!(star(&s).is_ok());
    s[3].radius[0] += 0.2e-3;
    assert!(star(&s).is_err(), "P4: another flow");
    let mut s = series(0.5, 0.19);
    s[0].settled = false;
    assert_eq!(star(&s), Ok(Some(40)), "P4: 28 needs R");
    // the family
    let of = |q: f64, last: f64| {
        let s = series(q, last);
        enough_of([&s[1], &s[2], &s[3]])
    };
    assert_eq!(of(0.5, 0.81), Ok(None));
    assert_eq!(of(0.5, 0.5), Ok(Some(2)), "P4: 0.625 and 0.5 away");
    assert_eq!(of(0.5, 0.4), Ok(Some(1)), "P4: 0.5 and 0.4 away");
    assert_eq!(of(0.5, 0.2), Ok(Some(0)), "P4: 0.25 and 0.6 away");
    assert_eq!(
        [0.51, 0.49, 0.26, 0.24].map(carried_by),
        ["the grading", "both", "both", "the number of cells"]
    );
    assert_eq!([0.26, 0.24].map(is_a_cause), [true, false]);
    // the row of steps: 2 %, then 0.9 %, then 0.8 %; a last step above 1 % spoils it, and so does the torque alone
    let row = |v: [f64; 4]| [0, 1, 2, 3].map(|k| ([14, 20, 28, 40][k], made_up(0.013, v[k], 12.0)));
    assert_eq!(steady_from(&row([50.0, 51.0, 51.46, 51.87])), Ok(Some(28)));
    assert_eq!(steady_from(&row([50.0, 51.0, 51.46, 51.99])), Ok(None));
    assert_eq!(steady_from(&row([50.0, 50.4, 50.8, 51.2])), Ok(Some(20)));
    let mut torque = row([50.0, 50.4, 50.8, 51.2]);
    torque[0].1.values[0] *= 0.98;
    assert_eq!(steady_from(&torque), Ok(Some(28)));
    torque[3].1.settled = false;
    assert!(steady_from(&torque).is_err());
    let part = [0.51, 0.49, 0.26, 0.24].map(scheme_part);
    assert_eq!(
        part,
        [
            "mainly the scheme",
            "in part the scheme",
            "in part the scheme",
            "not the scheme"
        ]
    );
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

#[test]
fn p6_the_flow_through_a_plane_behind_the_blade() {
    let (area, at) = polygon(&[[3.0, 1.0], [1.0, 1.0], [3.0, 2.0], [1.0, 2.0], [3.0, 1.0]]);
    assert!((area - 2.0).abs() < 1e-12 && (at[0] - 2.0).abs() < 1e-12 && (at[1] - 1.5).abs() < 1e-12);
    // on the coarsest mesh: the cuts cover the annulus; a uniform flow has the mean radius of the annulus, and a flow that
    // falls with the radius a smaller one
    let m = build_mesh(&Run::parse("P0-28/T").case()).unwrap();
    let f = ComputerFan::default();
    let (a, b) = (f.r_hub, f.r_tip + f.tip_gap);
    let uniform = 2.0 / 3.0 * (b.powi(3) - a.powi(3)) / (b * b - a * a);
    for z in planes(&m) {
        let (r, area) = radius_of_the_flow(&m, &vec![[0.0, 0.0, 6.0]; m.n_cells()], z);
        println!("P6: at {z:.4} m area {area:.5} of the annulus, mean radius {r:.5} against {uniform:.5} m");
        assert!((area - 1.0).abs() <= 0.02 && (r / uniform - 1.0).abs() <= 0.01);
        let falls: Vec<[f64; 3]> = m
            .cell_centres()
            .iter()
            .map(|x| [0.0, 0.0, 0.07 - x[0].hypot(x[1])])
            .collect();
        assert!(radius_of_the_flow(&m, &falls, z).0 < r - 1e-3);
    }
}

#[test]
fn p7_the_rings_over_the_span() {
    let share = rings_against_the_whole(&|x| 900.0 * x[1].atan2(x[0]));
    assert!(share >= 1e-3, "P7: the made-up pressure has a moment, {share:e}");
}

#[test]
#[ignore = "the defective set-up of P7 (ADR 1535, amendment 3): a pressure along the axis has no moment about it"]
fn p7_with_a_pressure_along_the_axis_known_miss() {
    rings_against_the_whole(&|x| 40.0 + 900.0 * x[2]);
}

/// P7 with a made-up wall pressure; gives its moment as a share of the sum of the amounts over the faces.
fn rings_against_the_whole(pressure: &dyn Fn([f64; 3]) -> f64) -> f64 {
    let sim = Simulation::new(&Run::parse("P0-28/T").case()).unwrap();
    let (g, m) = (&sim.geom, &sim.geom.mesh);
    let z = planes(m)[0];
    let cut = section(m, z);
    // at rest in the turning frame, with an axial speed equal to the radius of the cut
    let mut u = vec![[0.0; 3]; m.n_cells()];
    cut.iter().for_each(|(c, _, x)| u[*c][2] = x[0].hypot(x[1]));
    let rings = rings_of_the_flow(m, &u, z);
    let whole: f64 = cut.iter().map(|c| c.1).sum();
    let sum: f64 = rings.iter().map(|r| r[0]).sum();
    assert!((sum / whole - 1.0).abs() <= 1e-12, "P7: {sum} of {whole}");
    for (k, [_, r, w, t]) in rings.iter().enumerate() {
        assert!(
            (w / r - 1.0).abs() <= 1e-12 && (t / (omega() * r) - 1.0).abs() <= 1e-12,
            "P7: ring {k}"
        );
        assert_eq!(ring(*r), k, "P7: ring {k}");
    }
    // a made-up wall pressure and viscosity
    let (cf, sf) = (m.face_centres(), m.face_area_vectors());
    let p: Vec<f64> = (g.n_internal..m.n_faces()).map(|f| pressure(cf[f])).collect();
    let (mut by_hand, mut amounts) = ([0.0; RINGS], 0.0);
    for f in m.patch("blade").unwrap().faces() {
        let (x, s) = (cf[f], sf[f]);
        let part = RHO * p[f - g.n_internal] * (x[0] * s[1] - x[1] * s[0]);
        by_hand[ring(x[0].hypot(x[1]))] += part;
        amounts += part.abs();
    }
    let still = vec![0.0; m.n_faces()];
    let got = rings_of_the_torque(g, sim.velocity(), &p, &still);
    let scale = by_hand.iter().map(|v| v.abs()).sum::<f64>();
    assert!(scale > 0.0);
    for k in 0..RINGS {
        assert!(
            (got[k] - by_hand[k]).abs() <= 1e-10 * scale,
            "P7: ring {k}: {} {}",
            got[k],
            by_hand[k]
        );
    }
    let nu: Vec<f64> = (0..m.n_faces()).map(|f| NU * (1.0 + 100.0 * cf[f][2].abs())).collect();
    let got = rings_of_the_torque(g, sim.velocity(), &p, &nu);
    let all = wall_force_and_moment_face_viscosity(g, "blade", sim.velocity(), &p, &nu, RHO, [0.0; 3])
        .unwrap()
        .1[2];
    let viscous: f64 = got.iter().zip(by_hand).map(|(a, b)| (a - b).abs()).sum();
    assert!(viscous > 0.0, "P7: the viscosity enters");
    assert!(
        (got.iter().sum::<f64>() - all).abs() <= 1e-10 * scale,
        "P7: {got:?} {all}"
    );
    scale / amounts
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
#[ignore = "reads the results of the flow runs of ADR 1535"]
fn tell_the_answers() {
    let folder = PathBuf::from(std::env::var("F1412_RESULTS").expect("F1412_RESULTS"));
    let get = |tag: &str| read_result(&folder, tag);
    let r = get("R-T").expect("R-T");
    let off = [0, 1, 2].map(|i| (r.values[i] - N2[i]).abs() / if i == 2 { 1.0 } else { N2[i] });
    let same = off[0] <= 1.6e-3 && off[1] <= 6.4e-3 && off[2] <= 0.27;
    println!(
        "R0: torque {:.2e}, total {:.2e}, static {:.3} Pa off N2: {}",
        off[0],
        off[1],
        off[2],
        if same { "met" } else { "MISSED" }
    );
    let y20 = get("Y20-T");
    let across = y20.map(|y| r.step(&y));
    println!("(a) step of Y20: {across:?}");
    if let Some(Ok(step)) = across {
        for tag in ["G-T", "C3-T", "C4-T"] {
            if let Some(Ok(d)) = get(tag).map(|x| r.step(&x)) {
                let share = [0, 1, 2].map(|i| d[i] / step[i]);
                let answer = if tag == "G-T" {
                    carried_by(share[1]).into()
                } else {
                    format!("a cause of its own: {}", is_a_cause(share[1]))
                };
                println!("(a) {tag}: {d:?}, share of torque, total, static {share:.3?}: {answer}");
            }
        }
        for arm in ["L", "K"] {
            if let (Some(a), Some(b)) = (get(&format!("R-{arm}")), get(&format!("Y20-{arm}"))) {
                println!(
                    "(b) {arm}: the scheme changes R by {:?}, Y20 by {:?}",
                    r.step(&a),
                    y20.unwrap().step(&b)
                );
                match a.step(&b) {
                    Ok(d) => {
                        let part = [0, 1, 2].map(|i| 1.0 - d[i] / step[i]);
                        println!(
                            "(b) {arm}: part of the step in torque, total, static {part:.3?}: {}",
                            scheme_part(part[1])
                        );
                    }
                    Err(e) => println!("(b) {arm}: open, {e}"),
                }
            }
        }
    }
    for tag in ["W-T", "W2-T"] {
        if let Some(Ok(d)) = get(tag).map(|x| r.step(&x)) {
            let share = [0, 1, 2].map(|i| d[i] / (N3[i] - N2[i]));
            println!(
                "(a) {tag}: {d:?}, share of the step to N3 {share:.3?}: a cause of its own: {}",
                is_a_cause(share[1])
            );
        }
    }
    let row: Vec<(usize, Outcome)> = [(14, "R-T"), (20, "Y20-T"), (28, "Y28-T"), (40, "Y40-T"), (56, "Y56-T")]
        .into_iter()
        .filter_map(|(n, tag)| Some((n, get(tag)?)))
        .collect();
    for w in row.windows(2) {
        println!("n_side {} to {}: {:?}", w[0].0, w[1].0, w[0].1.step(&w[1].1));
    }
    println!("steps below 1 % from n_side {:?} on", steady_from(&row));
    if let (Some(a), Some(b), Some(c)) = (y20, get("Y28-T"), get("Y40-T")) {
        println!(
            "(c) index across the passage on Y28 {:?}, on Y40 {:?}",
            index([&r, &a, &b]),
            index([&a, &b, &c])
        );
        println!("(c) n* {:?}", enough_across([&r, &a, &b, &c]));
        for (n, one) in [(28, b), (40, c)] {
            if let (Some(p0), Some(p2)) = (get(&format!("P0-{n}-T")), get(&format!("P2-{n}-T"))) {
                let f = [&p0, &one, &p2];
                println!(
                    "(c) family of {n}: index on P2 {:?}, enough is P{:?}",
                    index(f),
                    enough_of(f)
                );
            }
        }
    }
}

/// The state of a run on disk: its table and its restart file, enough for a later part to go on.
fn save(sim: &mut Simulation, h: &History, out: &Path, tag: &str) {
    std::fs::write(out.join(format!("{tag}.csv")), h.text()).unwrap();
    sim.save_restart(&out.join(format!("{tag}.rcfd"))).unwrap();
}

/// How far a run may go: iterations at which it may stop when settled, the most iterations, and the time.
struct Until {
    look: usize,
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
        if r.arm != "U" && ends_here(h, sim.residual_growth().is_some(), until.look) {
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
    budget(sim, &tag, b.0 - t.0);
    // P8: the rings of the blade are the reported moment
    let torque = rings_of_the_torque(
        &sim.geom,
        sim.velocity(),
        &sim.report_pressure_face_values(),
        &sim.momentum_face_viscosity().unwrap(),
    );
    let reported = sim.monitors.last("m_blade").unwrap();
    let off = (torque.iter().sum::<f64>() / reported - 1.0).abs();
    println!("RINGS {tag}: the torque of the rings is {off:.1e} off the reported moment of the blade");
    let mut text = String::from("ring,area,radius,axial,tangential,torque\n");
    let flow = rings_of_the_flow(mesh, &sim.velocity().values, planes(mesh)[0]);
    for (k, (f, t)) in flow.iter().zip(torque).enumerate() {
        let [a, radius, w, round] = f;
        let _ = writeln!(
            text,
            "{k},{:e},{radius:e},{w:e},{round:e},{:e}",
            BLADES * a,
            -BLADES * t
        );
    }
    std::fs::write(out.join(format!("{tag}-rings.csv")), &text).unwrap();
    println!("{text}");
    let result = json!({
        "run": tag, "iterations": h.0.len(), "settled": settled, "torque": t.0, "balance": b.0, "total": total.0, "static": rise.0,
        "efficiency": efficiency, "radius_blade": at[0].0, "radius_outlet": at[1].0
    });
    std::fs::write(out.join(format!("{tag}.json")), format!("{result:#}\n")).unwrap();
    // last, so that a miss loses no result
    assert!(off <= 1e-9 || !off.is_finite(), "P8 {tag}: {off:e}");
}

#[test]
#[ignore = "one flow run of ADR 1535 or a part of it, chosen by the environment"]
fn run_one_mesh() {
    let env = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
    let number = |k: &str, or: usize| env(k).map_or(or, |v| v.parse().unwrap());
    let name = env("F1412_RUN").expect("F1412_RUN");
    let r = Run::parse(&name);
    assert_ne!(r.arm, "U", "the start of a run is not a run");
    let minutes: f64 = env("F1412_MINUTES").map_or(1e6, |v| v.parse().unwrap());
    let most = number("F1412_ITER", LONGEST);
    let end = Instant::now() + Duration::from_secs_f64(60.0 * minutes);
    let look = number("F1412_LOOK", LOOK);
    let out = PathBuf::from(env("F1412_OUT").expect("F1412_OUT"));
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
    let from = match env("F1412_FROM").map(PathBuf::from) {
        Some(d) => {
            h = History::read(&std::fs::read_to_string(d.join(format!("{}.csv", r.tag()))).unwrap());
            d.join(format!("{}.rcfd", r.tag()))
        }
        None => {
            let u = Run { arm: "U", ..r };
            let until = Until {
                look,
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
    let q = check_mesh(&sim.geom.mesh);
    println!(
        "RUN {} from {}, after {} iterations: {} cells, {:.2} degrees, skewness {:.3}, {}",
        r.tag(),
        from.display(),
        h.0.len(),
        q.n_cells,
        q.max_non_orthogonality,
        q.max_skewness,
        std::env::consts::OS
    );
    sim.restart_from(&from, RemapMethod::Gradient, None).unwrap();
    assert!(h.0.len() < most, "the run has its {most} iterations already");
    march(&mut sim, &r, &mut h, &Until { look, most, end }, &out);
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
