// ADR 1554: the record of this file, the primary ADR of its tests.
//! F-1431 (ADR 1554): the small 120 mm fan in time, one passage in the frame that turns, from both flows of ADR 1501. No validation:
//! no measured data of this fan exist. In the suite: the file between two parts of a run (P1) and the rules (P2). Ignored, chosen
//! by the environment: `run_in_time` (one run or a part of it) and `x1_a_cut_does_not_show`. Both read `F1431_CASE`, the case file
//! of the steady run, and start from `F1431_STEADY`, its restart file; `run_in_time` can start from `F1431_FROM`, a file of its own.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_fv::ddt::History;
use rcfd_fv::pimple::{PimpleState, StepInfo};
use rcfd_io::container::Container;
use rcfd_mesh::Mesh;
use rcfd_post::remap::RemapMethod;
use rcfd_turb::RestartState;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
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

/// The velocity of a point of the turning passage in the frame at rest.
fn still(x: &[f64; 3], w: &[f64; 3]) -> [f64; 3] {
    [w[0] - OMEGA * x[1], w[1] + OMEGA * x[0], w[2]]
}

/// Mean absolute total pressure [Pa] of the flow through a patch in +z, the flow [m^3/s] and the share that goes the other way.
fn through(sim: &Simulation, patch: &str) -> [f64; 3] {
    let g = &sim.geom;
    let (cf, sf) = (g.mesh.face_centres(), g.mesh.face_area_vectors());
    let (ub, pb) = (sim.velocity().boundary_values(g), sim.boundary_field("p").unwrap());
    let (mut q, mut e, mut back) = (0.0, 0.0, 0.0);
    for f in g.mesh.patch(patch).unwrap().faces() {
        let (b, s) = (f - g.n_internal, sim.flux()[f] * sf[f][2].signum());
        let c = still(&cf[f], &ub[b]);
        q += s;
        e += s * (pb[b] + 0.5 * (c[0] * c[0] + c[1] * c[1] + c[2] * c[2]));
        back += (-s).max(0.0);
    }
    [RHO * e / q, BLADES * q, back / q]
}

