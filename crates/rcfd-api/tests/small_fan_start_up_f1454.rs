// ADR 1593: the record of this file, the primary ADR of its tests.
//! F-1454 (ADR 1593): which of the two flows of the small 120 mm fan (ADR 1554) the calculation reaches from a start that belongs to
//! neither. No validation: no measured data of this fan exist. In the suite: the outlet in radial equilibrium of a frame that speeds
//! up (O1 to O3), a cut inside the run-up (P1), the rules and the angle (P2). Ignored, chosen by the environment: `run_a_start`.
//! The harness between the parts of a run is that of `small_fan_in_time_f1431.rs`, with a frame whose speed grows.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_fv::ddt::History;
use rcfd_fv::pimple::{PimpleState, StepInfo};
use rcfd_io::container::Container;
use rcfd_mesh::Mesh;
use rcfd_turb::RestartState;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

const RHO: f64 = 1.2;
const BLADES: f64 = 7.0;
const OMEGA: f64 = 314.159_265_358_979_3;
/// Mean axial speed of the inflow [m/s].
const INFLOW: f64 = 1.936_837_233_253_508_6;
/// Total rise of the reduced-order model [Pa], the scale of the rises.
const SCALE: f64 = 32.6437;
/// The flow-through time `F` [s].
const F: f64 = 0.065;
/// The plane where the flow is named [m], and the readings of it per `F`.
const PLANE: f64 = 0.090;
const READINGS: usize = 10;
/// The share of speed and flow at which a run-up starts.
const FIRST: f64 = 0.05;
/// How often a step is made and taken back to give the outlet its memory.
const REPEATS: usize = 20;

const TORQUE: usize = 0;
const STATIC: usize = 1;
const TOTAL: usize = 2;
const BACK: usize = 3;
const BALANCE: usize = 4;
const COURANT: usize = 5;
const COLUMNS: usize = 6;
/// One step: torque [N m], static and total rise [Pa], share of backflow at the outlet, mass balance, largest Courant number.
type Row = [f64; COLUMNS];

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

/// Mean, smallest and largest value of a column.
fn over(rows: &[Row], column: usize) -> [f64; 3] {
    let v = rows.iter().map(|r| r[column]);
    [
        v.clone().sum::<f64>() / rows.len() as f64,
        v.clone().fold(f64::MAX, f64::min),
        v.fold(f64::MIN, f64::max),
    ]
}

/// Whether two sets of means agree: the torque within `share` of itself, both rises within `share` of the scale.
fn agree(a: &[Row], b: &[Row], share: f64) -> bool {
    let d = |c: usize| (over(b, c)[0] - over(a, c)[0]).abs();
    d(TORQUE) <= share * over(a, TORQUE)[0].abs() && d(STATIC) <= share * SCALE && d(TOTAL) <= share * SCALE
}

#[derive(Debug, PartialEq, Clone, Copy)]
enum End {
    StandsStill,
    TooLong,
}

/// Whether a run of `per` steps per `F` ends here, at least `least` and at most `most` times `F` long: the rule of ADR 1554. A run
/// shorter than `4 F` has no means to compare and ends at its length.
fn end(rows: &[Row], per: usize, least: usize, most: usize) -> Option<End> {
    let n = rows.len();
    if n % per != 0 || n < least * per {
        None
    } else if n >= 4 * per && agree(&rows[n - 4 * per..n - 2 * per], &rows[n - 2 * per..], 0.005) {
        Some(End::StandsStill)
    } else {
        (n >= most * per).then_some(End::TooLong)
    }
}

/// The kind that stands over these readings of the mean radius [m], or that the flow changes.
fn stands(radii: &[f64]) -> &'static str {
    let first = kind(radii[0]);
    if radii.iter().all(|r| kind(*r) == first) {
        first
    } else {
        "changes"
    }
}

