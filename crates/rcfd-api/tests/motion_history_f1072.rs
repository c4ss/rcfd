//! F-1072 (ADR 1260): the history of a run's motions and its files. Checks D1, D1c, D2 (the free decay of ADR 0941 D10
//! against the library run's own record, on the annulus and the sector), T1 (the equation of motion on every row), T2 (the
//! fluid torque of a prescribed motion), O1, O2 (the outcomes of a spin-up to a balance and of a governed run) and W1 (the
//! files). The limits are those registered in ADR 1260 before this code ran. The cases are ADR 1233's and ADR 1241's,
//! assembled from a template, so `rules_w19c` E2 does not evaluate them.

use rcfd_api::case::Case;
use rcfd_api::motion_history::MotionHistory;
use rcfd_api::motion_outcomes::classify;
use rcfd_api::runctl::write_results;
use rcfd_api::sim::Simulation;
use rcfd_fv::motion_mesh::{step_explicit, SlidingJoin, SlidingPair, SolvedRotation};
use rcfd_fv::region_dof::{
    Argument, DofRef, DofSpec, DofSystem, Engage, EventKind, ExtraConnectorSpec, ExtraKind, Extrapolation, LimitAction,
    LimitOn, MotionSpec,
};
use rcfd_fv::sixdof::Integrator;
use rcfd_mesh::gen::{annulus_3d, annulus_3d_sector, Grading};
use rcfd_mesh::sliding::SlidingInterface;
use rcfd_mesh::sliding_periodic::PeriodicSlidingInterface;
use serde_json::Value;
use std::f64::consts::PI;
use std::path::PathBuf;

const DT: f64 = 0.005;
/// `c = 4 pi mu L R1^2 R2^2 / (R2^2 - R1^2)` of ADR 1233's case.
const C: f64 = 4.0 * PI * 0.1 * 4.0 / 3.0;
const AXIS: [f64; 3] = [0.0, 0.0, 1.0];
const TOL: f64 = 1e-12;

const CASE: &str = r#"[mesh]
@MESH@
ny = 16
nz = 1
ny_right = 8
nz_right = 1
r_in = 1.0
r_interface = 1.5
r_out = 2.0
lz = 0.1

[mesh.sliding]
@SLIDING@
rotor_walls = "rotating"

[physics]
nu = 1.0

[initial]
@INITIAL@

[boundaries.inner]
velocity = "fixed"

[boundaries.outer]
velocity = "fixed"

[boundaries.zmin]
velocity = "symmetry"

[boundaries.zmax]
velocity = "symmetry"

[solver]
algorithm = "piso"
convection = "central"
component_diagonal = "corrected"
non_orthogonal_correctors = 6
momentum_rel_tol = 1e-13
pressure_rel_tol = 1e-13
pressure_abs_tol = 1e-16
momentum_max_iter = 5000
pressure_max_iter = 5000
dt = 0.005
end_time = 100.0
@TABLES@"#;

const ANNULUS: &str = "generator = \"annulus_3d_cylindrical_interface\"\nnx = 144\nnx_right = 120";
const SECTOR: &str =
    "generator = \"annulus_3d_sector_cylindrical_interface\"\nnx = 24\nnx_right = 20\nsector_angle = 60.0";
const MOTION: &str = "motion = \"rotor\"";

/// The Couette field of the inner wall at `omega` (ADR 1233), or rest.
fn start(omega: f64) -> String {
    if omega == 0.0 {
        return "velocity = [0.0, 0.0, 0.0]".into();
    }
    let (a, b) = (-omega / 3.0, 4.0 * omega / 3.0);
    format!(
        "velocity_expression_x = \"-({a:?} [1/s] + {b:?} [m^2/s] / (x^2 + y^2)) * y\"\n\
         velocity_expression_y = \"({a:?} [1/s] + {b:?} [m^2/s] / (x^2 + y^2)) * x\""
    )
}

fn case(sector: bool, sliding: &str, omega0: f64, tables: &str) -> String {
    CASE.replace("@MESH@", if sector { SECTOR } else { ANNULUS })
        .replace("@SLIDING@", sliding)
        .replace("@INITIAL@", &start(omega0))
        .replace("@TABLES@", tables)
}

