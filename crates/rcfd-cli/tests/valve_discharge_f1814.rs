//! ADR 1870 (F-1814): the mass flow through a poppet valve of Winroth, Ford and Alfredsson 2018 (doi:10.1007/s00348-017-2478-8)
//! in steady, choked flow, against its measured discharge coefficient. A quarter of the valve is meshed with free tetrahedra and
//! wall layers, and run by the command line as a user does it.
//!
//! `c1`, `c2` and `f1` run always. The others are ignored: `mesh_proof_4mm` builds the coarsest mesh, `time_of_an_iteration` measures
//! the cost and prints no flow, and the records write a line each into `results.jsonl` in the folder `RCFD_F1814_OUT`.
//! `judge_the_records` compares them.

use rcfd_core::vec3::{norm, Vec3};
use rcfd_io::native_mesh::{write_file, NativeMesh};
use rcfd_mesh::boundary_layers::WallLayers;
use rcfd_mesh::mesh::Mesh;
use rcfd_mesh::near_size::NearSize;
use rcfd_mesh::quality::compute_metrics;
use rcfd_mesh::surface::TriSurface;
use rcfd_mesh::surface_remesh::SizeField;
use rcfd_mesh::surface_volume::{orient_shells, surface_faults, volume_mesh, VolumeOptions};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::f64::consts::PI;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::Arc;
use std::time::Instant;

const GAMMA: f64 = 1.4;
const R_GAS: f64 = 287.0;
/// Total temperature in the cylinder, K, and the pressure behind the port, Pa.
const T0: f64 = 293.0;
const OUTLET: f64 = 101_325.0;
/// Stage 2 starts with this speed at the end of the port, m/s, from rest 40 mm behind the plate; no wall lies across it (amendment 4).
const START: f64 = 100.0;
/// The valve is calculated as a quarter.
const PARTS: f64 = 4.0;
/// V1 to V3, as a share of the measured coefficient; V4; the uncertainty of the measurement; K1.
const LIMIT: f64 = 0.03;
const LIMIT_MESH: f64 = 0.01;
const MEASUREMENT: f64 = 0.009;
const LIMIT_OUTLET: f64 = 0.005;

/// One point of the outline: x along the axis into the port, and the radius, mm.
type Point = [f64; 2];

/// A lift with the registered numbers of ADR 1870: lift and smallest ring, in mm and mm2, total pressure in Pa, measured C_D.
struct Lift {
    mm: f64,
    ring: f64,
    p0: f64,
    measured: f64,
}
const ONE: Lift = Lift {
    mm: 1.0,
    ring: 85.9,
    p0: 266e3,
    measured: 0.735,
};
const TWO: Lift = Lift {
    mm: 2.0,
    ring: 170.9,
    p0: 273e3,
    measured: 0.919,
};
const FOUR: Lift = Lift {
    mm: 4.0,
    ring: 347.4,
    p0: 268e3,
    measured: 0.914,
};
const SIX: Lift = Lift {
    mm: 6.0,
    ring: 532.2,
    p0: 268e3,
    measured: 0.941,
};

/// Edges in mm: in the gap, in the jet, in the port, in the cylinder; and the wall layers in mm.
struct Sizes {
    edges: [f64; 4],
    /// Of the surface outside the gap and the jet, for a tetrahedron that fits the last layer (amendment 6).
    wall: f64,
    layers: (f64, f64, usize),
}

/// The ratio of the edges of two meshes that follow each other (ADR 1870, amendment 2).
const RATIO: f64 = 1.31;

/// Mesh `level` (0 coarse, 1 medium, 2 fine) of a gap of the width `gap` in mm.
fn sizes(gap: f64, level: usize) -> Sizes {
    let f = RATIO.powi(level as i32);
    Sizes {
        edges: [gap / 5.33, 1.2, 2.0, 6.0].map(|h| h / f),
        wall: 2.0 / f,
        layers: [(0.0060, 1.36, 9), (0.0046, 1.25, 12), (0.0035, 1.18, 16)][level],
    }
}

/// The widths of the gap at the three lifts that are judged, mm.
const GAP_TWO: f64 = 1.44;
const GAP_FOUR: f64 = 2.86;
const GAP_SIX: f64 = 4.29;

fn slope() -> f64 {
    44.5_f64.to_radians().tan()
}

/// The x of the upper end of the valve's cone, where the cone touches the outer edge of the seat at zero lift.
fn cone_top() -> f64 {
    2.90 + (21.09 - 18.35) * slope()
}

const SEAT: [Point; 2] = [[2.90, 21.09], [5.41, 18.57]];