/// Whether two runs, each with the rows and the kind of its last `2 F`, end in one flow.
fn one_flow(a: (&[Row], &str), b: (&[Row], &str)) -> bool {
    a.1 == b.1 && a.1 != "changes" && agree(a.0, b.0, 0.01)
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

/// Speed and flow of the fan over time: they grow evenly from `FIRST` to full speed at `time` [s]; at once with `time = 0`.
#[derive(Debug, Clone, Copy)]
struct RunUp {
    time: f64,
}

impl RunUp {
    fn share(&self, t: f64) -> f64 {
        if t >= self.time {
            1.0
        } else {
            FIRST + (1.0 - FIRST) * t / self.time
        }
    }
    /// The speed at the start [1/s] and its growth [1/s^2].
    fn law(&self) -> (f64, f64) {
        (FIRST * OMEGA, (1.0 - FIRST) * OMEGA / self.time)
    }
    /// The angle of the rotor before full speed, as a case writes it.
    fn angle(&self) -> String {
        let (a, b) = self.law();
        format!("{a:?} [1/s] * t + {:?} [1/s^2] * t * t", 0.5 * b)
    }
}

/// The velocity of a point of the passage in the frame at rest, the rotor turning at `share` of its speed.
fn still(x: &[f64; 3], w: &[f64; 3], share: f64) -> [f64; 3] {
    [w[0] - share * OMEGA * x[1], w[1] + share * OMEGA * x[0], w[2]]
}

/// Mean absolute total pressure [Pa] of the flow through a patch in +z, the flow [m^3/s] and the share that goes the other way.
fn through(sim: &Simulation, patch: &str, share: f64) -> [f64; 3] {
    let g = &sim.geom;
    let (cf, sf) = (g.mesh.face_centres(), g.mesh.face_area_vectors());
    let (ub, pb) = (sim.velocity().boundary_values(g), sim.boundary_field("p").unwrap());
    let (mut q, mut e, mut back) = (0.0, 0.0, 0.0);
    for f in g.mesh.patch(patch).unwrap().faces() {
        let (b, s) = (f - g.n_internal, sim.flux()[f] * sf[f][2].signum());
        let c = still(&cf[f], &ub[b], share);
        q += s;
        e += s * (pb[b] + 0.5 * (c[0] * c[0] + c[1] * c[1] + c[2] * c[2]));
        back += (-s).max(0.0);
    }
    [RHO * e / q, BLADES * q, back / q]
}

/// Makes a step of a fan in its run-up or at full speed. The outlet takes the velocity, and so the speed, of the start of the step.
fn step(sim: &mut Simulation, fan: RunUp) -> Row {
    let s = sim.pimple_solver().unwrap();
    let (now, dt) = (s.time, sim.case.get("solver.dt").unwrap().as_f64().unwrap());
    sim.set_radial_frame_rate("outlet", fan.share(now) * OMEGA).unwrap();
    sim.step();
    assert!(!sim.diverged(), "the run diverged: {:?}", sim.failure());
    let (share, inflow) = (fan.share(now + dt), fan.share(now + dt) * INFLOW);
    let last = *sim.pimple_solver().unwrap().history.last().unwrap();
    let m = |k: &str| sim.monitors.last(k).unwrap_or(f64::NAN);
    let (from, to) = (through(sim, "inlet", share), through(sim, "outlet", share));
    let row = [
        -BLADES * (m("m_blade") + m("m_hub")),
        RHO * (m("p_out") - m("p_in") - 0.5 * inflow * inflow),
        to[0] - from[0],
        to[2],
        (to[1] / from[1] - 1.0).abs(),
        last.courant,
    ];
    assert!(row.iter().all(|x| x.is_finite()), "{row:?}");
    row
}

/// What a run in time goes on from. `Simulation::save_restart` refuses it for an outlet in radial equilibrium.
#[derive(Debug, Clone)]
struct State {
    flow: PimpleState,
    turbulence: RestartState,
}

fn state(sim: &mut Simulation) -> State {
    State {
        flow: sim.pimple_solver().unwrap().snapshot(),
        turbulence: sim.turbulence_model_mut().unwrap().restart_state().unwrap(),
    }
}

fn set(sim: &mut Simulation, s: &State) {
    sim.pimple_solver_mut().unwrap().restore(&s.flow).unwrap();
    sim.turbulence_model_mut()
        .unwrap()
        .restore_state(&s.turbulence)
        .unwrap();
}

/// Sets the state; the outlet, whose pressure is half of that of the step before, gets its memory from steps that are made and taken
/// back. A frame in its run-up also needs its last two speeds: with `speeds` it makes the two steps that end there.
fn go_on(sim: &mut Simulation, s: &State, fan: RunUp, speeds: bool) {
    let now = s.flow.time;
    sim.set_radial_frame_rate("outlet", fan.share(now) * OMEGA).unwrap();
    let dt = sim.case.get("solver.dt").unwrap().as_f64().unwrap();
    let before = if speeds && now < fan.time { 2 } else { 0 };
    for i in 0..REPEATS + before {
        let mut from = s.clone();
        if i >= REPEATS {
            from.flow.time = now - (REPEATS + before - i) as f64 * dt;
        }
        set(sim, &from);
        sim.step();
        assert!(!sim.diverged());
    }
    set(sim, s);
}

fn put_history(c: &mut Container, name: &str, h: &History) {
    c.put_f64s(&format!("{name}.old"), &h.old);
    for (part, v) in [("older", &h.older), ("oldest", &h.oldest)] {
        if let Some(v) = v {
            c.put_f64s(&format!("{name}.{part}"), v);
        }
    }
    let size = |x: Option<f64>| x.unwrap_or(f64::NAN);
    c.put_f64s(&format!("{name}.dt"), &[size(h.dt_old), size(h.dt_older)]);
}

fn get_history(c: &Container, name: &str) -> History {
    let all = |part: &str| c.get_f64s(&format!("{name}.{part}")).unwrap();
    let some = |part: &str| c.get(&format!("{name}.{part}")).map(|_| all(part));
    let dt = all("dt");
    let size = |x: f64| (!x.is_nan()).then_some(x);
    History {
        old: all("old"),
        older: some("older"),
        dt_old: size(dt[0]),
        oldest: some("oldest"),
        dt_older: size(dt[1]),
    }
}

fn to_container(s: &State) -> Container {
    let (mut c, f) = (Container::new(), &s.flow);
    c.put_f64s("u", &f.u.iter().flatten().copied().collect::<Vec<_>>());
    c.put_f64s("p", &f.p);
    c.put_f64s("phi", &f.phi);
    c.put_f64s("clock", &[f.time, f.step_no as f64]);
    for (k, h) in f.hist_u.iter().enumerate() {
        put_history(&mut c, &format!("u{k}"), h);
    }
    put_history(&mut c, "flux", &f.phi_hist);
    if let Some(l) = f.last {
        let counts = [l.step as f64, l.p_iters as f64];
        let l = [
            l.time,
            l.dt,
            l.courant,
            l.continuity,
            l.res_u,
            l.res_p,
            counts[0],
            counts[1],
        ];
        c.put_f64s("last", &l);
    }
    for (name, v) in &s.turbulence {
        c.put_f64s(&format!("turb.{name}"), v);
    }
    c
}

/// `like`: the state of a run of the same case, for the names of the turbulence.
fn from_container(c: &Container, like: &State) -> State {
    let all = |name: &str| c.get_f64s(name).unwrap();
    let clock = all("clock");
    State {
        flow: PimpleState {
            u: all("u").chunks_exact(3).map(|u| [u[0], u[1], u[2]]).collect(),
            p: all("p"),
            phi: all("phi"),
            time: clock[0],
            step_no: clock[1] as usize,
            hist_u: [0, 1, 2].map(|k| get_history(c, &format!("u{k}"))),
            phi_hist: get_history(c, "flux"),
            last: c.get("last").map(|_| {
                let l = all("last");
                StepInfo {
                    step: l[6] as usize,
                    time: l[0],
                    dt: l[1],
                    courant: l[2],
                    continuity: l[3],
                    res_u: l[4],
                    res_p: l[5],
                    p_iters: l[7] as usize,
                }
            }),
        },
        turbulence: (like.turbulence.iter())
            .map(|(name, _)| (name.clone(), all(&format!("turb.{name}"))))
            .collect(),
    }
}

/// The steady case as a run in time; before full speed the frame, the inflow and the start grow with the rotor.
fn in_time(steady: &Case, dt: f64, fan: RunUp, running_up: bool) -> Simulation {
    let mut c = steady.tree.to_json();
    for (k, v) in [
        ("algorithm", json!("pimple")),
        ("time_scheme", json!("bdf2")),
        ("dt", json!(dt)),
        ("end_time", json!(1e3)),
        ("n_outer", json!(2)),
        ("n_correctors", json!(2)),
        ("consistent_correctors", json!({"enabled": true})),
        ("periodic_partner", json!("implicit")),
    ] {
        c["solver"][k] = v;
    }
    if running_up {
        let (a, b) = fan.law();
        c["motions"]["rotor"] = json!({"kind": "prescribed", "axis": [0.0, 0.0, 1.0], "angle_expression": fan.angle()});
        c["sources"]["frame"] =
            json!({"type": "rotating_frame", "motion": "rotor", "laboratory_walls": ["shroud"], "centrifugal": true});
        c["boundaries"]["shroud"] = json!({"velocity": "fixed", "turbulence": "wall"});
        c["boundaries"]["outlet"]["radial_frame_rate"] = json!(a);
        let inlet = &mut c["boundaries"]["inlet"];
        let speed = format!("({a:?} [1/s] + {b:?} [1/s^2] * t)");
        inlet["velocity_expression_x"] = json!(format!("{speed} * y"));
        inlet["velocity_expression_y"] = json!(format!("-{speed} * x"));
        let (u, du) = (FIRST * INFLOW, (1.0 - FIRST) * INFLOW / fan.time);
        inlet["velocity_expression_z"] = json!(format!("{u:?} [m/s] + {du:?} [m/s^2] * t"));
        c["initial"]["velocity"] = json!([0.0, 0.0, u]);
        c["initial"]["velocity_expression_x"] = json!(format!("{a:?} [1/s] * y"));
        c["initial"]["velocity_expression_y"] = json!(format!("-{a:?} [1/s] * x"));
    }
    new(&Case::from_json(&c).unwrap_or_else(|e| panic!("{e:?}")))
}

fn new(c: &Case) -> Simulation {
    Simulation::new(c).unwrap_or_else(|e| panic!("{e:?}"))
}

/// The small fan at its design point, one passage of a coarse mesh, steady.
fn coarse() -> Case {
    let (ex, ey) = ("314.1592653589793 [1/s] * y", "-314.1592653589793 [1/s] * x");
    let moment = |p: &str| json!({"type": "moment", "patch": p, "direction": [0.0, 0.0, 1.0]});
    let mean = |p: &str| json!({"type": "area_average", "patch": p, "field": "p"});
    let case: Value = json!({
        "title": "rom_reference, one passage of a coarse mesh (F-1431, not validated)",
        "mesh": {"source": "generator", "generator": "axial_fan_sector", "fan": {
            "topology": "c_grid", "c_grid_construction": "offset_seam_refinable", "n_blades": 7, "r_hub": 0.0215, "r_tip": 0.058,
            "tip_clearance": 0.001, "axial_extent": 0.095, "z_le_root": 0.032, "first_cell_height": 6.5e-5, "growth": 1.2,
            "station_radius": [0.0215, 0.03975, 0.058], "station_chord": [0.016, 0.029, 0.036],
            "station_stagger": [69.8, 75.4, 77.6], "station_camber": [0.0, 0.0, 0.0], "station_camber_pos": [0.4, 0.4, 0.4],
            "station_thickness": [0.055, 0.042, 0.035], "station_sweep": [0.0, 0.0, 0.0],
            "station_lean": [0.0, 0.002775073510670984, 0.00809832772925369],
            "n_up": 6, "n_chord": 22, "n_down": 12, "n_side": 6, "n_nose": 3, "n_core": 2, "n_span": 14, "n_gap": 8, "n_bl": 3
        }},
        "physics": {"nu": 1.5e-5, "rho": RHO},
        "turbulence": {"model": "k_omega_sst", "stop_on_runaway": false},
        "initial": {"velocity": [0.0, 0.0, INFLOW], "velocity_expression_x": ex, "velocity_expression_y": ey},
        "boundaries": {
            "inlet": {
                "velocity": "fixed", "velocity_value": [0.0, 0.0, INFLOW], "velocity_expression_x": ex,
                "velocity_expression_y": ey, "turbulence": "inlet", "turbulence_spec": "values",
                "k_value": 0.000562700770217566, "omega_value": 8.249332790299926
            },
            "outlet": {
                "bc_kind": "radial_equilibrium_outlet", "radial_reference": "area_average", "bc_pressure": 0.0,
                "radial_frame_rate": OMEGA
            },
            "hub": {"velocity": "fixed"},
            "blade": {"velocity": "fixed"},
            "shroud": {
                "velocity": "moving_wall", "wall_rotation_rate": -OMEGA, "wall_velocity_projection": "tangential",
                "turbulence": "wall"
            }
        },
        "sources": {"frame": {
            "type": "rotating_frame", "rotation_axis": [0.0, 0.0, 1.0], "angular_velocity": OMEGA, "centrifugal": true
        }},
        "solver": {"algorithm": "simplec", "convection": "upwind", "max_iterations": 100_000},
        "reports": {"m_blade": moment("blade"), "m_hub": moment("hub"), "p_in": mean("inlet"), "p_out": mean("outlet")}
    });
    Case::from_json(&case).unwrap_or_else(|e| panic!("{e:?}"))
}

/// An empty annulus with an axial flow without swirl; its frame speeds up from 0 to 1 rad/s in one second, or turns at 1 rad/s.
fn annulus(speeds_up: bool) -> Simulation {
    let spin = if speeds_up {
        json!({"kind": "prescribed", "axis": [0.0, 0.0, 1.0], "angle_expression": "0.5 * (t / 1 [s] - sin(pi * t / 1 [s]) / pi)"})
    } else {
        json!({"kind": "prescribed", "axis": [0.0, 0.0, 1.0], "angular_velocity": 1.0})
    };
    let rate = if speeds_up {
        "(0.5 [1/s] * (1 - cos(pi * t / 1 [s])))"
    } else {
        "(1 [1/s])"
    };
    let (x, y) = (format!("{rate} * y"), format!("-{rate} * x"));
    let first = if speeds_up {
        ("0 [1/s] * y", "0 [1/s] * x")
    } else {
        ("1 [1/s] * y", "-1 [1/s] * x")
    };
    let case = json!({
        "title": "an empty annulus in a frame that speeds up (F-1454)",
        "mesh": {"generator": "annulus_3d", "nx": 48, "ny": 16, "nz": 4, "r_in": 0.5, "r_out": 1.0, "lz": 0.5},
        "physics": {"nu": 0.01, "rho": 1.0},
        "initial": {"velocity": [0.0, 0.0, 1.0], "velocity_expression_x": first.0, "velocity_expression_y": first.1},
        "motions": {"spin": spin},
        "sources": {"frame": {"type": "rotating_frame", "motion": "spin", "laboratory_walls": ["inner", "outer"]}},
        "boundaries": {
            "inner": {"velocity": "fixed"}, "outer": {"velocity": "fixed"},
            "zmin": {"velocity": "fixed", "velocity_value": [0.0, 0.0, 1.0], "velocity_expression_x": x, "velocity_expression_y": y},
            "zmax": {"bc_kind": "radial_equilibrium_outlet", "radial_reference": "hub", "radial_frame_rate": 1.0}
        },
        "solver": {
            "algorithm": "pimple", "convection": "central", "time_scheme": "bdf2", "n_outer": 3, "n_correctors": 2, "dt": 0.02,
            "end_time": 100.0, "momentum_rel_tol": 1e-12, "pressure_rel_tol": 1e-12
        }
    });
    new(&Case::from_json(&case).unwrap_or_else(|e| panic!("{e:?}")))
}

/// Largest pressure at the outlet of the annulus.
fn at_the_outlet(sim: &Simulation) -> f64 {
    let p = sim.boundary_field("p").unwrap();
    let faces = sim.geom.mesh.patch("zmax").unwrap().faces();
    faces.map(|f| p[f - sim.geom.n_internal].abs()).fold(0.0, f64::max)
}

#[test]
fn o1_o2_the_outlet_follows_the_speed_of_the_frame() {
    let speed = |t: f64| 0.5 * (1.0 - (std::f64::consts::PI * t).cos());
    let (mut told, mut fixed) = (annulus(true), annulus(true));
    let (mut worst, mut half) = (0.0f64, 0.0);
    for i in 0..50 {
        told.set_radial_frame_rate("zmax", speed(0.02 * i as f64)).unwrap();
        told.step();
        fixed.step();
        assert!(!told.diverged() && !fixed.diverged());
        // the first pressure is made while the case is built, with the rate that the case has; it halves at each step
        if i >= 12 {
            worst = worst.max(at_the_outlet(&told));
        }
        if i == 25 {
            half = at_the_outlet(&fixed);
        }
    }
    println!("O1: {worst:.2e}; O2: {half:.3e} of (Omega R)^2");
    assert!(worst <= 1e-3, "O1 {worst}");
    assert!(half >= 0.05, "O2 {half}");
    assert!(told.set_radial_frame_rate("outer", 1.0).is_err());
}

#[test]
fn o3_the_rate_of_the_case_changes_no_bit() {
    let (mut a, mut b) = (annulus(false), annulus(false));
    for _ in 0..10 {
        b.set_radial_frame_rate("zmax", 1.0).unwrap();
        a.step();
        b.step();
    }
    let all = |s: &Simulation| {
        let s = s.pimple_solver().unwrap();
        (s.u.values.clone(), s.p.values.clone(), s.phi.clone())
    };
    assert!(at_the_outlet(&a) > 0.0 || a.flux().iter().any(|q| *q != 0.0));
    assert_eq!(all(&a), all(&b));
}

#[test]
fn p1_a_cut_in_the_run_up_does_not_show() {
    let (case, fan) = (coarse(), RunUp { time: F });
    let mut whole = in_time(&case, 1e-4, fan, true);
    for _ in 0..10 {
        step(&mut whole, fan);
    }
    let kept = state(&mut whole);
    let back = from_container(&to_container(&kept), &kept);
    let want: Vec<Row> = (0..8).map(|_| step(&mut whole, fan)).collect();
    let off = |speeds: bool| -> f64 {
        let mut part = in_time(&case, 1e-4, fan, true);
        go_on(&mut part, &back, fan, speeds);
        (want.iter())
            .map(|w| (step(&mut part, fan)[STATIC] - w[STATIC]).abs())
            .fold(0.0, f64::max)
    };
    let (with, without) = (off(true), off(false));
    println!(
        "P1: static rise {:.4} Pa; a cut moves it by {with:.2e} Pa, without the speeds by {without:.2e} Pa",
        want[7][STATIC]
    );
    assert!(with <= 0.1 * without, "{with} {without}");
}

/// The flows of ADR 1554: name, kind, torque [N m], static and total rise [Pa] over the last `2 F`.
const KNOWN: [(&str, &str, [f64; 3]); 2] = [
    ("D", "fills the duct", [3.1287e-3, 23.198, 32.168]),
    ("J", "jet at the hub", [3.1457e-3, 16.749, 31.199]),
];

/// Which flow of ADR 1554 a run ends in, by the rows and the kind of its last `2 F`.
fn known(rows: &[Row], kind: &str) -> &'static str {
    let [t, s, p] = [TORQUE, STATIC, TOTAL].map(|c| over(rows, c)[0]);
    let of = |(_, k, m): &&(&str, &str, [f64; 3])| {
        *k == kind
            && one_flow(
                (&[[m[0], m[1], m[2], 0.0, 0.0, 0.0]], kind),
                (&[[t, s, p, 0.0, 0.0, 0.0]], kind),
            )
    };
    KNOWN.iter().find(of).map_or("neither", |k| k.0)
}

