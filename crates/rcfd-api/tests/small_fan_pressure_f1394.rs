// ADR 1501: the record of this file, the primary ADR of its tests.
//! F-1394 (ADR 1501): the pressure rise of the small 120 mm fan with `tvd_minmod`, whether a run ends in the same flow from another
//! start, and the flow behind the blade. No validation: no measured data of this fan exist. The runs are made with the ignored
//! test `run_one_mesh` of `small_fan_mesh_study_f1351.rs`; this file writes the start of a run on another mesh and reads the fields.
//! In the suite: the start file (P1), the rules (P2), the section of a mesh with a plane (P3). Ignored, chosen by the environment:
//!
//! - `write_a_start`: `F1394_SOURCE` (case file and restart file without their extension), `F1394_TARGET` (case file of the run),
//!   `F1394_OUT` (the restart file to write);
//! - `w4_the_flow_through_a_plane_known_miss`: `F1394_FIELDS` (cases as for `F1394_SOURCE`, separated by `;`); `w3_the_flow_of_a_slab_known_miss`
//!   is its first form, with whole cells in place of cut ones.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_io::container::{mesh_from_bytes, Container};
use rcfd_mesh::fan::Station;
use rcfd_mesh::fan_design::ComputerFan;
use rcfd_mesh::Mesh;
use rcfd_post::remap::{RemapMethod, Remapper};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::Path;

const RHO: f64 = 1.2;
const BLADES: f64 = 7.0;
const FLOW: f64 = 0.018_368_35;
/// Total rise of the reduced-order model [Pa], the scale of the static rise.
const SCALE: f64 = 32.6437;
const OMEGA: f64 = 3000.0 * std::f64::consts::TAU / 60.0;
/// The slabs behind the blade [m].
const SLABS: [(&str, [f64; 2]); 3] = [("S1", [0.042, 0.048]), ("S2", [0.060, 0.070]), ("S3", [0.085, 0.095])];
const RINGS: usize = 5;
/// The planes behind the blade [m], the middles of the slabs.
const PLANES: [f64; 3] = [0.045, 0.065, 0.090];

/// Two ends of one mesh and scheme, each torque, total and static rise and whether its run settled: the rule of ADR 1501.
fn same_end(a: ([f64; 3], bool), b: ([f64; 3], bool)) -> bool {
    let limit = if a.1 { 0.005 } else { 0.01 };
    let share = |i: usize| ((b.0[i] - a.0[i]) / a.0[i]).abs();
    a.1 == b.1 && share(0) <= limit && share(1) <= limit && (b.0[2] - a.0[2]).abs() <= limit * SCALE
}

/// Whether the mean radius of the flow [m] on the meshes A, B and K shows the outward shift.
fn shifted([a, b, k]: [f64; 3]) -> bool {
    k - b >= 1e-3 && k - b >= 3.0 * (b - a).abs()
}

/// Which flow stands in the duct behind the blade, by the mean radius [m] of the flow at 90 mm.
fn kind(radius: f64) -> &'static str {
    if radius >= 0.040 {
        "fills the duct"
    } else if radius <= 0.037 {
        "jet at the hub"
    } else {
        "between"
    }
}

/// A cell: its centre, its volume and its velocity in the frame at rest.
type Cell = ([f64; 3], f64, [f64; 3]);

#[derive(Debug)]
struct Behind {
    /// Mean radius of the flow [m], mean axial speed [m/s] and share of the volume in which the air goes back.
    radius: f64,
    axial: f64,
    back: f64,
    /// Axial speed, swirl [m/s] and share of the flow in rings of equal width.
    rings: [[f64; 3]; RINGS],
}

