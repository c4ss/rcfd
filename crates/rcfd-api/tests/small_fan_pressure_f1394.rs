// ADR 1501: the record of this file, the primary ADR of its tests.
//! F-1394 (ADR 1501): the pressure rise of the small 120 mm fan with `tvd_minmod`, whether a run ends in the same flow from another
//! start, and the flow behind the blade. No validation: no measured data of this fan exist. The runs are made with the ignored
//! test `run_one_mesh` of `small_fan_mesh_study_f1351.rs`; this file writes the start of a run on another mesh and reads the fields.
//! In the suite: the start file (P1), the rules (P2). Ignored, chosen by the environment:
//!
//! - `write_a_start`: `F1394_SOURCE` (case file and restart file without their extension), `F1394_TARGET` (case file of the run),
//!   `F1394_OUT` (the restart file to write);
//! - `the_flow_behind_the_blade`: `F1394_FIELDS` (cases as for `F1394_SOURCE`, separated by `;`).

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_mesh::fan::Station;
use rcfd_mesh::fan_design::ComputerFan;
use rcfd_post::remap::{RemapMethod, Remapper};
use serde_json::{json, Value};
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
#[ignore = "writes the start file of a run of ADR 1501 (F-1394), chosen by the environment"]
fn write_a_start() {
    let env = |k: &str| std::env::var(k).unwrap_or_else(|_| panic!("{k}"));
    let mut from = load(&env("F1394_SOURCE"));
    let mut to = new(&std::fs::read_to_string(env("F1394_TARGET")).unwrap());
    transfer(&mut from, &mut to);
    to.save_restart(Path::new(&env("F1394_OUT"))).unwrap();
    println!("START {} cells from {}", to.geom.n_cells(), from.geom.n_cells());
}

#[test]
#[ignore = "reads the stored fields of ADR 1427 and ADR 1501 (F-1394), chosen by the environment"]
fn the_flow_behind_the_blade() {
    let fan = ComputerFan::rom_reference();
    let (hub, shroud) = (fan.r_hub, fan.r_tip + fan.tip_gap);
    let annulus = std::f64::consts::PI * (shroud * shroud - hub * hub);
    let mut radii = Vec::new();
    let mut worst = 0.0f64;
    for at in std::env::var("F1394_FIELDS").expect("F1394_FIELDS").split(';') {
        let sim = load(at);
        let g = &sim.geom;
        let still = |x: &[f64; 3], w: &[f64; 3]| [w[0] - OMEGA * x[1], w[1] + OMEGA * x[0], w[2]];
        for (name, slab) in SLABS {
            let u = &sim.velocity().values;
            let cells = (g.mesh.cell_centres().iter().zip(g.mesh.cell_volumes()).zip(u))
                .map(|((x, v), w)| (*x, *v, still(x, w)));
            let b = behind(cells, slab, hub, shroud);
            let miss = b.axial * annulus / FLOW - 1.0;
            worst = worst.max(miss.abs());
            println!(
                "BEHIND {at} {name}: mean radius {:.2} mm, backflow in {:.1} % of the volume, flow {:+.2} %; axial {:.2?} m/s; swirl {:.2?} m/s; share {:.3?}",
                1e3 * b.radius,
                1e2 * b.back,
                1e2 * miss,
                b.rings.map(|r| r[0]),
                b.rings.map(|r| r[1]),
                b.rings.map(|r| r[2])
            );
            if name == "S1" {
                radii.push(b.radius);
            }
        }
        // the parts of the pressure at the outlet, averaged with the flow
        let (cf, ub, pb) = (
            g.mesh.face_centres(),
            sim.velocity().boundary_values(g),
            sim.boundary_field("p").unwrap(),
        );
        let (mut q, mut parts) = (0.0, [0.0; 4]);
        for f in g.mesh.patch("outlet").unwrap().faces() {
            let (s, b, x) = (sim.flux()[f], f - g.n_internal, cf[f]);
            let (c, r) = (still(&x, &ub[b]), x[0].hypot(x[1]));
            let (swirl, radial) = ((x[0] * c[1] - x[1] * c[0]) / r, (x[0] * c[0] + x[1] * c[1]) / r);
            q += s;
            for (sum, v) in parts
                .iter_mut()
                .zip([pb[b], 0.5 * c[2] * c[2], 0.5 * swirl * swirl, 0.5 * radial * radial])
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
    if let [a, b, k] = radii[..] {
        println!(
            "SHIFT: {:.2}, {:.2}, {:.2} mm: {}",
            1e3 * a,
            1e3 * b,
            1e3 * k,
            if shifted([a, b, k]) { "found again" } else { "not found" }
        );
    }
    assert!(worst <= 0.02, "W3: {worst}");
}