fn rotor(inertia: f64, more: &str) -> String {
    format!(
        "\n[motions.rotor]\nregion = \"rotor\"\nkind = \"solved\"\naxis = [0.0, 0.0, 1.0]\ninertia = {inertia:?}\n{more}"
    )
}

/// ADR 1241's E4: a table against time, a speed limit and a brake.
fn governed() -> String {
    rotor(
        1.0,
        r#"
[connectors.drive]
type = "table"
a = "rotor.rotation"
against = "time"
points = [[0.0, 2.0], [0.2, 2.0], [0.4, 0.0]]
extrapolation = "hold"

[connectors.governor]
type = "limit"
a = "rotor.rotation"
against = "speed"
max = 0.15
action = "stop"

[connectors.brake]
type = "brake"
a = "rotor.rotation"
torque = 0.5

[connectors.brake.engage]
at_time = 0.5
"#,
    )
}

/// ADR 1241's E5: a motor on a shaft spring and damper, a PI and an expression controller.
fn driveline() -> String {
    rotor(
        1.0,
        r#"
[motions.motor]
kind = "solved"
axis = [0.0, 0.0, 1.0]
inertia = 0.5

[connectors.shaft]
type = "spring"
a = "motor.rotation"
b = "rotor.rotation"
stiffness = 50.0

[connectors.shaft_damping]
type = "damper"
a = "motor.rotation"
b = "rotor.rotation"
damping = 1.0

[connectors.speed_control]
type = "controller"
a = "motor.rotation"
measured = "motor.rotation.speed"
setpoint = 1.0
kp = 2.0
ki = 5.0
output_limits = [-3.0, 3.0]

[connectors.windage]
type = "controller"
a = "motor.rotation"
law = "expression"
expression = "-0.1 * motor.rotation.speed"
"#,
    )
}

fn sim(text: &str) -> Simulation {
    let c = Case::parse_toml(text).unwrap_or_else(|d| panic!("{d:?}\n{text}"));
    Simulation::new(&c).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

fn tree(text: &str, steps: usize) -> Simulation {
    let mut s = sim(text);
    for n in 0..steps {
        s.step();
        assert!(s.failure().is_none(), "tree step {n}: {:?}", s.failure());
    }
    s
}

fn of<'a>(s: &'a Simulation, name: &str) -> &'a MotionHistory {
    s.motion_histories().iter().find(|h| h.name == name).expect(name)
}

fn pair(sector: bool) -> SlidingPair {
    if sector {
        let angle = 60f64.to_radians();
        let a = annulus_3d_sector(24, 16, 1, 1.0, 1.5, 0.1, angle, Grading::Uniform).unwrap();
        let b = annulus_3d_sector(20, 8, 1, 1.5, 2.0, 0.1, angle, Grading::Uniform).unwrap();
        let iface = PeriodicSlidingInterface::sector(a, "outer", b, "inner", [0.0; 3], AXIS, angle, 1e-8).unwrap();
        let mut cur = iface.mesh_turned(0.0).unwrap();
        let n = cur.n_rotor_cells();
        cur.mesh.add_cell_zone("rotor", (0..n).collect()).unwrap();
        SlidingPair::Sector {
            iface,
            cur,
            coupled: false,
        }
    } else {
        let a = annulus_3d(144, 16, 1, 1.0, 1.5, 0.1, 0.0, Grading::Uniform).unwrap();
        let b = annulus_3d(120, 8, 1, 1.5, 2.0, 0.1, 0.0, Grading::Uniform).unwrap();
        let iface = SlidingInterface::cylindrical(a, "outer", b, "inner", [0.0; 3], AXIS, 1e-8).unwrap();
        let mut cur = iface.mesh_at(0.0).unwrap();
        let n = cur.n_rotor_cells();
        cur.mesh.add_cell_zone("rotor", (0..n).collect()).unwrap();
        SlidingPair::Annulus { iface, cur }
    }
}