#[test]
fn p2_the_known_flows_and_the_angle_of_the_run_up() {
    let row = |m: [f64; 3], t: f64, s: f64, p: f64| -> [Row; 1] {
        [[m[0] * (1.0 + t), m[1] + s * SCALE, m[2] + p * SCALE, 0.0, 0.0, 0.0]]
    };
    for (name, kind, m) in KNOWN {
        assert_eq!(known(&row(m, 0.0099, -0.0099, 0.0099), kind), name);
        for off in [
            row(m, 0.0101, 0.0, 0.0),
            row(m, 0.0, -0.0101, 0.0),
            row(m, 0.0, 0.0, 0.0101),
        ] {
            assert_eq!(known(&off, kind), "neither");
        }
        for other in ["changes", "between"] {
            assert_eq!(known(&row(m, 0.0, 0.0, 0.0), other), "neither");
        }
    }
    assert_eq!(known(&row(KNOWN[0].2, 0.0, 0.0, 0.0), KNOWN[1].1), "neither");

    // the frame has the speed that the inflow and the outlet are given
    let fan = RunUp { time: 0.39 };
    assert_eq!([fan.share(0.0), fan.share(0.39), fan.share(1.0)], [FIRST, 1.0, 1.0]);
    assert_eq!(RunUp { time: 0.0 }.share(0.0), 1.0);
    let (a, b) = fan.law();
    for (t, share) in [(0.0, 0.05), (0.195, 0.525), (0.39, 1.0)] {
        assert!(((a + b * t) / OMEGA - share).abs() <= 1e-9);
        assert!((fan.share(t) - share).abs() <= 1e-9);
    }
    // and the case that is written says so
    let mut sim = in_time(&coarse(), 1e-4, fan, true);
    for _ in 0..2 {
        step(&mut sim, fan);
        let t = sim.pimple_solver().unwrap().time;
        let speed = sim.monitors.last("frame_speed_frame").unwrap();
        assert!((speed / OMEGA - fan.share(t)).abs() <= 1e-9, "{speed}");
    }
}