/// Makes a step.
fn step(sim: &mut Simulation) -> Row {
    sim.step();
    assert!(!sim.diverged(), "the run diverged: {:?}", sim.failure());
    let last = *sim.pimple_solver().unwrap().history.last().unwrap();
    let m = |k: &str| sim.monitors.last(k).unwrap_or(f64::NAN);
    let (from, to) = (through(sim, "inlet"), through(sim, "outlet"));
    let row = [
        -BLADES * (m("m_blade") + m("m_hub")),
        RHO * (m("p_out") - m("p_in") - 0.5 * INFLOW * INFLOW),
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

/// Sets the state; the outlet, whose pressure is half of that of the step before, gets its memory from `repeats` steps that are made
/// and taken back.
fn go_on(sim: &mut Simulation, s: &State, repeats: usize) {
    set(sim, s);
    for _ in 0..repeats {
        sim.step();
        assert!(!sim.diverged());
        set(sim, s);
    }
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

/// The steady case as a run in time.
fn in_time(steady: &Case, dt: f64) -> Simulation {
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
    new(&Case::from_json(&c).unwrap_or_else(|e| panic!("{e:?}")))
}

fn new(c: &Case) -> Simulation {
    Simulation::new(c).unwrap_or_else(|e| panic!("{e:?}"))
}

/// The run in time at its start, from the restart file of the steady run.
fn begin(steady: &Case, file: &Path, dt: f64) -> Simulation {
    let mut sim = in_time(steady, dt);
    sim.restart_from(file, RemapMethod::Gradient, None).unwrap();
    let start = state(&mut sim);
    go_on(&mut sim, &start, REPEATS);
    sim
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
        "turbulence": {"model": "k_omega_sst"},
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

#[test]
fn p1_a_cut_run_goes_on_as_if_it_had_not_been_cut() {
    let case = coarse();
    let file = std::env::temp_dir().join(format!("f1431-{}.rcfd", std::process::id()));
    let mut steady = new(&case);
    for _ in 0..100 {
        steady.step();
    }
    steady.save_restart(&file).unwrap();
    let mut whole = begin(&case, &file, 1e-4);
    std::fs::remove_file(&file).unwrap();
    for _ in 0..10 {
        step(&mut whole);
    }
    let kept = state(&mut whole);
    assert!(kept.flow.phi_hist.older.is_some(), "two time levels");
    to_container(&kept).write_file(&file).unwrap();
    let back = from_container(&Container::read_file(&file).unwrap(), &kept);
    std::fs::remove_file(&file).unwrap();
    // every array and number, by the shortest text that gives the same bits
    assert_eq!(format!("{kept:?}"), format!("{back:?}"));

    let want: Vec<Row> = (0..8).map(|_| step(&mut whole)).collect();
    let off = |repeats: usize| -> f64 {
        let mut part = in_time(&case, 1e-4);
        go_on(&mut part, &back, repeats);
        (want.iter())
            .map(|w| (step(&mut part)[STATIC] - w[STATIC]).abs())
            .fold(0.0, f64::max)
    };
    let (with, without) = (off(REPEATS), off(0));
    println!(
        "P1: {} cells, static rise {:.3} Pa; a cut moves it by {with:.2e} Pa, without the repeats by {without:.2e} Pa",
        whole.geom.n_cells(),
        want[7][STATIC]
    );
    assert!(with <= 0.1 * without, "{with} {without}");
}

#[test]
fn p2_the_rules_on_made_up_series() {
    let a: Row = [3e-3, 20.0, 30.0, 0.0, 0.0, 70.0];
    let moved =
        |t: f64, s: f64, p: f64| -> Row { [a[0] * (1.0 + t), a[1] + s * SCALE, a[2] + p * SCALE, 0.0, 0.0, 70.0] };
    // four steps per F; the means of the last 2 F lie beside those of the 2 F before; what was earlier does not count
    let series = |n: usize, last: Row| -> Vec<Row> {
        let mut v = vec![a; 4 * n];
        v[..4 * (n - 4)].fill([1.0; COLUMNS]);
        v[4 * (n - 2)..].fill(last);
        v
    };
    let at = |n: usize, last: Row| end(&series(n, last), 4, 5, 10);
    let (inside, outside) = (0.0049, 0.0051);
    for s in [1.0, -1.0] {
        assert_eq!(
            at(5, moved(s * inside, -s * inside, s * inside)),
            Some(End::StandsStill)
        );
        for last in [
            moved(s * outside, 0.0, 0.0),
            moved(0.0, s * outside, 0.0),
            moved(0.0, 0.0, s * outside),
        ] {
            assert_eq!([at(5, last), at(9, last)], [None, None]);
            assert_eq!(at(10, last), Some(End::TooLong));
        }
    }
    assert_eq!(
        [at(4, a), at(5, a), at(10, a)],
        [None, Some(End::StandsStill), Some(End::StandsStill)]
    );
    assert_eq!(
        [end(&[a; 8], 4, 3, 3), end(&[a; 12], 4, 3, 3)],
        [None, Some(End::TooLong)]
    );
    assert_eq!(end(&series(6, a)[1..], 4, 5, 10), None, "only at a whole F");
    // a wave of one F has the same mean everywhere
    let wave: Vec<Row> = (0..20).map(|i| moved(0.0, [0.0, 0.1, 0.0, -0.1][i % 4], 0.0)).collect();
    assert_eq!(end(&wave, 4, 5, 10), Some(End::StandsStill));
    assert_eq!(
        over(&wave, STATIC).map(|x| (x * 1e6).round()),
        [20e6, 16_735_630.0, 23_264_370.0]
    );

    assert_eq!(
        [0.0401, 0.0399, 0.0371, 0.0369].map(kind),
        ["fills the duct", "between", "between", "jet at the hub"]
    );
    assert_eq!(stands(&[0.045, 0.041]), "fills the duct");
    assert_eq!(
        [stands(&[0.045, 0.045, 0.039]), stands(&[0.030, 0.045])],
        ["changes"; 2]
    );

    let (near, far) = ([moved(0.0, 0.0099, -0.0099)], [moved(0.0, 0.0101, 0.0)]);
    let (jet, full) = ("jet at the hub", "fills the duct");
    assert!(one_flow((&[a], full), (&near, full)));
    assert!(!one_flow((&[a], full), (&far, full)) && !one_flow((&[a], full), (&near, jet)));
    assert!(!one_flow((&[a], "changes"), (&[a], "changes")));
}

fn env(k: &str) -> Option<String> {
    std::env::var(k).ok().filter(|v| !v.is_empty())
}

fn steady_case() -> Case {
    Case::parse_toml(&std::fs::read_to_string(env("F1431_CASE").expect("F1431_CASE")).unwrap()).unwrap()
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
#[ignore = "one run of ADR 1554 (F-1431) or a part of it, chosen by the environment"]
fn run_in_time() {
    let number = |k: &str| env(k).unwrap_or_else(|| panic!("{k}")).parse::<f64>().unwrap();
    let (name, out) = (
        env("F1431_RUN").expect("F1431_RUN"),
        PathBuf::from(env("F1431_OUT").expect("F1431_OUT")),
    );
    std::fs::create_dir_all(&out).unwrap();
    let dt = number("F1431_DT");
    let (least, most) = (number("F1431_LEAST") as usize, number("F1431_MOST") as usize);
    let stop_at = Instant::now() + Duration::from_secs_f64(60.0 * number("F1431_MINUTES"));
    let per = (F / dt).round() as usize;
    let every = per / READINGS;
    let case = steady_case();
    let (mut rows, mut radii) = (Vec::<Row>::new(), Vec::new());
    let mut sim = match env("F1431_FROM") {
        None => begin(&case, Path::new(&env("F1431_STEADY").expect("F1431_STEADY")), dt),
        Some(file) => {
            let c = Container::read_file(&file).unwrap();
            // the same run goes on; another one starts its own table
            if env("F1431_NEW").is_none() {
                let flat = c.get_f64s("rows").unwrap();
                rows = flat.chunks_exact(COLUMNS).map(|r| r.try_into().unwrap()).collect();
                radii = c.get_f64s("radii").unwrap();
            }
            let mut sim = in_time(&case, dt);
            let like = state(&mut sim);
            go_on(&mut sim, &from_container(&c, &like), REPEATS);
            sim
        }
    };
    println!(
        "RUN {name}: {} cells, {per} steps per F, goes on after step {}",
        sim.geom.n_cells(),
        rows.len()
    );
    let cut = section(&sim.geom.mesh, PLANE);
    let (began, first) = (Instant::now(), rows.len());
    let stop = loop {
        if let Some(e) = end(&rows, per, least, most) {
            break format!("{e:?}");
        }
        if Instant::now() > stop_at {
            break "time".into();
        }
        rows.push(step(&mut sim));
        let n = rows.len();
        if n % every == 0 {
            let (mut flow, mut moment) = (0.0, 0.0);
            for (c, area, x) in &cut {
                let q = area * sim.velocity().values[*c][2];
                flow += q;
                moment += q * x[0].hypot(x[1]);
            }
            radii.push(moment / flow);
            let r = rows[n - 1];
            println!(
                "{name} {n:5} {:.2} F: torque {:.4e} static {:.3} total {:.3} backflow {:.3} radius {:.2} mm | {:.2} s/step",
                n as f64 / per as f64,
                r[TORQUE],
                r[STATIC],
                r[TOTAL],
                r[BACK],
                1e3 * moment / flow,
                began.elapsed().as_secs_f64() / (n - first) as f64
            );
        }
        if n % per == 0 {
            tell(&format!("{name} F {}", n / per), &rows[n - per..]);
        }
    };
    let n = rows.len();
    println!("STOP {name}: {stop} after {n} steps, {:.2} F", n as f64 / per as f64);
    if n >= 2 * per {
        tell(&format!("{name} last 2 F"), &rows[n - 2 * per..]);
        let last = &radii[radii.len() - 2 * READINGS..];
        let [mean, a, b] = over(&last.iter().map(|r| [*r; COLUMNS]).collect::<Vec<_>>(), 0).map(|r| 1e3 * r);
        println!("KIND {name}: {}, radius {mean:.2} ({a:.2} to {b:.2}) mm", stands(last));
    }
    let worst = |c: usize| rows.iter().map(|r| r[c]).fold(0.0, f64::max);
    println!(
        "MASS {name}: {:.2e}; Courant at most {:.1}",
        worst(BALANCE),
        worst(COURANT)
    );
    let mut duct = courant_behind(&sim, dt);
    duct.sort_by(f64::total_cmp);
    println!(
        "DUCT {name}: Courant at most {:.2}, median {:.3}",
        duct[duct.len() - 1],
        duct[duct.len() / 2]
    );
    let mut c = to_container(&state(&mut sim));
    c.put_f64s("rows", &rows.concat());
    c.put_f64s("radii", &radii);
    c.write_file(out.join(format!("{name}.state"))).unwrap();
    std::fs::write(out.join(format!("{name}.csv")), text(&rows, &radii, every)).unwrap();
    std::fs::write(out.join("stop"), &stop).unwrap();
    sim.export_vtu(&out, &name).unwrap();
    assert!(worst(BALANCE) <= 1e-3, "A1");
}

/// The Courant number of every cell behind the blade, z above 42 mm.
fn courant_behind(sim: &Simulation, dt: f64) -> Vec<f64> {
    let m = &sim.geom.mesh;
    let mut sum = vec![0.0; m.n_cells()];
    for (f, q) in sim.flux().iter().enumerate() {
        for c in std::iter::once(m.owner()[f]).chain(m.neighbour().get(f).copied()) {
            sum[c] += 0.5 * q.abs();
        }
    }
    (0..m.n_cells())
        .filter(|&c| m.cell_centres()[c][2] > 0.042)
        .map(|c| sum[c] * dt / m.cell_volumes()[c])
        .collect()
}

#[test]
#[ignore = "X1 of ADR 1554 (F-1431): 80 steps on 138168 cells, from the files named in the environment"]
fn x1_a_cut_does_not_show() {
    let (case, file) = (steady_case(), env("F1431_STEADY").expect("F1431_STEADY"));
    let mut whole = begin(&case, Path::new(&file), 1e-4);
    for _ in 0..20 {
        step(&mut whole);
    }
    let kept = state(&mut whole);
    let back = from_container(&to_container(&kept), &kept);
    let want: Vec<Row> = (0..40).map(|_| step(&mut whole)).collect();
    drop(whole);
    let mut part = in_time(&case, 1e-4);
    go_on(&mut part, &back, REPEATS);
    let (mut rise, mut torque) = (0.0f64, 0.0f64);
    for (i, w) in want.iter().enumerate() {
        let r = step(&mut part);
        let d = [r[STATIC] - w[STATIC], r[TORQUE] / w[TORQUE] - 1.0];
        println!(
            "X1 {:2}: static {:.4} Pa {:+.2e}, torque {:.5e} {:+.2e}",
            i + 1,
            w[STATIC],
            d[0],
            w[TORQUE],
            d[1]
        );
        rise = rise.max(d[0].abs());
        torque = torque.max(d[1].abs());
    }
    println!("X1: static rise {rise:.2e} Pa, torque {torque:.2e}");
    assert!(rise <= 0.02 && torque <= 1e-4);
}