/// The library run's own record: (angle, speed, acceleration, fluid torque) after every step, and its source.
fn library(sector: bool, omega0: f64, extras: Vec<ExtraConnectorSpec>, inertia: f64, steps: usize) -> Record {
    let mut s = sim(&case(sector, "angular_velocity = 1.0", omega0, ""));
    let mut join = SlidingJoin::new(pair(sector), vec!["inner".into()], false, 1.0, 1.0);
    join.set_wall_speed(s.pimple_solver_mut().unwrap(), omega0).unwrap();
    let motions = vec![MotionSpec {
        name: "rotor".into(),
        region: Some("rotor".into()),
        dofs: vec![DofSpec::rotation("rotation", AXIS, [0.0; 3], inertia).starting(0.0, omega0)],
    }];
    let system = DofSystem::with_connectors(motions, vec![], extras, false).unwrap();
    let sectors = if sector { 6 } else { 1 };
    let mut source = SolvedRotation::new(system, "rotor", "rotation", Integrator::Rk4, sectors).unwrap();
    let mut rows = Vec::new();
    for n in 0..steps {
        let p = s.pimple_solver_mut().unwrap();
        step_explicit(&mut source, &mut join, p, DT).unwrap_or_else(|e| panic!("library step {n}: {e}"));
        let sys = source.system();
        rows.push([sys.position(0), sys.rate(0), sys.acceleration(0), source.fluid_torque()]);
    }
    Record { rows, source }
}

struct Record {
    rows: Vec<[f64; 4]>,
    source: SolvedRotation,
}

/// D1's measures: per column the largest difference over the largest value of the library's.
fn against(h: &MotionHistory, r: &Record) -> [f64; 4] {
    assert_eq!(h.time.len(), r.rows.len() + 1);
    let columns = [&h.angle, &h.speed, &h.acceleration, &h.fluid_torque];
    std::array::from_fn(|k| {
        let size = r.rows.iter().fold(0f64, |m, x| m.max(x[k].abs()));
        let worst = r.rows.iter().zip(&columns[k][1..]).fold(0f64, |m, (x, y)| {
            let d = (x[k] - y).abs();
            if d.is_nan() {
                f64::INFINITY
            } else {
                m.max(d)
            }
        });
        worst / size
    })
}

const FREE: &str = "\n[motions.rotor.initial]\nangular_velocity = 1.0\n";

/// D1, D1c and D2 on a pair.
fn decay(sector: bool) {
    let name = if sector { "sector" } else { "annulus" };
    let s = tree(&case(sector, MOTION, 1.0, &rotor(20.0, FREE)), 200);
    let h = of(&s, "rotor");
    let m = against(h, &library(sector, 1.0, vec![], 20.0, 200));
    println!("D1 {name}: angle, speed, acceleration, fluid torque {m:?} (limit {TOL:.0e})");
    assert!(m.iter().all(|x| *x <= TOL), "D1 {name}");
    let control = against(h, &library(sector, 1.0, vec![], 20.0 * (1.0 + 1e-6), 200));
    println!("D1c {name}: speed {:.3e} (must be above {TOL:.0e})", control[1]);
    assert!(control[1] > TOL, "D1c {name}");
    // D2: the file and the derived columns
    assert_eq!((h.time[0], h.angle[0], h.speed[0]), (0.0, 0.0, 1.0));
    let csv = h.to_csv();
    let mut lines = csv.lines();
    let head = "time_s,angle_rad,speed_rad_s,acceleration_rad_s2,fluid_torque_nm,power_w,coupling_iterations,coupling_residual_nm";
    assert_eq!(lines.next(), Some(head));
    let rows: Vec<Vec<f64>> = lines
        .map(|l| l.split(',').map(|x| x.parse().unwrap()).collect())
        .collect();
    assert_eq!(rows.len(), 201);
    for (i, r) in rows.iter().enumerate() {
        let next = h.fluid_torque.get(i + 1);
        let want = [
            h.time[i],
            h.angle[i],
            h.speed[i],
            h.acceleration[i],
            h.fluid_torque[i],
            h.fluid_torque[i] * h.speed[i],
            if i == 0 { 0.0 } else { 1.0 },
            match next {
                Some(t) if i > 0 => (t - h.fluid_torque[i]).abs(),
                _ => h.coupling_residual[i],
            },
        ];
        let bits = |x: &[f64]| x.iter().map(|v| v.to_bits()).collect::<Vec<u64>>();
        assert_eq!(bits(r), bits(&want), "D2 {name} row {i}");
    }
    let f = classify(h).fired();
    println!("D2 {name}: 201 rows read back; fired {f:?}");
    assert!(f.is_empty(), "D2 {name}");
}