/// A detour of the flow rate (ADR 1593, amendment 1): up over `ramp` [s], held, and down again, `length` [s] in all, to `most` times
/// the design flow.
#[derive(Debug, Clone, Copy)]
struct Detour {
    from: f64,
    ramp: f64,
    length: f64,
    most: f64,
}

impl Detour {
    fn share(&self, t: f64) -> f64 {
        let up = (t - self.from) / self.ramp;
        let down = (self.from + self.length - t) / self.ramp;
        1.0 + (self.most - 1.0) * up.min(down).clamp(0.0, 1.0)
    }
    /// The axial velocity of the inflow, as a case writes it.
    fn inflow(&self) -> String {
        let (a, b, r) = (self.from, self.from + self.length, self.ramp);
        let share = format!("max(0, min(1, min((t - {a:?} [s]) / {r:?} [s], ({b:?} [s] - t) / {r:?} [s])))");
        format!("{INFLOW:?} [m/s] * (1 + {:?} * {share})", self.most - 1.0)
    }
    /// The case with this inflow.
    fn of(&self, steady: &Case) -> Case {
        let mut c = steady.tree.to_json();
        c["boundaries"]["inlet"]["velocity_expression_z"] = json!(self.inflow());
        Case::from_json(&c).unwrap_or_else(|e| panic!("{e:?}"))
    }
}