/// The outline of the gas in a plane through the axis, closed, region by region.
fn outline(lift: f64) -> Vec<(&'static str, Vec<Point>)> {
    const BACK: [Point; 14] = [
        [5.96, 17.49],
        [6.95, 15.75],
        [7.94, 14.45],
        [8.93, 13.37],
        [9.92, 12.47],
        [11.90, 10.95],
        [13.88, 9.72],
        [16.85, 8.27],
        [18.83, 7.49],
        [21.80, 6.55],
        [23.78, 6.04],
        [26.74, 5.45],
        [28.72, 5.19],
        [30.70, 4.98],
    ];
    let (end, top) = (140.0, cone_top() - lift);
    let low = top - (20.50 - 18.35) * slope();
    let face = top - 4.14;
    let mut front = vec![[-60.0, 5.0], [face, 5.0], [face, 19.6]];
    // the round of 0.9 between face and rim
    for i in 1..=4 {
        let (s, c) = (PI / 8.0 * i as f64).sin_cos();
        front.push([face + 0.9 * (1.0 - c), 19.6 + 0.9 * s]);
    }
    front.push([low, 20.5]);
    let mut back = vec![[top, 18.35]];
    back.extend(BACK.map(|[x, r]| [x - lift, r]));
    back.extend([[35.0 - lift, 4.5], [end, 4.5]]);
    // the round of 10.27 from the port to the seat
    let (mut port, from) = (vec![[end, 17.5]], ((10.07 - 5.41) / 10.27_f64).asin());
    for i in 0..8 {
        let (s, c) = (from * i as f64 / 8.0).sin_cos();
        port.push([10.07 - 10.27 * s, 27.77 - 10.27 * c]);
    }
    port.push(SEAT[1]);
    // the band of 1 mm around the pressure tap, which is 0.9 mm behind the leading edge of the seat
    let along = |mm: f64| {
        let t = mm / (SEAT[1][0] - SEAT[0][0]).hypot(SEAT[1][1] - SEAT[0][1]);
        [0, 1].map(|k| SEAT[0][k] + t * (SEAT[1][k] - SEAT[0][k]))
    };
    vec![
        ("body", front),
        ("valve", vec![[low, 20.5], [top, 18.35]]),
        ("body", back),
        ("outlet", vec![[end, 4.5], [end, 17.5]]),
        ("port", port),
        ("seat", vec![SEAT[1], along(1.4)]),
        ("tap", vec![along(1.4), along(0.4)]),
        ("seat", vec![along(0.4), SEAT[0]]),
        (
            "plate",
            vec![SEAT[0], [2.90, 22.0], [2.65, 22.0], [0.0, 24.6], [0.0, 60.0]],
        ),
        ("cylinder", vec![[0.0, 60.0], [-60.0, 60.0]]),
        ("inlet", vec![[-60.0, 60.0], [-60.0, 5.0]]),
    ]
}

/// The smallest conical ring between the valve's cone and the seat in mm2: Eq. 8 of the source.
fn smallest_ring(lift: f64) -> f64 {
    const N: usize = 1000;
    let top = cone_top();
    let between = |a: Point, b: Point, i: usize| [0, 1].map(|k| a[k] + (b[k] - a[k]) * i as f64 / N as f64);
    let valve = [[top, 18.35], [top - 2.15 * slope(), 20.50]];
    let mut least = f64::INFINITY;
    for i in 0..=N {
        let v = between(valve[0], valve[1], i);
        for j in 0..=N {
            let s = between(SEAT[0], SEAT[1], j);
            least = least.min(PI * (v[1] + s[1]) * (v[1] - s[1]).hypot(v[0] - lift - s[0]));
        }
    }
    least
}

/// Choked flow through `ring` mm2 without loss, kg/s (Eq. 4 of the source).
fn ideal_flow(ring: f64, p0: f64) -> f64 {
    let g = GAMMA + 1.0;
    ring * 1e-6 * p0 * (GAMMA / (R_GAS * T0)).sqrt() * (2.0 / g).powf(g / (2.0 * (GAMMA - 1.0)))
}

/// The discharge coefficient of the flow through the part that is calculated, kg/s.
fn discharge(flow_of_part: f64, ring: f64, p0: f64) -> f64 {
    PARTS * flow_of_part.abs() / ideal_flow(ring, p0)
}

/// The volume of a quarter of the outline turned about the axis, mm3.
fn quarter_volume(outline: &[(&str, Vec<Point>)]) -> f64 {
    let lines = outline.iter().flat_map(|(_, p)| p.windows(2));
    let sum: f64 = lines
        .map(|w| (w[1][0] - w[0][0]) * (w[0][1].powi(2) + w[0][1] * w[1][1] + w[1][1].powi(2)))
        .sum();
    (sum * PI / 12.0).abs()
}

fn cross(a: Point, b: Point, c: Point) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

/// The triangles of a closed line without crossings: at each step the corner whose smallest angle is largest is cut off.
fn triangles_of(line: &[Point]) -> Vec<[Point; 3]> {
    let area: f64 = (0..line.len())
        .map(|i| cross([0.0, 0.0], line[i], line[(i + 1) % line.len()]))
        .sum();
    assert!(area > 0.0, "the line goes round clockwise");
    let mut left: Vec<Point> = line.to_vec();
    let mut out = Vec::new();
    while left.len() > 3 {
        let n = left.len();
        let corner = |i: usize| [left[(i + n - 1) % n], left[i], left[(i + 1) % n]];
        let quality = |i: usize| {
            let [a, b, c] = corner(i);
            let twice = cross(a, b, c);
            let free = |p: &Point| {
                [a, b, c].contains(p) || cross(a, b, *p) < 0.0 || cross(b, c, *p) < 0.0 || cross(c, a, *p) < 0.0
            };
            let square = |p: Point, q: Point| (q[0] - p[0]).powi(2) + (q[1] - p[1]).powi(2);
            let good = twice > 1e-9 && left.iter().all(free);
            // twice the area over the two longer edges is the sine of the smallest angle
            let mut l = [square(a, b), square(b, c), square(c, a)];
            l.sort_by(f64::total_cmp);
            good.then(|| twice / (l[1] * l[2]).sqrt())
        };
        let best = (0..n)
            .filter_map(|i| quality(i).map(|q| (q, i)))
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .expect("a closed line without crossings has a corner to cut");
        out.push(corner(best.1));
        left.remove(best.1);
    }
    out.push([left[0], left[1], left[2]]);
    out
}