#[test]
fn d1_d2_the_history_of_the_free_decay_is_the_runs_own_record_annulus() {
    decay(false);
}

#[test]
fn d1_d2_the_history_of_the_free_decay_is_the_runs_own_record_sector() {
    decay(true);
}

/// T1: `I alpha` less the torques of the row, over the motion's largest torque.
fn motion_equation(h: &MotionHistory, inertia: f64) {
    let size = std::iter::once(&h.fluid_torque)
        .chain(h.connectors.iter().map(|c| &c.torque))
        .flatten()
        .fold(0f64, |m, x| m.max(x.abs()));
    let net = h.net_torque();
    let worst = net.iter().zip(&h.acceleration).fold(0f64, |m, (n, a)| {
        let d = (inertia * a - n).abs();
        if d.is_nan() {
            f64::INFINITY
        } else {
            m.max(d)
        }
    });
    println!(
        "T1 {}: {:.3e} over {} rows, largest torque {size:.4} (limit {TOL:.0e})",
        h.name,
        worst / size,
        net.len()
    );
    assert!(size > 0.0 && worst / size <= TOL, "T1 {}", h.name);
}

fn names(h: &MotionHistory) -> Vec<&str> {
    h.connectors.iter().map(|c| c.connector.as_str()).collect()
}