/// What a detour did, by the readings of the mean radius [m] after its end.
fn verdict(after: &[f64]) -> &'static str {
    let n = after.len();
    if n < 2 * READINGS {
        return "not decided at the end of the hours";
    }
    let mean = |r: &[f64]| r.iter().sum::<f64>() / r.len() as f64;
    let (before, last) = (&after[n - 2 * READINGS..n - READINGS], &after[n - READINGS..]);
    if (mean(last) - mean(before)).abs() > 0.002 {
        return "not decided";
    }
    match stands(last) {
        "jet at the hub" => "jet kept",
        "fills the duct" => "duct filled",
        _ => "not decided",
    }
}

#[test]
fn p3_the_detour_and_its_verdict() {
    let d = Detour {
        from: 0.325,
        ramp: 0.2 * F,
        length: 1.2 * F,
        most: 1.2,
    };
    for (at, share) in [
        (0.0, 1.0),
        (0.1, 1.1),
        (0.2, 1.2),
        (0.6, 1.2),
        (1.0, 1.2),
        (1.1, 1.1),
        (1.2, 1.0),
        (3.0, 1.0),
    ] {
        assert!((d.share(0.325 + at * F) - share).abs() <= 1e-9, "{at}");
    }
    // the inflow of a case follows it; the coarse passage in ten steps
    let short = Detour {
        from: 0.0,
        ramp: 3e-4,
        length: 9e-4,
        most: 1.2,
    };
    let at_design = RunUp { time: 0.0 };
    let mut sim = in_time(&short.of(&coarse()), 1e-4, at_design, false);
    let inflow = |sim: &Simulation| -> f64 {
        let inlet = sim.geom.mesh.patch("inlet").unwrap().faces();
        inlet.map(|f| sim.flux()[f]).sum::<f64>().abs()
    };
    let flows: Vec<f64> = (0..10)
        .map(|_| {
            step(&mut sim, at_design);
            inflow(&sim)
        })
        .collect();
    for (i, q) in flows.iter().enumerate() {
        let want = short.share((i + 1) as f64 * 1e-4);
        assert!(
            (q / flows[9] - want).abs() <= 1e-9,
            "step {}: {} of {want}",
            i + 1,
            q / flows[9]
        );
    }
    assert!(flows[4] / flows[9] > 1.19);

    let of = |a: f64, b: f64| [[a; READINGS], [b; READINGS]].concat();
    assert_eq!(verdict(&of(0.031, 0.0329)), "jet kept");
    assert_eq!(verdict(&of(0.031, 0.0331)), "not decided");
    assert_eq!(verdict(&of(0.0425, 0.0441)), "duct filled");
    assert_eq!(verdict(&of(0.0415, 0.0441)), "not decided");
    assert_eq!(verdict(&of(0.0385, 0.0385)), "not decided");
    assert_eq!(verdict(&of(0.031, 0.031)[1..]), "not decided at the end of the hours");
    let mut one_out = of(0.0365, 0.0365);
    one_out[19] = 0.0375;
    assert_eq!(verdict(&one_out), "not decided");
}