/// The closed surface of the quarter y >= 0, z >= 0 in m, 24 facets around, and the names of its regions.
fn surface(lift: f64) -> (TriSurface, BTreeMap<u32, String>) {
    const AROUND: usize = 24;
    let at = |[x, r]: Point, j: usize| -> Vec3 {
        let (c, s) = match j {
            0 => (1.0, 0.0),
            AROUND => (0.0, 1.0),
            _ => {
                let (s, c) = (0.5 * PI * j as f64 / AROUND as f64).sin_cos();
                (c, s)
            }
        };
        [x * 1e-3, r * c * 1e-3, r * s * 1e-3]
    };
    let mut names: Vec<&str> = vec!["symmetry_y", "symmetry_z"];
    let (mut soup, mut tags, mut line) = (Vec::new(), Vec::new(), Vec::new());
    for (region, points) in outline(lift) {
        let tag = names.iter().position(|n| *n == region).unwrap_or_else(|| {
            names.push(region);
            names.len() - 1
        });
        for w in points.windows(2) {
            let (a, b) = (w[0], w[1]);
            let n = ((b[0] - a[0]).hypot(b[1] - a[1]) / 4.0).ceil().max(1.0) as usize;
            let point = |i: usize| match i {
                0 => a,
                i if i == n => b,
                i => [0, 1].map(|k| a[k] + (b[k] - a[k]) * i as f64 / n as f64),
            };
            for i in 0..n {
                let (p, q) = (point(i), point(i + 1));
                line.push(p);
                for j in 0..AROUND {
                    soup.push([at(p, j), at(q, j), at(q, j + 1)]);
                    soup.push([at(p, j), at(q, j + 1), at(p, j + 1)]);
                    tags.extend([tag as u32; 2]);
                }
            }
        }
    }
    for [a, b, c] in triangles_of(&line) {
        // y = 0 lies at the end of the quarter turn, z = 0 at its start, and they look away from each other
        soup.push([a, b, c].map(|p| at(p, AROUND)));
        soup.push([a, c, b].map(|p| at(p, 0)));
        tags.extend([0, 1]);
    }
    let mut s = TriSurface::from_soup(&soup, 0.0);
    s.tags = tags;
    let faults = surface_faults(&s);
    assert!(faults.is_empty(), "{faults:?}");
    let shells = orient_shells(&mut s);
    assert_eq!((shells.count, shells.volumes), (1, 1), "{shells:?}");
    let names = (0..).zip(names.iter().map(|n| n.to_string())).collect();
    (s, names)
}

/// How much an edge may grow from one place to the next, for each length between them (amendment 6).
const GRADING: f64 = 0.25;

/// The edge wanted at the distance `r` from the axis and at `x`, mm: that of the gap, the jet and the port, each growing with the
/// distance from there, and at most that of the cylinder.
fn edge_at(x: f64, r: f64, lift: f64, [gap, jet, port, cylinder]: [f64; 4]) -> f64 {
    let off = |v: f64, lo: f64, hi: f64| (lo - v).max(v - hi).max(0.0);
    let from = |h: f64, x0: f64, x1: f64, r0: f64, r1: f64| h + GRADING * off(x, x0, x1).hypot(off(r, r0, r1));
    from(gap, cone_top() - 4.0 - lift, 6.0, 16.0, 23.5)
        .min(from(jet, 0.0, 35.0, 0.0, 30.0))
        .min(from(port, 0.0, 141.0, 0.0, 30.0))
        .min(cylinder)
}

/// [`edge_at`] for the tetrahedra: cubes of that edge at the centres of a grid that is as fine as they are.
fn sizes_in_space(lift: f64, edges: [f64; 4]) -> NearSize {
    const CORNERS: [[f64; 3]; 8] = [
        [-0.5, -0.5, -0.5],
        [0.5, -0.5, -0.5],
        [0.5, 0.5, -0.5],
        [-0.5, 0.5, -0.5],
        [-0.5, -0.5, 0.5],
        [0.5, -0.5, 0.5],
        [0.5, 0.5, 0.5],
        [-0.5, 0.5, 0.5],
    ];
    const SIDES: [[usize; 4]; 6] = [
        [0, 3, 2, 1],
        [4, 5, 6, 7],
        [0, 1, 5, 4],
        [2, 3, 7, 6],
        [0, 4, 7, 3],
        [1, 2, 6, 5],
    ];
    let wide = 20.0;
    let mut open: Vec<(Vec3, f64)> = (0..90)
        .map(|n| [n % 10, n / 10 % 3, n / 30])
        .map(|[i, j, k]| {
            (
                [
                    -50.0 + wide * i as f64,
                    wide * (j as f64 + 0.5),
                    wide * (k as f64 + 0.5),
                ],
                wide,
            )
        })
        .collect();
    let (mut points, mut cells) = (Vec::new(), Vec::new());
    while let Some((c, side)) = open.pop() {
        let edge = edge_at(c[0], c[1].hypot(c[2]), lift, edges);
        if side > edge {
            open.extend(CORNERS.map(|d| ([0, 1, 2].map(|k| c[k] + 0.5 * side * d[k]), 0.5 * side)));
            continue;
        }
        let first = points.len();
        points.extend(CORNERS.map(|d| [0, 1, 2].map(|k| (c[k] + edge * d[k]) * 1e-3)));
        cells.push(SIDES.map(|f| f.map(|p| first + p).to_vec()).to_vec());
    }
    NearSize::of(&Mesh::from_cell_faces(points, &cells, &[]).unwrap())
}