/// The flow in a slab of z over the span from `hub` to `shroud`, weighted with the volume.
fn behind(cells: impl Iterator<Item = Cell>, slab: [f64; 2], hub: f64, shroud: f64) -> Behind {
    let (mut all, mut flow, mut moment, mut back) = (0.0, 0.0, 0.0, 0.0);
    let mut rings = [[0.0; 3]; RINGS];
    for (x, volume, u) in cells.filter(|c| c.0[2] >= slab[0] && c.0[2] <= slab[1]) {
        let r = x[0].hypot(x[1]);
        let weight = volume;
        all += weight;
        flow += weight * u[2];
        moment += weight * u[2] * r;
        if u[2] < 0.0 {
            back += weight;
        }
        let ring = &mut rings[(((r - hub) / (shroud - hub) * RINGS as f64) as usize).min(RINGS - 1)];
        ring[0] += weight;
        ring[1] += weight * u[2];
        ring[2] += weight * (x[0] * u[1] - x[1] * u[0]) / r;
    }
    Behind {
        radius: moment / flow,
        axial: flow / all,
        back: back / all,
        rings: rings.map(|[v, a, s]| [a / v, s / v, a / flow]),
    }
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

/// Brings velocity, pressure, `k`, `omega` and the eddy viscosity of `from` to the mesh of `to`, which has made no iteration.
fn transfer(from: &mut Simulation, to: &mut Simulation) {
    let state = from.turbulence_model_mut().unwrap().restart_state().unwrap();
    let (source, target) = (from.geom.mesh.clone(), to.geom.mesh.clone());
    let smooth = Remapper::new(&source, &target, RemapMethod::Gradient).unwrap();
    let nearest = Remapper::new(&source, &target, RemapMethod::Nearest).unwrap();
    let s = from.simple_solver().unwrap();
    let (u, p) = (smooth.vector(&s.u.values).unwrap(), smooth.scalar(&s.p.values).unwrap());
    to.simple_solver_mut().unwrap().set_fields(u, p).unwrap();
    let model = to.turbulence_model_mut().unwrap();
    let mut new = model.restart_state().unwrap();
    for (name, values) in &mut new {
        let old = &state.iter().find(|x| x.0 == *name).unwrap().1;
        match name.as_str() {
            "k" | "omega" | "nut" => *values = nearest.scalar(old).unwrap(),
            "started" => values.clone_from(old),
            _ => {}
        }
    }
    model.restore_state(&new).unwrap();
}

/// A case with its restart file; `at` is the path of both without the extension.
fn load(at: &str) -> Simulation {
    let mut sim = new(&std::fs::read_to_string(format!("{at}.toml")).unwrap());
    let file = format!("{at}.rcfd");
    sim.restart_from(Path::new(&file), RemapMethod::Gradient, None).unwrap();
    sim
}

fn new(text: &str) -> Simulation {
    Simulation::new(&Case::parse_toml(text).unwrap()).unwrap_or_else(|e| panic!("{e:?}"))
}

/// The passage of the small fan on a mesh of `counts`, for P1; only the mesh, the walls and the model matter there.
fn passage(counts: [usize; 9], first: f64) -> Simulation {
    let f = ComputerFan::rom_reference().axial_fan(0, 0.03, 0.04);
    let list = |get: fn(&Station) -> f64| -> Vec<f64> { f.stations.iter().map(get).collect() };
    let mut fan = json!({
        "topology": "c_grid", "c_grid_construction": "offset_seam_refinable",
        "n_blades": f.n_blades, "r_hub": f.r_hub, "r_tip": f.r_tip, "tip_clearance": f.tip_clearance,
        "axial_extent": f.axial_extent, "z_le_root": f.z_le_root,
        "station_radius": list(|s| s.radius), "station_chord": list(|s| s.chord),
        "station_stagger": list(|s| s.stagger.to_degrees()), "station_camber": list(|s| s.camber),
        "station_camber_pos": list(|s| s.camber_pos), "station_thickness": list(|s| s.thickness),
        "station_sweep": list(|s| s.sweep), "station_lean": list(|s| s.lean),
        "first_cell_height": first, "growth": 1.2
    });
    let keys = [
        "n_up", "n_chord", "n_down", "n_side", "n_nose", "n_core", "n_span", "n_gap", "n_bl",
    ];
    for (k, n) in keys.iter().zip(counts) {
        fan[*k] = json!(n);
    }
    let wall = json!({"velocity": "fixed"});
    let case: Value = json!({
        "title": "one passage of the small fan (F-1394, not validated)",
        "mesh": {"source": "generator", "generator": "axial_fan_sector", "fan": fan},
        "physics": {"nu": 1.5e-5, "rho": RHO},
        "turbulence": {"model": "k_omega_sst"},
        "initial": {"velocity": [0.0, 0.0, 2.0]},
        "boundaries": {
            "inlet": {"velocity": "fixed", "velocity_value": [0.0, 0.0, 2.0], "turbulence": "inlet",
                      "turbulence_spec": "values", "k_value": 6e-4, "omega_value": 10.0},
            "outlet": {"velocity": "zero_gradient", "pressure": "fixed", "pressure_value": 0.0},
            "hub": wall, "blade": wall, "shroud": wall
        },
        "solver": {"algorithm": "simplec", "convection": "upwind", "max_iterations": 10}
    });
    new(&Case::from_json(&case).unwrap_or_else(|e| panic!("{e:?}")).to_toml())
}

/// Fields that differ from cell to cell: a linear velocity, and a turbulence that grows along z by orders of magnitude.
fn fill(sim: &mut Simulation) {
    let c = sim.geom.mesh.cell_centres().to_vec();
    let u = c.iter().map(linear).collect();
    let p = c.iter().map(|x| 3.0 + 40.0 * x[0]).collect();
    sim.simple_solver_mut().unwrap().set_fields(u, p).unwrap();
    let model = sim.turbulence_model_mut().unwrap();
    let mut state = model.restart_state().unwrap();
    for (name, values) in &mut state {
        let (a, b) = match name.as_str() {
            "k" => (1e-3, 40.0),
            "omega" => (1e3, 60.0),
            "nut" => (1e-6, 20.0),
            _ => continue,
        };
        *values = c.iter().map(|x| a * (b * x[2]).exp()).collect();
    }
    model.restore_state(&state).unwrap();
}

fn linear(x: &[f64; 3]) -> [f64; 3] {
    [
        1.0 + 50.0 * x[1],
        -2.0 + 30.0 * x[2] - 20.0 * x[0],
        3.0 + 40.0 * x[0] - 10.0 * x[1] + 5.0 * x[2],
    ]
}

fn turbulence(sim: &mut Simulation, name: &str) -> Vec<f64> {
    let state = sim.turbulence_model_mut().unwrap().restart_state().unwrap();
    state.into_iter().find(|s| s.0 == name).unwrap().1
}

const A: [usize; 9] = [8, 28, 16, 8, 4, 2, 20, 12, 4];
const COARSER: [usize; 9] = [6, 22, 12, 6, 3, 2, 14, 8, 3];

#[test]
fn p1_the_start_file_holds_the_fields_of_the_other_run() {
    let mut from = passage(A, 5e-5);
    fill(&mut from);
    // the same mesh: everything comes back
    let mut same = passage(A, 5e-5);
    transfer(&mut from, &mut same);
    let solver = |s: &Simulation| {
        let s = s.simple_solver().unwrap();
        (s.u.values.clone(), s.p.values.clone())
    };
    assert_eq!(solver(&from), solver(&same));
    for name in ["k", "omega", "nut"] {
        assert_eq!(turbulence(&mut from, name), turbulence(&mut same, name), "{name}");
    }
    // another mesh: the linear velocity, and values of the turbulence that lie within those of the source
    let mut other = passage(COARSER, 6.5e-5);
    transfer(&mut from, &mut other);
    let c = other.geom.mesh.cell_centres().to_vec();
    let (u, _) = solver(&other);
    let (mut most, mut sum) = (0.0f64, 0.0);
    for (x, v) in c.iter().zip(&u) {
        let want = linear(x);
        most = most.max((0..3).map(|d| want[d] * want[d]).sum::<f64>().sqrt());
        sum += (0..3).map(|d| (v[d] - want[d]).powi(2)).sum::<f64>().sqrt();
    }
    let error = sum / c.len() as f64 / most;
    println!(
        "P1: a linear velocity on {} cells of {}: error {error:.2e}",
        c.len(),
        from.geom.n_cells()
    );
    assert!(error <= 1e-2, "{error}");
    for name in ["k", "omega", "nut"] {
        let (old, now) = (turbulence(&mut from, name), turbulence(&mut other, name));
        assert_eq!(now.len(), c.len());
        let ends = |v: &[f64]| v.iter().fold((f64::MAX, 0.0f64), |a, x| (a.0.min(*x), a.1.max(*x)));
        let (o, n) = (ends(&old), ends(&now));
        assert!(n.0 > 0.0 && n.0 >= o.0 && n.1 <= o.1, "{name} {o:?} {n:?}");
        assert!(n.1 > 5.0 * n.0, "{name} varies: {n:?}");
    }
    // the file starts a run on its mesh exactly
    let file = std::env::temp_dir().join(format!("f1394-{}.rcfd", std::process::id()));
    other.save_restart(&file).unwrap();
    let mut run = passage(COARSER, 6.5e-5);
    let report = run.restart_from(&file, RemapMethod::Gradient, None).unwrap();
    std::fs::remove_file(&file).unwrap();
    assert_eq!(report["restart"], "exact");
    assert_eq!(solver(&run), solver(&other));
    assert_eq!(turbulence(&mut run, "omega"), turbulence(&mut other, "omega"));
}

#[test]
fn p2_the_rules_on_made_up_numbers() {
    let a = [3e-3, 30.0, 20.0];
    let off = |t: f64, p: f64, s: f64| [a[0] * (1.0 + t), a[1] * (1.0 + p), a[2] + s * SCALE];
    for (settled, limit) in [(true, 0.005), (false, 0.01)] {
        let (inside, outside) = (0.99 * limit, 1.01 * limit);
        let same = |b: [f64; 3]| same_end((a, settled), (b, settled));
        assert!(same(a) && same(off(inside, -inside, inside)) && same(off(-inside, inside, -inside)));
        assert!(!same(off(outside, 0.0, 0.0)) && !same(off(0.0, -outside, 0.0)));
        assert!(!same(off(0.0, 0.0, outside)) && !same(off(0.0, 0.0, -outside)));
    }
    assert!(!same_end((a, true), (a, false)) && !same_end((a, false), (a, true)));

    assert!(shifted([0.0420, 0.0420, 0.04301]) && !shifted([0.0420, 0.0420, 0.04299]));
    assert!(shifted([0.0410, 0.0420, 0.04501]) && !shifted([0.0410, 0.0420, 0.04499]));
    assert!(shifted([0.0430, 0.0420, 0.04501]) && !shifted([0.0430, 0.0420, 0.04499]));
    assert!(!shifted([0.0420, 0.0420, 0.0390]));

    assert_eq!(
        [0.0401, 0.0399, 0.0371, 0.0369].map(kind),
        ["fills the duct", "between", "between", "jet at the hub"]
    );

    // five rings of 1 m from 1 m to 6 m, one cell of volume r in each; the innermost goes back; a sixth cell lies outside the slab
    let axial = [-1.0, 1.0, 2.0, 2.0, 1.0];
    let cell = |i: usize, z: f64| -> Cell {
        let (r, turn) = (1.5 + i as f64, 0.7 * i as f64);
        let (c, s) = (turn.cos(), turn.sin());
        // 3 m/s of swirl and 4 m/s outwards
        ([r * c, r * s, z], r, [4.0 * c - 3.0 * s, 4.0 * s + 3.0 * c, axial[i]])
    };
    let cells = (0..5).map(|i| cell(i, 0.5)).chain([cell(2, 1.5)]);
    let b = behind(cells, [0.0, 1.0], 1.0, 6.0);
    let radii = [1.5, 2.5, 3.5, 4.5, 5.5];
    let flow: f64 = radii.iter().zip(axial).map(|(r, u)| r * u).sum();
    let moment: f64 = radii.iter().zip(axial).map(|(r, u)| r * r * u).sum();
    let near = |x: f64, y: f64| assert!((x - y).abs() <= 1e-12 * y.abs().max(1.0), "{x} {y}");
    near(b.radius, moment / flow);
    near(b.axial, flow / 17.5);
    near(b.back, 1.5 / 17.5);
    for (i, ring) in b.rings.iter().enumerate() {
        near(ring[0], axial[i]);
        near(ring[1], 3.0);
        near(ring[2], radii[i] * axial[i] / flow);
    }
}

#[test]
fn p3_the_section_of_a_mesh_with_a_plane() {
    let near = |x: f64, y: f64| assert!((x - y).abs() <= 1e-9 * y.abs().max(1e-3), "{x} {y}");
    // corners out of order and one of them twice
    let (area, at) = polygon(&[[3.0, 1.0], [1.0, 1.0], [3.0, 2.0], [1.0, 2.0], [3.0, 1.0]]);
    near(area, 2.0);
    near(at[0], 2.0);
    near(at[1], 1.5);
    let (area, at) = polygon(&[[0.0, 3.0], [0.0, 0.0], [3.0, 0.0]]);
    near(area, 4.5);
    near(at[0], 1.0);
    near(polygon(&[[0.0, 0.0], [1.0, 1.0]]).0, 0.0);
    // two upright boxes of 1 by 1 by 1 beside each other, the second with its top moved by 1 along y; and a prism that lies along x
    let hex = |a: [usize; 8]| -> Vec<Vec<usize>> {
        [
            [0, 3, 2, 1],
            [4, 5, 6, 7],
            [0, 1, 5, 4],
            [1, 2, 6, 5],
            [2, 3, 7, 6],
            [3, 0, 4, 7],
        ]
        .iter()
        .map(|f| f.iter().map(|&i| a[i]).collect())
        .collect()
    };
    let corner = |x: f64, y: f64, z: f64| [[x, y, z], [x + 1.0, y, z], [x + 1.0, y + 1.0, z], [x, y + 1.0, z]];
    let mut points = [corner(0.0, 0.0, 0.0), corner(0.0, 0.0, 1.0)].concat();
    points.extend([corner(5.0, 0.0, 0.0), corner(5.0, 1.0, 1.0)].concat());
    points.extend([
        [9.0, 0.0, 0.0],
        [9.0, 2.0, 0.0],
        [9.0, 0.0, 1.0],
        [12.0, 0.0, 0.0],
        [12.0, 2.0, 0.0],
        [12.0, 0.0, 1.0],
    ]);
    let prism = [
        vec![16, 18, 17],
        vec![19, 20, 21],
        vec![16, 17, 20, 19],
        vec![17, 18, 21, 20],
        vec![18, 16, 19, 21],
    ];
    let cells = [
        hex([0, 1, 2, 3, 4, 5, 6, 7]),
        hex([8, 9, 10, 11, 12, 13, 14, 15]),
        prism.to_vec(),
    ];
    let mesh = Mesh::from_cell_faces(points, &cells, &[]).unwrap();
    for z in [0.25, 0.6] {
        let cut = section(&mesh, z);
        assert_eq!(cut.iter().map(|c| c.0).collect::<Vec<_>>(), [0, 1, 2]);
        for (c, want) in cut.iter().zip([
            (1.0, [0.5, 0.5]),
            (1.0, [5.5, 0.5 + z]),
            (6.0 * (1.0 - z), [10.5, 1.0 - z]),
        ]) {
            near(c.1, want.0);
            near(c.2[0], want.1[0]);
            near(c.2[1], want.1[1]);
        }
        near(cut.iter().map(|c| c.1).sum::<f64>(), 2.0 + 6.0 * (1.0 - z));
    }
    assert!(section(&mesh, 1.5).is_empty() && section(&mesh, -0.5).is_empty());
    // the passage: the cuts cover the space between hub and casing, and a plane outside cuts nothing
    let sim = passage(COARSER, 6.5e-5);
    let (hub, shroud, all) = annulus();
    let m = &sim.geom.mesh;
    let z = m
        .points()
        .iter()
        .fold((f64::MAX, f64::MIN), |a, p| (a.0.min(p[2]), a.1.max(p[2])));
    assert!(section(m, z.0 - 1e-3).is_empty() && section(m, z.1 + 1e-3).is_empty());
    for z in PLANES {
        let cut = section(m, z);
        let sum = BLADES * cut.iter().map(|c| c.1).sum::<f64>();
        println!(
            "P3: at z {z} {} cells, area {:+.3e} of the annulus",
            cut.len(),
            sum / all - 1.0
        );
        assert!((sum / all - 1.0).abs() <= 0.02);
        assert!(cut
            .iter()
            .all(|c| (hub * 0.99..=shroud).contains(&c.2[0].hypot(c.2[1]))));
    }
}

#[test]
#[ignore = "writes the start file of a run of ADR 1501 (F-1394), chosen by the environment"]
fn write_a_start() {
    let env = |k: &str| std::env::var(k).unwrap_or_else(|_| panic!("{k}"));
    let mut from = load(&env("F1394_SOURCE"));
    let mut to = new(&std::fs::read_to_string(env("F1394_TARGET")).unwrap());
    transfer(&mut from, &mut to);
    to.save_restart(Path::new(&env("F1394_OUT"))).unwrap();
    println!("START {} cells from {}", to.geom.n_cells(), from.geom.n_cells());
}

/// Mesh, velocity, flux and outlet pressure of a restart file. The file is read without its case, because the generator gives
/// another mesh on another system (ADR 1466).
fn stored(at: &str) -> (Mesh, Vec<[f64; 3]>, Vec<f64>, Vec<f64>) {
    let c = Container::read_file(format!("{at}.rcfd")).unwrap();
    let u = c.get_f64s("u").unwrap();
    (
        mesh_from_bytes(c.get("mesh").unwrap()).unwrap(),
        u.chunks_exact(3).map(|u| [u[0], u[1], u[2]]).collect(),
        c.get_f64s("phi").unwrap(),
        c.get_f64s("bc.outlet.p").unwrap(),
    )
}

/// The velocity of a point of the rotating passage in the frame at rest.
fn still(x: &[f64; 3], w: &[f64; 3]) -> [f64; 3] {
    [w[0] - OMEGA * x[1], w[1] + OMEGA * x[0], w[2]]
}

fn annulus() -> (f64, f64, f64) {
    let fan = ComputerFan::rom_reference();
    let (hub, shroud) = (fan.r_hub, fan.r_tip + fan.tip_gap);
    (hub, shroud, std::f64::consts::PI * (shroud * shroud - hub * hub))
}

fn tell(at: &str, name: &str, b: &Behind, miss: f64) {
    println!(
        "BEHIND {at} {name}: mean radius {:.2} mm, backflow in {:.1} %, flow {:+.2} %; axial {:.2?} m/s; swirl {:.2?} m/s; share {:.3?}",
        1e3 * b.radius,
        1e2 * b.back,
        1e2 * miss,
        b.rings.map(|r| r[0]),
        b.rings.map(|r| r[1]),
        b.rings.map(|r| r[2])
    );
}

fn tell_shift(radii: &[f64]) {
    if let [a, b, k] = *radii {
        let answer = if shifted([a, b, k]) { "found again" } else { "not found" };
        println!("SHIFT: {:.2}, {:.2}, {:.2} mm: {answer}", 1e3 * a, 1e3 * b, 1e3 * k);
    }
}

#[test]
#[ignore = "known miss of W3 (ADR 1501, F-1394): the flow of whole cells in a slab is off by up to 22 %; reads stored fields"]
fn w3_the_flow_of_a_slab_known_miss() {
    let (hub, shroud, area) = annulus();
    let (mut radii, mut worst) = (Vec::new(), 0.0f64);
    for at in std::env::var("F1394_FIELDS").expect("F1394_FIELDS").split(';') {
        let (m, u, ..) = stored(at);
        for (name, slab) in SLABS {
            let cells =
                (m.cell_centres().iter().zip(m.cell_volumes()).zip(&u)).map(|((x, v), w)| (*x, *v, still(x, w)));
            let b = behind(cells, slab, hub, shroud);
            let miss = b.axial * area / FLOW - 1.0;
            worst = worst.max(miss.abs());
            tell(at, name, &b, miss);
            if name == "S1" {
                radii.push(b.radius);
            }
        }
    }
    tell_shift(&radii);
    assert!(worst <= 0.02, "W3: {worst}");
}

#[test]
#[ignore = "known miss of W4 (ADR 1501, F-1394): 65 mm behind the origin the flow of the cuts is off by up to 5 %; reads stored fields"]
fn w4_the_flow_through_a_plane_known_miss() {
    let (hub, shroud, area) = annulus();
    let (mut radii, mut worst) = (Vec::new(), [0.0f64; 2]);
    for at in std::env::var("F1394_FIELDS").expect("F1394_FIELDS").split(';') {
        let (m, u, phi, p_out) = stored(at);
        for z in PLANES {
            let cells: Vec<Cell> = (section(&m, z).into_iter())
                .map(|(c, a, x)| (x, a, still(&m.cell_centres()[c], &u[c])))
                .collect();
            let all = BLADES * cells.iter().map(|c| c.1).sum::<f64>() / area - 1.0;
            let b = behind(cells.into_iter(), [z, z], hub, shroud);
            let miss = (1.0 + all) * b.axial * area / FLOW - 1.0;
            worst = [worst[0].max(all.abs()), worst[1].max(miss.abs())];
            tell(at, &format!("z {:.0} mm, area {:+.3} %", 1e3 * z, 1e2 * all), &b, miss);
            if z == PLANES[0] {
                radii.push(b.radius);
            }
            if z == PLANES[2] {
                println!("KIND {at}: {}", kind(b.radius));
            }
        }
        // the parts of the pressure at the outlet, averaged with the flow; the velocity there is that of the cell
        let (mut q, mut parts) = (0.0, [0.0; 4]);
        for (f, p) in m.patch("outlet").unwrap().faces().zip(&p_out) {
            let (s, x) = (phi[f], m.face_centres()[f]);
            let (c, r) = (still(&x, &u[m.owner()[f]]), x[0].hypot(x[1]));
            let (swirl, radial) = ((x[0] * c[1] - x[1] * c[0]) / r, (x[0] * c[0] + x[1] * c[1]) / r);
            q += s;
            for (sum, v) in parts
                .iter_mut()
                .zip([*p, 0.5 * c[2] * c[2], 0.5 * swirl * swirl, 0.5 * radial * radial])
            {
                *sum += s * v;
            }
        }
        println!(
            "OUTLET {at}: flow {:.6e} m^3/s, static {:.3} Pa, dynamic of the axial, swirling, radial speed {:.3?} Pa",
            BLADES * q,
            RHO * parts[0] / q,
            [1, 2, 3].map(|i| RHO * parts[i] / q)
        );
    }
    tell_shift(&radii);
    assert!(worst[0] <= 0.02 && worst[1] <= 0.02, "W4: {worst:?}");
}