/// The mean radius [m] of the flow through a plane, weighted by the axial flow.
fn mean_radius(sim: &Simulation, cut: &[(usize, f64, [f64; 3])]) -> f64 {
    let (mut flow, mut moment) = (0.0, 0.0);
    for (c, area, x) in cut {
        let q = area * sim.velocity().values[*c][2];
        flow += q;
        moment += q * x[0].hypot(x[1]);
    }
    moment / flow
}

fn env(k: &str) -> Option<String> {
    std::env::var(k).ok().filter(|v| !v.is_empty())
}

fn tell(name: &str, rows: &[Row]) {
    let show = |c: usize| {
        let [m, a, b] = over(rows, c);
        if c == TORQUE {
            format!("{m:.4e} ({a:.4e} to {b:.4e})")
        } else {
            format!("{m:.3} ({a:.3} to {b:.3})")
        }
    };
    println!(
        "MEANS {name}: torque {} N m, static {} Pa, total {} Pa, backflow {}",
        show(TORQUE),
        show(STATIC),
        show(TOTAL),
        show(BACK)
    );
}

/// The table of a run: the rows, and the mean radius of the flow after every reading.
fn text(rows: &[Row], radii: &[f64], every: usize) -> String {
    let mut out = String::from("step,torque,static,total,backflow,balance,courant,radius\n");
    for (i, r) in rows.iter().enumerate() {
        let cells: Vec<String> = r.iter().map(|x| format!("{x:e}")).collect();
        let radius = if (i + 1) % every == 0 {
            format!("{:e}", radii[(i + 1) / every - 1])
        } else {
            String::new()
        };
        out += &format!("{},{},{radius}\n", i + 1, cells.join(","));
    }
    out
}