const WALLS: [&str; 7] = ["body", "valve", "port", "seat", "tap", "plate", "cylinder"];

/// Writes `valve.rcfdmesh` into `dir`; what the mesh is.
fn build(dir: &Path, lift: f64, sizes: &Sizes, with_layers: bool) -> Value {
    let (s, names) = surface(lift);
    let [gap, jet, port, _] = sizes.edges.map(|h| h * 1e-3);
    let wall = sizes.wall * 1e-3;
    let part = |from: f64, to: f64, r: f64, h: f64| SizeField::Box {
        lo: [from * 1e-3, -1e-3, -1e-3],
        hi: [to * 1e-3, r * 1e-3, r * 1e-3],
        h,
    };
    let mut opt = VolumeOptions::new(SizeField::Min(vec![
        SizeField::Uniform(wall),
        // the flat face of the valve is left out
        part(cone_top() - 4.0 - lift, 6.0, 23.5, gap),
        part(0.0, 35.0, 30.0, jet),
        part(0.0, 141.0, 30.0, port),
        SizeField::Curvature {
            theta: 0.3,
            h_min: gap,
            h_max: wall,
        },
    ]));
    opt.remesh.feature_angle_deg = 20.0;
    opt.remesh.gradient = GRADING;
    opt.tet.near = Some(Arc::new(sizes_in_space(lift, sizes.edges)));
    if with_layers {
        let (first, growth, count) = sizes.layers;
        let stack = WallLayers {
            first: first * 1e-3,
            growth,
            count,
        };
        opt.layers = WALLS.iter().map(|w| (w.to_string(), stack)).collect();
    }
    let begin = Instant::now();
    let made = volume_mesh(&s, &names, &opt).unwrap();
    let seconds = begin.elapsed().as_secs_f64();
    let mesh = made.mesh;
    let metrics = compute_metrics(&mesh);
    let angles = metrics.non_orthogonality;
    let ratios = metrics.volume_ratio;
    let inner = &angles[..mesh.n_internal_faces()];
    let steep = inner.iter().filter(|a| **a > 70.0).count() as f64 / inner.len() as f64;
    let area = |p: &str| -> f64 {
        let faces = mesh.patch(p).unwrap().faces();
        faces.map(|f| norm(mesh.face_area_vectors()[f])).sum()
    };
    let areas: BTreeMap<&str, f64> = mesh
        .patches()
        .iter()
        .map(|p| (p.name.as_str(), area(&p.name) * 1e6))
        .collect();
    let mut layers = BTreeMap::new();
    let (mut tets, mut bare) = (mesh.n_cells(), Vec::new());
    if let Some(r) = &made.layers {
        tets = r.tets;
        for ((_, g), m) in r.walls.iter().zip(&r.made) {
            layers.insert(
                names[&g.tag].clone(),
                json!({"count": g.area_count / g.area, "full": g.area_full / g.area, "first_mm": m.first.map(|h| h * 1e3)}),
            );
        }
        bare = r
            .bare
            .iter()
            .map(|b| format!("{:?} at {:?}, {} points", b.reason, b.place, b.points))
            .collect();
    }
    let v = json!({
        "cells": mesh.n_cells(), "tetrahedra": tets, "seconds": seconds, "tries": made.tries,
        "largest_angle": angles.iter().copied().fold(0.0, f64::max), "share_above_70": steep,
        "largest_ratio": ratios.iter().copied().fold(1.0, f64::max), "ratios_above_10": ratios.iter().filter(|r| **r > LIMIT_RATIO).count(),
        "volume_share": mesh.total_volume() * 1e9 / quarter_volume(&outline(lift)),
        "areas_mm2": areas, "layers": layers, "bare": bare,
    });
    let file = NativeMesh {
        mesh: Some(mesh),
        ..NativeMesh::default()
    };
    write_file(dir.join("valve.rcfdmesh"), &file).unwrap();
    v
}

/// Q4 (amendment 5): how far the volumes of two neighbouring cells may differ.
const LIMIT_RATIO: f64 = 10.0;