/// The files under `motions` that `write_results` leaves (`None` without the folder), and the summary.
fn written(s: &Simulation, name: &str) -> (Option<Vec<String>>, Value) {
    let dir: PathBuf = std::env::temp_dir().join(format!("rcfd-f1072-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    write_results(s, &dir).unwrap();
    for f in ["solution.vtu", "monitors.json", "monitors.csv", "report.html"] {
        assert!(dir.join(f).is_file(), "W1 {name}: {f}");
    }
    let m = dir.join("motions");
    let files = m.is_dir().then(|| {
        let mut v: Vec<String> = std::fs::read_dir(&m)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        v.sort();
        v
    });
    for h in s.motion_histories() {
        let text = std::fs::read_to_string(m.join(format!("{}.csv", h.name))).unwrap();
        assert_eq!(text, h.to_csv(), "W1 {name}: {}.csv", h.name);
    }
    let summary = std::fs::read_to_string(m.join("summary.json"))
        .map(|t| serde_json::from_str(&t).unwrap())
        .unwrap_or(Value::Null);
    let _ = std::fs::remove_dir_all(&dir);
    (files, summary)
}

#[test]
fn t1_w1_two_motions_on_a_shaft() {
    let s = tree(&case(true, MOTION, 0.0, &driveline()), 100);
    let (r, m) = (of(&s, "rotor"), of(&s, "motor"));
    assert_eq!(names(r), ["shaft", "shaft_damping"]);
    assert_eq!(names(m), ["shaft", "shaft_damping", "speed_control", "windage"]);
    motion_equation(r, 1.0);
    motion_equation(m, 0.5);
    assert!(m.fluid_torque.iter().all(|x| *x == 0.0) && r.fluid_torque.iter().any(|x| *x != 0.0));
    let (files, summary) = written(&s, "shaft");
    println!("W1 shaft: {files:?}");
    assert_eq!(files.unwrap(), ["motor.csv", "rotor.csv", "summary.json"]);
    assert_eq!(summary["motor"]["file"], "motions/motor.csv");
    assert_eq!(summary["rotor"]["rows"], 101);
}

/// T1b (ADR 1260 amendment 1): T1 where the first row has a load.
#[test]
fn t1b_the_first_row_is_evaluated_under_the_first_load() {
    let s = tree(&case(true, MOTION, 1.0, &rotor(20.0, FREE)), 5);
    let h = of(&s, "rotor");
    println!("T1b: first fluid torque {:.6}", h.fluid_torque[0]);
    assert!(h.fluid_torque[0] != 0.0, "T1b");
    motion_equation(h, 20.0);
}

#[test]
fn t1_o2_w1_a_governed_run_is_an_overspeed_event() {
    let s = tree(&case(true, MOTION, 0.0, &governed()), 200);
    let h = of(&s, "rotor");
    motion_equation(h, 1.0);
    let a = DofRef::new("rotor", "rotation");
    let x = |name: &str, kind| ExtraConnectorSpec {
        name: name.into(),
        kind,
        a: a.clone(),
        b: None,
    };
    let extras = vec![
        x(
            "brake",
            ExtraKind::Brake {
                torque: 0.5,
                engage: Engage::AtTime(0.5),
            },
        ),
        x(
            "drive",
            ExtraKind::Table {
                against: Argument::Time,
                points: vec![[0.0, 2.0], [0.2, 2.0], [0.4, 0.0]],
                extrapolation: Extrapolation::Hold,
            },
        ),
        x(
            "governor",
            ExtraKind::Limit {
                on: LimitOn::Speed,
                min: None,
                max: Some(0.15),
                action: LimitAction::Stop { restitution: 0.0 },
            },
        ),
    ];
    let r = library(true, 0.0, extras, 1.0, 200);
    let held = r
        .source
        .system()
        .events()
        .iter()
        .find(|e| e.kind == EventKind::SpeedHeld);
    let held = held.expect("SpeedHeld").time;
    let o = classify(h);
    println!("O2: fired {:?}, {:?}; SpeedHeld at {held:.6} s", o.fired(), o.overspeed);
    assert_eq!(o.fired(), ["overspeed"]);
    assert_eq!(o.overspeed[0].connector, "governor");
    assert!((o.overspeed[0].start - held).abs() <= DT, "O2");
    let (files, summary) = written(&s, "governed");
    assert_eq!(files.unwrap(), ["rotor.csv", "summary.json"]);
    assert_eq!(summary["rotor"]["fired"], serde_json::json!(["overspeed"]));
}

#[test]
fn o1_a_table_torque_spins_the_rotor_up_to_its_balance() {
    let table = format!(
        "\n[connectors.drive]\ntype = \"table\"\na = \"rotor.rotation\"\nagainst = \"speed\"\npoints = [[0.0, {:?}], [4.0, {:?}]]\n",
        2.0 * C,
        -2.0 * C
    );
    let s = tree(&case(true, MOTION, 0.0, &rotor(1.0, &table)), 600);
    let h = of(&s, "rotor");
    assert_eq!(h.table_range, Some((0.0, 4.0)));
    let o = classify(h);
    let b = o.balance.clone().unwrap();
    println!(
        "O1: fired {:?}, {b:?}, {:?} (limit 1.28e-2 on the speed)",
        o.fired(),
        o.spin_up
    );
    assert_eq!(o.fired(), ["spin_up", "balance"]);
    assert!((b.speed.unwrap() - 1.0).abs() <= 1.28e-2, "O1");
}

#[test]
fn t2_the_fluid_torque_of_a_prescribed_motion_is_the_whole_rotors() {
    let tables = "\n[motions.rotor]\nregion = \"rotor\"\nkind = \"prescribed\"\naxis = [0.0, 0.0, 1.0]\nangular_velocity = 1.0\n";
    let s = tree(&case(true, MOTION, 1.0, tables), 200);
    let h = of(&s, "rotor");
    assert!(!h.solved && h.speed.iter().all(|w| *w == 1.0) && h.angle[0] == 0.0);
    let mean = h.fluid_torque[101..].iter().sum::<f64>() / 100.0;
    println!(
        "T2: mean torque {mean:.6} against {:.6}, relative {:.3e} (limit 2.35e-2)",
        -C,
        mean / -C - 1.0
    );
    assert!((mean / -C - 1.0).abs() <= 2.35e-2, "T2");
    assert!(classify(h).not_classified.is_some());
}

#[test]
fn w1_a_motion_that_nothing_names_writes_nothing() {
    let s = tree(&case(true, "angular_velocity = 1.0", 0.0, &rotor(1.0, "")), 2);
    assert!(s.motion_histories().is_empty());
    let (files, _) = written(&s, "unnamed");
    assert_eq!(files, None);
}