#[test]
#[ignore = "one run of ADR 1593 (F-1454) or a part of it, chosen by the environment"]
fn run_a_start() {
    let number = |k: &str| env(k).unwrap_or_else(|| panic!("{k}")).parse::<f64>().unwrap();
    let text_of = |k: &str| env(k).unwrap_or_else(|| panic!("{k}"));
    let (name, out) = (text_of("F1454_RUN"), PathBuf::from(text_of("F1454_OUT")));
    std::fs::create_dir_all(&out).unwrap();
    let case = Case::parse_toml(&std::fs::read_to_string(text_of("F1454_CASE")).unwrap()).unwrap();
    let dt = 1e-4;
    let (least, most) = (number("F1454_LEAST") as usize, number("F1454_MOST") as usize);
    let stop_at = Instant::now() + Duration::from_secs_f64(60.0 * number("F1454_MINUTES"));
    let per = (F / dt).round() as usize;
    let every = per / READINGS;
    // the run-up in F; the rules count from its end
    let up = number("F1454_RUN_UP") as usize * per;
    let fan = RunUp { time: up as f64 * dt };
    let (mut rows, mut radii) = (Vec::<Row>::new(), Vec::new());
    let mut sim = match env("F1454_FROM") {
        None => in_time(&case, dt, fan, up > 0),
        Some(file) => {
            let c = Container::read_file(&file).unwrap();
            let flat = c.get_f64s("rows").unwrap();
            rows = flat.chunks_exact(COLUMNS).map(|r| r.try_into().unwrap()).collect();
            radii = c.get_f64s("radii").unwrap();
            let mut sim = in_time(&case, dt, fan, rows.len() < up);
            let like = state(&mut sim);
            go_on(&mut sim, &from_container(&c, &like), fan, true);
            sim
        }
    };
    println!(
        "RUN {name}: {} cells, {up} steps of run-up, goes on after step {}",
        sim.geom.n_cells(),
        rows.len()
    );
    let cut = section(&sim.geom.mesh, PLANE);
    let (began, first) = (Instant::now(), rows.len());
    let stop = loop {
        if let Some(e) = rows.get(up..).and_then(|r| end(r, per, least, most)) {
            break format!("{e:?}");
        }
        if Instant::now() > stop_at {
            break "time".into();
        }
        rows.push(step(&mut sim, fan));
        let n = rows.len();
        if n == up {
            // full speed: the fields go over to the case of ADR 1554
            let mut full = in_time(&case, dt, fan, false);
            let mut now = state(&mut sim);
            // the sum of the steps is off full speed by rounding
            now.flow.time = fan.time;
            go_on(&mut full, &now, fan, false);
            sim = full;
        }
        if n % every == 0 {
            let radius = mean_radius(&sim, &cut);
            radii.push(radius);
            let r = rows[n - 1];
            println!(
                "{name} {n:5} speed {:.3}: torque {:.4e} static {:.3} total {:.3} backflow {:.3} radius {:.2} mm | {:.2} s/step",
                fan.share(n as f64 * dt),
                r[TORQUE],
                r[STATIC],
                r[TOTAL],
                r[BACK],
                1e3 * radius,
                began.elapsed().as_secs_f64() / (n - first) as f64
            );
        }
        if n > up && (n - up) % per == 0 {
            tell(&format!("{name} F {}", (n - up) / per), &rows[n - per..]);
        }
    };
    let n = rows.len();
    println!(
        "STOP {name}: {stop} after {n} steps, {:.2} F at full speed",
        (n as f64 - up as f64) / per as f64
    );
    if n >= up + 2 * per {
        let last = &radii[radii.len() - 2 * READINGS..];
        let (rows, kind) = (&rows[n - 2 * per..], stands(last));
        tell(&format!("{name} last 2 F"), rows);
        let [mean, a, b] = over(&last.iter().map(|r| [*r; COLUMNS]).collect::<Vec<_>>(), 0).map(|r| 1e3 * r);
        println!(
            "KIND {name}: {kind}, radius {mean:.2} ({a:.2} to {b:.2}) mm; the flow of {}",
            known(rows, kind)
        );
    }
    keep(&mut sim, &out, &name, &stop, &rows, &radii, every);
}