/// Q1, Q4, and with layers Q3 (amendment 2): the cones of valve and seat carry the count that was asked for.
fn check_mesh(m: &Value, with_layers: bool) {
    let f = |k: &str| m[k].as_f64().unwrap();
    assert!(f("largest_angle") <= 85.0, "{m}");
    assert!(f("share_above_70") <= 0.02, "{m}");
    assert!((f("volume_share") - 1.0).abs() <= 0.01, "{m}");
    assert!(f("largest_ratio") <= LIMIT_RATIO, "{m}");
    for wall in ["valve", "seat", "tap"] {
        let share = m["layers"][wall]["count"].as_f64().unwrap_or(0.0);
        assert!(!with_layers || share >= 0.9, "{wall}: {share}, {m}");
    }
}

const REPORTS: &str = r#"
[reports.flow_in]
type = "mass_flow"
patch = "inlet"
[reports.flow_out]
type = "mass_flow"
patch = "outlet"
[reports.p_tap]
type = "area_average"
patch = "tap"
field = "p"
"#;

/// Stage 1: no friction, the density-based solver.
fn case_without_friction(p0: f64) -> String {
    let mut t = format!(
        r#"[mesh]
source = "file"
file = "valve.rcfdmesh"
[solver]
algorithm = "compressible"
max_iterations = 200000
[compressible]
mode = "steady"
gamma = {GAMMA}
gas_constant = {R_GAS:?}
flux = "hllc"
rk_order = 2
cfl = 0.4
reconstruction = "tvd_minmod"
steady_tolerance = 1e-12
[compressible.initial.left]
density = {density:?}
pressure = {p0:?}
[convergence.flow]
monitor = "flow_out"
type = "window_range"
relative = true
window = 1500
tolerance = 1e-3
[boundaries.inlet]
compressible_bc = "total_inlet"
total_pressure_value = {p0:?}
temperature_value = {T0:?}
[boundaries.outlet]
compressible_bc = "pressure_outlet"
pressure_value = {OUTLET:?}
"#,
        density = p0 / (R_GAS * T0)
    );
    for wall in WALLS.iter().chain(&["symmetry_y", "symmetry_z"]) {
        t += &format!("[boundaries.{wall}]\ncompressible_bc = \"slip\"\n");
    }
    t + REPORTS
}

/// Stage 2: k-omega SST in a gas of variable density (amendment 1, the end of a run by amendment 2).
fn case_with_friction(p0: f64, outlet: f64) -> String {
    let mut t = format!(
        r#"[mesh]
source = "file"
file = "valve.rcfdmesh"
[fluid]
density = "ideal_gas"
mode = "compressible"
gamma = {GAMMA}
gas_constant = {R_GAS:?}
viscosity = 1.716e-5
viscosity_model = "sutherland"
density_scheme = "linear_upwind"
pressure_upwind = "flux"
convective_diagonal = "kept"
[energy]
enabled = true
viscous_heating = true
relax = 0.5
[initial]
velocity_expression_x = "{START:?} [m/s] * min(1.0, max(0.0, (x - 0.04 [m]) / 0.06 [m]))"
pressure = {p0:?}
temperature = {T0:?}
[turbulence]
model = "k_omega_sst"
k_initial = 4.7e-3
omega_initial = 125.0
[solver]
algorithm = "simplec"
alpha_u = 0.5
alpha_p = 0.3
convection = "linear_upwind"
linear_upwind_limiter = "barth_jespersen"
simplec_boundary_compensation = true
max_iterations = 20000
min_iterations = 3000
stop_when = "all"
tolerance_u = 1e-12
tolerance_p = 1e-12
[convergence.flow_in]
monitor = "flow_in"
type = "window_range"
relative = true
window = 1500
tolerance = 1e-3
[convergence.flow_out]
monitor = "flow_out"
type = "window_range"
relative = true
window = 1500
tolerance = 1e-3
[boundaries.inlet]
inlet = "stagnation"
total_pressure_value = {p0:?}
temperature_value = {T0:?}
velocity = "zero_gradient"
turbulence_spec = "values"
k_value = 4.7e-3
omega_value = 125.0
[boundaries.outlet]
velocity = "zero_gradient"
pressure = "fixed"
pressure_value = {outlet:?}
temperature = "zero_gradient"
[boundaries.symmetry_y]
velocity = "symmetry"
[boundaries.symmetry_z]
velocity = "symmetry"
"#
    );
    for wall in WALLS {
        t += &format!("[boundaries.{wall}]\nvelocity = \"fixed\"\n");
    }
    for wall in ["valve", "seat", "tap", "port"] {
        t += &format!("[reports.yplus_{wall}]\ntype = \"y_plus\"\npatch = \"{wall}\"\n");
    }
    t + REPORTS
}

fn rcfd(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rcfd")).args(args).output().unwrap()
}

/// Runs the case `text` in `dir`; the exit code, the seconds and what the program said.
fn run(dir: &Path, text: &str, more: &[&str]) -> (Option<i32>, f64, String) {
    let (case, out) = (dir.join("valve.toml"), dir.join("out"));
    std::fs::write(&case, text).unwrap();
    let (case, out) = (case.to_string_lossy(), out.to_string_lossy());
    let mut args = vec!["run", &case, "--out", &out, "--quiet"];
    args.extend(more);
    let begin = Instant::now();
    let o = rcfd(&args);
    let said = String::from_utf8_lossy(&o.stderr).into_owned();
    (o.status.code(), begin.elapsed().as_secs_f64(), said)
}