/// Keeps the state, the rows and the fields of a run that has ended or goes on in another job.
fn keep(
    sim: &mut Simulation,
    out: &std::path::Path,
    name: &str,
    stop: &str,
    rows: &[Row],
    radii: &[f64],
    every: usize,
) {
    let worst = |c: usize| rows.iter().map(|r| r[c]).fold(0.0, f64::max);
    println!(
        "MASS {name}: {:.2e}; Courant at most {:.1}",
        worst(BALANCE),
        worst(COURANT)
    );
    let mut c = to_container(&state(sim));
    c.put_f64s("rows", &rows.concat());
    c.put_f64s("radii", radii);
    c.write_file(out.join(format!("{name}.state"))).unwrap();
    std::fs::write(out.join(format!("{name}.csv")), text(rows, radii, every)).unwrap();
    std::fs::write(out.join("stop"), stop).unwrap();
    sim.export_vtu(out, name).unwrap();
    assert!(worst(BALANCE) <= 1e-3, "A1");
}

#[test]
#[ignore = "the detour of ADR 1593 (F-1454), amendment 1; the environment names the case, the state it starts from and the time"]
fn run_a_detour() {
    let text_of = |k: &str| env(k).unwrap_or_else(|| panic!("{k}"));
    let (name, out) = (text_of("F1454_RUN"), PathBuf::from(text_of("F1454_OUT")));
    std::fs::create_dir_all(&out).unwrap();
    let minutes: f64 = text_of("F1454_MINUTES").parse().unwrap();
    let stop_at = Instant::now() + Duration::from_secs_f64(60.0 * minutes);
    let case = Case::parse_toml(&std::fs::read_to_string(text_of("F1454_CASE")).unwrap()).unwrap();
    let (dt, fan) = (1e-4, RunUp { time: 0.0 });
    let c = Container::read_file(text_of("F1454_FROM")).unwrap();
    let from = {
        let mut sim = in_time(&case, dt, fan, false);
        let like = state(&mut sim);
        from_container(&c, &like)
    };
    let detour = Detour {
        from: from.flow.time,
        ramp: 0.2 * F,
        length: 1.2 * F,
        most: 1.2,
    };
    let mut sim = in_time(&detour.of(&case), dt, fan, false);
    go_on(&mut sim, &from, fan, false);
    let per = (F / dt).round() as usize;
    let every = per / READINGS;
    let back = 12 * every;
    println!(
        "RUN {name}: {} cells, from t = {:.4} s",
        sim.geom.n_cells(),
        detour.from
    );
    let cut = section(&sim.geom.mesh, PLANE);
    let (began, mut rows, mut radii) = (Instant::now(), Vec::<Row>::new(), Vec::new());
    let stop = loop {
        if rows.len() == back + 3 * per {
            break "Length";
        }
        if Instant::now() > stop_at {
            break "time";
        }
        let mut row = step(&mut sim, fan);
        let n = rows.len() + 1;
        let share = detour.share(detour.from + n as f64 * dt);
        // `step` takes the dynamic pressure of the design flow
        row[STATIC] -= 0.5 * RHO * INFLOW * INFLOW * (share * share - 1.0);
        rows.push(row);
        if n % every == 0 {
            let radius = mean_radius(&sim, &cut);
            radii.push(radius);
            println!(
                "{name} {n:5} flow {share:.3}: torque {:.4e} static {:.3} total {:.3} backflow {:.3} radius {:.2} mm | {:.2} s/step",
                row[TORQUE],
                row[STATIC],
                row[TOTAL],
                row[BACK],
                1e3 * radius,
                began.elapsed().as_secs_f64() / n as f64
            );
        }
    };
    let n = rows.len();
    println!(
        "STOP {name}: {stop} after {n} steps, {:.2} F after the return",
        (n as f64 - back as f64) / per as f64
    );
    if n >= back + per {
        tell(&format!("{name} last F"), &rows[n - per..]);
    }
    println!("VERDICT {name}: {}", verdict(radii.get(12..).unwrap_or(&[])));
    keep(&mut sim, &out, &name, stop, &rows, &radii, every);
}