/// The last value of each monitor.
fn last_values(dir: &Path) -> BTreeMap<String, f64> {
    let text = std::fs::read_to_string(dir.join("out/monitors.json")).unwrap();
    let monitors: Value = serde_json::from_str(&text).unwrap();
    let series = monitors["series"].as_object().unwrap();
    let last = |v: &Value| v["y"].as_array()?.last()?.as_f64();
    series
        .iter()
        .map(|(k, v)| (k.clone(), last(v).unwrap_or(f64::NAN)))
        .collect()
}

fn own_folder(what: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rcfd-f1814-{what}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// C1.
#[test]
fn c1_the_ring_and_the_coefficient_of_a_known_flow() {
    for l in [&ONE, &TWO, &FOUR, &SIX] {
        let ring = smallest_ring(l.mm);
        println!("C1 lift {} mm: ring {ring:.2} mm2, registered {}", l.mm, l.ring);
        assert!((ring - l.ring).abs() <= 0.1, "{ring} against {}", l.ring);
        // a quarter of the flow without loss has the coefficient 1
        let c = discharge(-0.25 * ideal_flow(l.ring, l.p0), l.ring, l.p0);
        assert!((c - 1.0).abs() <= 1e-12, "{c}");
    }
    // by hand: 347.4 mm2, 268 kPa and 293 K pass 0.2198 kg/s
    let m = ideal_flow(FOUR.ring, FOUR.p0);
    assert!((m - 0.2198).abs() < 1e-4, "{m}");
}

/// The surface that is meshed is closed, looks outward everywhere and holds the quarter, at every lift.
#[test]
fn c2_the_surface_of_the_quarter_is_closed() {
    for l in [&ONE, &TWO, &FOUR, &SIX] {
        let (s, names) = surface(l.mm);
        let share = s.enclosed_volume() * 1e9 / quarter_volume(&outline(l.mm));
        println!("C2 lift {} mm: {} triangles, volume {share:.5}", l.mm, s.n_tris());
        assert_eq!(names.len(), 11);
        assert!((share - 1.0).abs() <= 0.002, "{share}");
    }
}

/// The fast mesh of F1, at 4 mm.
fn fast_mesh(dir: &Path) -> Value {
    let sizes = Sizes {
        edges: [1.3, 2.6, 3.0, 12.0],
        wall: 3.0,
        layers: (0.05, 1.5, 5),
    };
    build(dir, FOUR.mm, &sizes, true)
}

/// Runs `text` for `iterations` and asks that it got there and that nothing ran away; the seconds. No flow is shown: on this
/// mesh it means nothing.
fn holds(dir: &Path, text: &str, iterations: &str) -> f64 {
    let (code, seconds, said) = run(dir, text, &["--max-iterations", iterations]);
    // 5: stopped at the number of iterations; 6 would be a run that ran away
    assert_eq!(code, Some(5), "{said}");
    assert!(!said.contains("out of range"), "{said}");
    let v = last_values(dir);
    for flow in ["flow_in", "flow_out"] {
        let c = discharge(v[flow], FOUR.ring, FOUR.p0);
        assert!(c.is_finite() && c < 10.0, "{flow} is not bounded");
    }
    let tap = v["p_tap"] / FOUR.p0;
    assert!(tap > 0.0 && tap < 2.0, "the pressure at the tap is not bounded");
    seconds
}

/// F1.
#[test]
#[cfg_attr(debug_assertions, ignore = "a mesh and two short runs, run in release")]
fn f1_the_path_from_the_surface_to_the_coefficient() {
    let dir = own_folder("fast");
    let m = fast_mesh(&dir);
    println!("F1 {m}");
    let mut names: Vec<&str> = WALLS.to_vec();
    names.extend(["inlet", "outlet", "symmetry_y", "symmetry_z"]);
    names.sort_unstable();
    let have: Vec<&String> = m["areas_mm2"].as_object().unwrap().keys().collect();
    assert_eq!(have, names);
    holds(&dir, &case_without_friction(FOUR.p0), "10");
    holds(&dir, &case_with_friction(FOUR.p0, OUTLET), "10");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The start of stage 2 on the fast mesh, long enough to see a late runaway (amendment 3).
#[test]
#[ignore = "heavy: 1500 iterations on the fast mesh (ADR 1870)"]
fn the_start_of_stage_2_holds() {
    let dir = own_folder("start");
    let m = fast_mesh(&dir);
    let seconds = holds(&dir, &case_with_friction(FOUR.p0, OUTLET), "1500");
    let _ = std::fs::remove_dir_all(&dir);
    println!("TIME {} cells: 1500 iterations in {seconds:.0} s", m["cells"]);
}

/// A registered mesh at 4 mm: built, valid, with layers, without jumps (amendments 2 and 5). No flow is calculated.
fn mesh_proof(level: usize) {
    let dir = own_folder("mesh");
    let m = build(&dir, FOUR.mm, &sizes(GAP_FOUR, level), true);
    println!("MESH 4 mm level {level} {m}");
    check_mesh(&m, true);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
#[ignore = "heavy: the coarse mesh at 4 mm (ADR 1870), run once on a hosted machine"]
fn mesh_proof_4mm() {
    mesh_proof(0);
}

#[test]
#[ignore = "heavy: the medium mesh at 4 mm (ADR 1870), run once on a hosted machine"]
fn mesh_proof_4mm_medium() {
    mesh_proof(1);
}

/// The fast mesh of F1 has no jumps either (amendment 6).
#[test]
#[ignore = "a mesh of about 100 000 cells (ADR 1870), run once on a hosted machine"]
fn mesh_proof_fast() {
    let dir = own_folder("fast");
    let m = fast_mesh(&dir);
    println!("MESH fast {m}");
    check_mesh(&m, true);
    let _ = std::fs::remove_dir_all(&dir);
}

/// The cost of an iteration of stage 2 on the coarse mesh (amendment 2). It prints no flow and no coefficient.
#[test]
#[ignore = "heavy: a mesh and 220 iterations (ADR 1870), run once on a hosted machine"]
fn time_of_an_iteration() {
    let dir = own_folder("time");
    let m = build(&dir, FOUR.mm, &sizes(GAP_FOUR, 0), true);
    let text = case_with_friction(FOUR.p0, OUTLET);
    let mut seconds = Vec::new();
    for n in ["20", "200"] {
        let (code, s, said) = run(&dir, &text, &["--max-iterations", n]);
        println!("TIME {n} iterations: exit {code:?}, {s:.1} s; {said}");
        seconds.push(s);
        assert_eq!(code, Some(5), "ended before {n} iterations");
    }
    let _ = std::fs::remove_dir_all(&dir);
    let each = (seconds[1] - seconds[0]) / 180.0;
    println!("TIME {} cells: {each:.3} s for an iteration", m["cells"]);
}

fn results_file() -> PathBuf {
    let dir =
        PathBuf::from(std::env::var_os("RCFD_F1814_OUT").expect("RCFD_F1814_OUT names the folder of the results"));
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("results.jsonl")
}

/// One registered run: its line goes into the results whether it settled or not.
fn record(name: &str, lift: &Lift, sizes: &Sizes, text: &str, with_layers: bool) {
    let file = results_file();
    let dir = own_folder(name);
    let mesh = build(&dir, lift.mm, sizes, with_layers);
    println!("{name}: {mesh}");
    check_mesh(&mesh, with_layers);
    // below the five hours of a hosted job
    let (code, seconds, said) = run(&dir, text, &["--max-elapsed", "16200"]);
    let v = last_values(&dir);
    let (inflow, outflow) = (v["flow_in"].abs(), v["flow_out"].abs());
    let r = json!({
        "name": name, "lift": lift.mm, "mesh": mesh, "exit": code, "seconds": seconds, "said": said, "last": v,
        "cd": discharge(outflow, lift.ring, lift.p0), "measured": lift.measured, "p0_over_tap": lift.p0 / v["p_tap"],
        "settled": code == Some(0) && (inflow / outflow - 1.0).abs() <= 0.005,
    });
    println!("{name}: {r}");
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(file)
        .unwrap();
    writeln!(f, "{r}").unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(r["settled"], true, "{name} did not settle");
}

fn without_friction(name: &str, lift: &Lift, gap: f64, level: usize) {
    record(name, lift, &sizes(gap, level), &case_without_friction(lift.p0), false);
}

fn with_friction(name: &str, lift: &Lift, gap: f64, level: usize, outlet: f64) {
    record(
        name,
        lift,
        &sizes(gap, level),
        &case_with_friction(lift.p0, outlet),
        true,
    );
}

#[test]
#[ignore = "heavy record (ADR 1870), stage 1: 4 mm, coarse; goes first"]
fn euler_4mm_coarse() {
    without_friction("euler_4mm_coarse", &FOUR, GAP_FOUR, 0);
}

#[test]
#[ignore = "heavy record (ADR 1870), stage 1: 4 mm, medium"]
fn euler_4mm_medium() {
    without_friction("euler_4mm_medium", &FOUR, GAP_FOUR, 1);
}

#[test]
#[ignore = "heavy record (ADR 1870), stage 1: 2 mm, coarse"]
fn euler_2mm_coarse() {
    without_friction("euler_2mm_coarse", &TWO, GAP_TWO, 0);
}

#[test]
#[ignore = "heavy record (ADR 1870), stage 1: 6 mm, medium"]
fn euler_6mm_medium() {
    without_friction("euler_6mm_medium", &SIX, GAP_SIX, 1);
}

#[test]
#[ignore = "heavy record (ADR 1870), stage 2: 4 mm, coarse; goes first"]
fn sst_4mm_coarse() {
    with_friction("sst_4mm_coarse", &FOUR, GAP_FOUR, 0, OUTLET);
}

#[test]
#[ignore = "heavy record (ADR 1870), stage 2: 4 mm, medium"]
fn sst_4mm_medium() {
    with_friction("sst_4mm_medium", &FOUR, GAP_FOUR, 1, OUTLET);
}

#[test]
#[ignore = "heavy record (ADR 1870), stage 2: 4 mm, fine"]
fn sst_4mm_fine() {
    with_friction("sst_4mm_fine", &FOUR, GAP_FOUR, 2, OUTLET);
}

#[test]
#[ignore = "heavy record (ADR 1870), stage 2: 2 mm, coarse"]
fn sst_2mm_coarse() {
    with_friction("sst_2mm_coarse", &TWO, GAP_TWO, 0, OUTLET);
}

#[test]
#[ignore = "heavy record (ADR 1870), stage 2: 2 mm, medium"]
fn sst_2mm_medium() {
    with_friction("sst_2mm_medium", &TWO, GAP_TWO, 1, OUTLET);
}

#[test]
#[ignore = "heavy record (ADR 1870), stage 2: 6 mm, coarse"]
fn sst_6mm_coarse() {
    with_friction("sst_6mm_coarse", &SIX, GAP_SIX, 0, OUTLET);
}

#[test]
#[ignore = "heavy record (ADR 1870), stage 2: 6 mm, medium"]
fn sst_6mm_medium() {
    with_friction("sst_6mm_medium", &SIX, GAP_SIX, 1, OUTLET);
}

#[test]
#[ignore = "heavy record (ADR 1870), stage 2, K1: 4 mm, medium, 130 kPa behind the port"]
fn sst_4mm_outlet_130() {
    with_friction("sst_4mm_outlet_130", &FOUR, GAP_FOUR, 1, 130e3);
}

#[test]
#[ignore = "heavy record (ADR 1870), stage 2, V7: 1 mm, coarse; reported, not judged"]
fn sst_1mm_coarse() {
    let sizes = Sizes {
        edges: [0.14, 1.2, 1.5, 6.0],
        wall: 1.5,
        layers: (0.0060, 1.3, 9),
    };
    let text = case_with_friction(ONE.p0, OUTLET);
    record("sst_1mm_coarse", &ONE, &sizes, &text, true);
}

/// E1 to E3, V1 to V5, K1. Every row is printed before the first miss fails the test.
#[test]
#[ignore = "reads the results of the records (ADR 1870) in RCFD_F1814_OUT"]
fn judge_the_records() {
    let text = std::fs::read_to_string(results_file()).unwrap();
    let all: Vec<Value> = text.lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    let cd = |name: &str| -> f64 {
        let of: Vec<&Value> = all.iter().filter(|r| r["name"] == name).collect();
        assert_eq!(of.len(), 1, "{name}: each registered run is made once");
        // what did not settle is a miss in every row
        let settled = of[0]["settled"] == true;
        of[0]["cd"].as_f64().filter(|_| settled).unwrap_or(f64::NAN)
    };
    let mut missed = Vec::new();
    let mut row = |id: &str, value: f64, ok: bool| {
        println!("{id}: {value:.4}, {}", if ok { "met" } else { "MISSED" });
        if !ok {
            missed.push(id.to_string());
        }
    };
    let changed = |a: f64, b: f64| (a / b - 1.0).abs();
    for (name, l) in [
        ("euler_2mm_coarse", &TWO),
        ("euler_4mm_medium", &FOUR),
        ("euler_6mm_medium", &SIX),
    ] {
        let c = cd(name);
        row(&format!("E1 {name}"), c, c <= 1.0);
        row(&format!("E2 {name}"), c, c >= l.measured * (1.0 - MEASUREMENT));
    }
    let e3 = changed(cd("euler_4mm_coarse"), cd("euler_4mm_medium"));
    row("E3", e3, e3 <= LIMIT_MESH);
    for (id, name, l) in [
        ("V1", "sst_4mm_fine", &FOUR),
        ("V2", "sst_2mm_medium", &TWO),
        ("V3", "sst_6mm_medium", &SIX),
    ] {
        let off = cd(name) / l.measured - 1.0;
        row(id, off, off.abs() <= LIMIT);
    }
    let [coarse, medium, fine] = ["coarse", "medium", "fine"].map(|m| cd(&format!("sst_4mm_{m}")));
    let v4 = changed(medium, fine);
    row("V4", v4, v4 <= LIMIT_MESH);
    for l in ["2mm", "6mm"] {
        let v5 = changed(cd(&format!("sst_{l}_coarse")), cd(&format!("sst_{l}_medium")));
        println!("V5 {l}, coarse against medium: {v5:.4}; band {:.4}", band(v5, 1.0));
    }
    let order = ((coarse - medium) / (medium - fine)).ln() / RATIO.ln();
    println!("V5 4mm: order {order:.2}");
    // V8 (amendment 2): the band has to leave the verdict of V1 standing; without an order between 1 and 2 the first is taken
    let p = if order.is_finite() { order.clamp(1.0, 2.0) } else { 1.0 };
    let v8 = band(v4, p);
    row("V8", v8, v8 <= LIMIT);
    let k1 = changed(cd("sst_4mm_outlet_130"), medium);
    row("K1", k1, k1 <= LIMIT_OUTLET);
    println!("V7: {:.4} beside {}", cd("sst_1mm_coarse"), ONE.measured);
    assert!(missed.is_empty(), "missed: {missed:?}");
}

/// The error band of the finer of two meshes whose results differ by `change`, with the order `p` and the usual factor 1.25.
fn band(change: f64, p: f64) -> f64 {
    1.25 * change / (RATIO.powf(p) - 1.0)
}
