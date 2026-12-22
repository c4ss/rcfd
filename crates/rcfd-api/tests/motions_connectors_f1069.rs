//! F-1069 (ADR 1241): the optional tables `[motions.<name>]` and `[connectors.<name>]` and `[mesh.sliding] motion =
//! <name>` in the case tree. Checks E1 to E6 and Ec (a tree run equals the library run of ADR 1233's solved rotation and
//! of the connectors), E4e, P1 to P3 and P0c (a prescribed motion gives the bits of `angular_velocity`), A1 (an angle
//! expression), R1 to R6 and Rc (the refusals at load, with the key and the line), F1 and F1c (`force_patches`), K1 and
//! K2 (the keys are optional; the inventory holds them). The limits are those registered in ADR 1241 before this code
//! ran; each test prints its measured numbers and then asserts. Every case text is assembled from a template, so
//! `rules_w19c` E2 does not evaluate it.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_fv::motion_mesh::{step_explicit, MotionSource, SlidingJoin, SlidingPair, SolvedRotation};
use rcfd_fv::region_dof::{
    Argument, ConnectorKind, ConnectorSpec, ControlLaw, DofRef, DofSpec, DofSystem, Engage, EventKind,
    ExtraConnectorSpec, ExtraKind, Extrapolation, LimitAction, LimitOn, Measure, MotionSpec,
};
use rcfd_fv::sixdof::Integrator;
use rcfd_io::native_mesh::{write_file, NativeMesh};
use rcfd_mesh::gen::{annulus_3d, annulus_3d_sector, Grading};
use rcfd_mesh::sliding::SlidingInterface;
use rcfd_mesh::sliding_periodic::PeriodicSlidingInterface;
use rcfd_mesh::Mesh;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::f64::consts::PI;
use std::path::{Path, PathBuf};

const DT: f64 = 0.005;
/// `c = 4 pi mu L R1^2 R2^2 / (R2^2 - R1^2)` of ADR 1233's case (`nu = 1`, `lz = 0.1`, `R1 = 1`, `R2 = 2`).
const C: f64 = 4.0 * PI * 0.1 * 4.0 / 3.0;
const AXIS: [f64; 3] = [0.0, 0.0, 1.0];
/// The limit of the tree against the library (the acceptance's).
const TOL: f64 = 1e-12;

/// ADR 1233's case text (`solved_rotation_f1066.rs`), with the mesh, the sliding table, the start and the motions and
/// connectors left open.
const CASE: &str = r#"[mesh]
@MESH@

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

const BLOCKS: &str =
    "ny = 16\nnz = 1\nny_right = 8\nnz_right = 1\nr_in = 1.0\nr_interface = 1.5\nr_out = 2.0\nlz = 0.1";
const ANNULUS: &str = "generator = \"annulus_3d_cylindrical_interface\"\nnx = 144\nnx_right = 120";
const SECTOR: &str =
    "generator = \"annulus_3d_sector_cylindrical_interface\"\nnx = 24\nnx_right = 20\nsector_angle = 60.0";

fn generator(sector: bool) -> String {
    format!("{}\n{BLOCKS}", if sector { SECTOR } else { ANNULUS })
}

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

/// The case on `mesh` with the lines `sliding` of `[mesh.sliding]`, started at `omega0`, with the tables `tables`.
fn case(mesh: &str, sliding: &str, omega0: f64, tables: &str) -> String {
    CASE.replace("@MESH@", mesh)
        .replace("@SLIDING@", sliding)
        .replace("@INITIAL@", &start(omega0))
        .replace("@TABLES@", tables)
}

/// `[motions.rotor]`, solved, with the inertia `inertia` and `more` lines.
fn rotor(inertia: f64, more: &str) -> String {
    format!(
        "\n[motions.rotor]\nregion = \"rotor\"\nkind = \"solved\"\naxis = [0.0, 0.0, 1.0]\ninertia = {inertia:?}\n{more}"
    )
}

const MOTION: &str = "motion = \"rotor\"";

/// E1's tables: a free rotor of inertia 20 at the speed 1.
fn e1_tables() -> String {
    rotor(20.0, "\n[motions.rotor.initial]\nangular_velocity = 1.0\n")
}

/// E2's tables: inertia 1 from rest under the constant torque `value`.
fn e2_tables(value: f64) -> String {
    format!(
        "{}\n[connectors.drive]\ntype = \"constant\"\na = \"rotor.rotation\"\nvalue = {value:?}\n",
        rotor(1.0, "")
    )
}

/// E2 on the generator.
fn e2(sector: bool) -> String {
    case(&generator(sector), MOTION, 0.0, &e2_tables(C))
}

fn e3_tables() -> String {
    format!(
        "{}\n[connectors.drive]\ntype = \"table\"\na = \"rotor.rotation\"\nagainst = \"speed\"\npoints = [[0.0, {:?}], [4.0, {:?}]]\n",
        rotor(1.0, ""),
        2.0 * C,
        -2.0 * C
    )
}

fn e4_tables() -> String {
    format!(
        "{}\n[connectors.drive]\ntype = \"table\"\na = \"rotor.rotation\"\nagainst = \"time\"\npoints = [[0.0, 2.0], [0.2, 2.0], [0.4, 0.0]]\nextrapolation = \"hold\"\n\n[connectors.governor]\ntype = \"limit\"\na = \"rotor.rotation\"\nagainst = \"speed\"\nmax = 0.15\naction = \"stop\"\n\n[connectors.brake]\ntype = \"brake\"\na = \"rotor.rotation\"\ntorque = 0.5\n\n[connectors.brake.engage]\nat_time = 0.5\n",
        rotor(1.0, "")
    )
}

fn e5_tables() -> String {
    format!(
        "{}\n[motions.motor]\nkind = \"solved\"\naxis = [0.0, 0.0, 1.0]\ninertia = 0.5\n\n[connectors.shaft]\ntype = \"spring\"\na = \"motor.rotation\"\nb = \"rotor.rotation\"\nstiffness = 50.0\n\n[connectors.shaft_damping]\ntype = \"damper\"\na = \"motor.rotation\"\nb = \"rotor.rotation\"\ndamping = 1.0\n\n[connectors.speed_control]\ntype = \"controller\"\na = \"motor.rotation\"\nmeasured = \"motor.rotation.speed\"\nsetpoint = 1.0\nkp = 2.0\nki = 5.0\noutput_limits = [-3.0, 3.0]\n\n[connectors.windage]\ntype = \"controller\"\na = \"motor.rotation\"\nlaw = \"expression\"\nexpression = \"-0.1 * motor.rotation.speed\"\n",
        rotor(1.0, "")
    )
}

fn parse(text: &str) -> Case {
    Case::parse_toml(text).unwrap_or_else(|d| panic!("{d:?}\n{text}"))
}

// ---- the library side: the specifications written out, the join built from the generators' calls (ADR 1233) ----

fn motion(name: &str, region: Option<&str>, inertia: f64, omega0: f64) -> MotionSpec {
    MotionSpec {
        name: name.into(),
        region: region.map(String::from),
        dofs: vec![DofSpec::rotation("rotation", AXIS, [0.0; 3], inertia).starting(0.0, omega0)],
    }
}

fn linear(name: &str, kind: ConnectorKind, a: &str, b: Option<&str>) -> ConnectorSpec {
    ConnectorSpec {
        name: name.into(),
        kind,
        a: DofRef::new(a, "rotation"),
        b: b.map(|b| DofRef::new(b, "rotation")),
    }
}

fn extra(name: &str, kind: ExtraKind, a: &str) -> ExtraConnectorSpec {
    ExtraConnectorSpec {
        name: name.into(),
        kind,
        a: DofRef::new(a, "rotation"),
        b: None,
    }
}

fn one(inertia: f64, omega0: f64, lin: Vec<ConnectorSpec>, ext: Vec<ExtraConnectorSpec>) -> DofSystem {
    DofSystem::with_connectors(vec![motion("rotor", Some("rotor"), inertia, omega0)], lin, ext, false).unwrap()
}

fn e2_system(value: f64) -> DofSystem {
    let drive = linear("drive", ConnectorKind::ConstantLoad { value }, "rotor", None);
    one(1.0, 0.0, vec![drive], vec![])
}

fn e3_system() -> DofSystem {
    let table = ExtraKind::Table {
        against: Argument::Speed,
        points: vec![[0.0, 2.0 * C], [4.0, -2.0 * C]],
        extrapolation: Extrapolation::Refuse,
    };
    one(1.0, 0.0, vec![], vec![extra("drive", table, "rotor")])
}

/// E4's connectors in name order: brake, drive, governor.
fn e4_system() -> DofSystem {
    let brake = ExtraKind::Brake {
        torque: 0.5,
        engage: Engage::AtTime(0.5),
    };
    let drive = ExtraKind::Table {
        against: Argument::Time,
        points: vec![[0.0, 2.0], [0.2, 2.0], [0.4, 0.0]],
        extrapolation: Extrapolation::Hold,
    };
    let governor = ExtraKind::Limit {
        on: LimitOn::Speed,
        min: None,
        max: Some(0.15),
        action: LimitAction::Stop { restitution: 0.0 },
    };
    one(
        1.0,
        0.0,
        vec![],
        vec![
            extra("brake", brake, "rotor"),
            extra("drive", drive, "rotor"),
            extra("governor", governor, "rotor"),
        ],
    )
}

/// E5's motions (motor, rotor) and connectors in name order.
fn e5_system() -> DofSystem {
    let shaft = ConnectorKind::TorsionalSpring {
        stiffness: 50.0,
        rest: 0.0,
    };
    let pi = ExtraKind::Controller(ControlLaw::Pi {
        measured: DofRef::new("motor", "rotation"),
        quantity: Measure::Speed,
        setpoint: 1.0,
        kp: 2.0,
        ki: 5.0,
        min: Some(-3.0),
        max: Some(3.0),
    });
    let windage = ExtraKind::Controller(ControlLaw::Expression {
        source: "-0.1 * motor.rotation.speed".into(),
    });
    DofSystem::with_connectors(
        vec![
            motion("motor", None, 0.5, 0.0),
            motion("rotor", Some("rotor"), 1.0, 0.0),
        ],
        vec![
            linear("shaft", shaft, "motor", Some("rotor")),
            linear(
                "shaft_damping",
                ConnectorKind::Damper { damping: 1.0 },
                "motor",
                Some("rotor"),
            ),
        ],
        vec![extra("speed_control", pi, "motor"), extra("windage", windage, "motor")],
        false,
    )
    .unwrap()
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

/// What a run leaves: the fields (ux, uy, uz, p, the face flux), the mesh points and the angle after every step.
struct Out {
    fields: Vec<Vec<f64>>,
    points: Vec<[f64; 3]>,
    angles: Vec<f64>,
}

fn out(sim: &Simulation, angles: Vec<f64>) -> Out {
    let s = sim.pimple_solver().unwrap();
    let mut fields: Vec<Vec<f64>> = (0..3).map(|k| s.u.values.iter().map(|u| u[k]).collect()).collect();
    fields.push(s.p.values.clone());
    fields.push(s.phi.clone());
    Out {
        fields,
        points: s.geom.mesh.points().to_vec(),
        angles,
    }
}

/// The library run of ADR 1233's `Run`: the tree builds the solver of the case with `angular_velocity = 1` and never
/// steps; `steps` explicit steps of a join of `pair(sector)` with the rotor walls `walls` and the source of
/// `rotor.rotation` of `system`. With `load` the join sums that patch. Returns the run and the kinds of its events.
fn library(
    sector: bool,
    omega0: f64,
    system: DofSystem,
    steps: usize,
    zmin_wall: bool,
    load: Option<&str>,
) -> (Out, Vec<EventKind>) {
    let text = case(&generator(sector), "angular_velocity = 1.0", omega0, "");
    let text = if zmin_wall {
        text.replace(
            "velocity = \"symmetry\"\n\n[boundaries.zmax]",
            "velocity = \"fixed\"\n\n[boundaries.zmax]",
        )
    } else {
        text
    };
    let mut sim = Simulation::new(&parse(&text)).unwrap_or_else(|e| panic!("{e:?}"));
    let walls: Vec<String> = if zmin_wall {
        vec!["inner".into(), "zmin".into()]
    } else {
        vec!["inner".into()]
    };
    let mut join = SlidingJoin::new(pair(sector), walls, false, 1.0, 1.0);
    if let Some(p) = load {
        join = join.with_load_patches(vec![p.to_string()]);
    }
    join.set_wall_speed(sim.pimple_solver_mut().unwrap(), omega0).unwrap();
    let mut src =
        SolvedRotation::new(system, "rotor", "rotation", Integrator::Rk4, if sector { 6 } else { 1 }).unwrap();
    let mut angles = Vec::new();
    for n in 0..steps {
        let s = sim.pimple_solver_mut().unwrap();
        let source: &mut dyn MotionSource = &mut src;
        step_explicit(source, &mut join, s, DT).unwrap_or_else(|e| panic!("library step {n}: {e}"));
        angles.push(join.record().unwrap().angle);
    }
    let events = src.system().events().iter().map(|e| e.kind).collect();
    (out(&sim, angles), events)
}

/// `steps` steps of the tree on `text`.
fn tree(text: &str, steps: usize) -> Out {
    let mut sim = Simulation::new(&parse(text)).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    for n in 0..steps {
        sim.step();
        assert!(sim.failure().is_none(), "tree step {n}: {:?}", sim.failure());
    }
    let angles = sim
        .monitors
        .get("sliding_angle")
        .expect("the monitor sliding_angle")
        .y
        .clone();
    out(&sim, angles)
}

fn worst(x: impl Iterator<Item = f64>) -> f64 {
    x.fold(0.0, |m, d| if d.is_nan() { f64::INFINITY } else { m.max(d) })
}

/// The measures of ADR 1241: the fields (the largest difference over the largest value of `b`'s, the worst of the
/// five), the mesh points [m] and the angle at every step [rad].
fn measures(a: &Out, b: &Out) -> (f64, f64, f64) {
    assert_eq!(a.fields.len(), b.fields.len());
    let field = |x: &Vec<f64>, y: &Vec<f64>| {
        assert_eq!(x.len(), y.len());
        let d = worst(x.iter().zip(y).map(|(p, q)| (p - q).abs()));
        let s = worst(y.iter().map(|q| q.abs()));
        if s > 0.0 {
            d / s
        } else {
            d
        }
    };
    let fields = worst(a.fields.iter().zip(&b.fields).map(|(x, y)| field(x, y)));
    assert_eq!(a.points.len(), b.points.len());
    let points = worst(
        a.points
            .iter()
            .zip(&b.points)
            .flat_map(|(p, q)| (0..3).map(move |k| (p[k] - q[k]).abs())),
    );
    assert_eq!(a.angles.len(), b.angles.len());
    let angles = worst(a.angles.iter().zip(&b.angles).map(|(p, q)| (p - q).abs()));
    (fields, points, angles)
}

/// A tree run against a library run within the acceptance's limit.
fn equal(what: &str, t: &Out, l: &Out) {
    let (f, p, a) = measures(t, l);
    println!(
        "{what}: fields {f:.3e}, points {p:.3e} m, angle {a:.3e} rad over {} steps to {:.6} rad (limit {TOL:.0e})",
        l.angles.len(),
        l.angles.last().copied().unwrap_or(0.0)
    );
    assert!(f <= TOL && p <= TOL && a <= TOL, "{what}");
    assert!(
        l.angles.last().is_some_and(|x| *x != 0.0),
        "{what}: the rotor did not turn"
    );
}

fn who(sector: bool) -> &'static str {
    if sector {
        "sector"
    } else {
        "annulus"
    }
}

fn e1(sector: bool) {
    let t = tree(&case(&generator(sector), MOTION, 1.0, &e1_tables()), 40);
    let (l, _) = library(sector, 1.0, one(20.0, 1.0, vec![], vec![]), 40, false, None);
    equal(&format!("E1 {}", who(sector)), &t, &l);
}

fn e2_check(sector: bool) {
    let t = tree(&e2(sector), 40);
    let (l, _) = library(sector, 0.0, e2_system(C), 40, false, None);
    equal(&format!("E2 {}", who(sector)), &t, &l);
}

fn e3(sector: bool) {
    let t = tree(&case(&generator(sector), MOTION, 0.0, &e3_tables()), 40);
    let (l, _) = library(sector, 0.0, e3_system(), 40, false, None);
    equal(&format!("E3 {}", who(sector)), &t, &l);
}

#[test]
fn e1_free_rotor_tree_equals_library_annulus() {
    e1(false);
}

#[test]
fn e1_free_rotor_tree_equals_library_sector() {
    e1(true);
}

#[test]
fn e2_constant_torque_tree_equals_library_annulus() {
    e2_check(false);
}

#[test]
fn e2_constant_torque_tree_equals_library_sector() {
    e2_check(true);
}

#[test]
fn e3_table_torque_tree_equals_library_annulus() {
    e3(false);
}

#[test]
fn e3_table_torque_tree_equals_library_sector() {
    e3(true);
}

#[test]
fn e4_table_limit_and_brake_tree_equals_library() {
    let t = tree(&case(&generator(true), MOTION, 0.0, &e4_tables()), 200);
    let (l, events) = library(true, 0.0, e4_system(), 200, false, None);
    println!("E4e: the library run's events {events:?}");
    equal("E4 sector", &t, &l);
    for kind in [EventKind::SpeedHeld, EventKind::BrakeEngaged, EventKind::BrakeStick] {
        assert!(events.contains(&kind), "E4e: no event {kind:?}");
    }
}

#[test]
fn e5_two_motions_shaft_and_controllers_tree_equals_library() {
    let t = tree(&case(&generator(true), MOTION, 0.0, &e5_tables()), 100);
    let (l, _) = library(true, 0.0, e5_system(), 100, false, None);
    equal("E5 sector", &t, &l);
}

#[test]
fn ec_the_comparison_sees_another_torque() {
    let t = tree(&e2(false), 40);
    let (l, _) = library(false, 0.0, e2_system(C * (1.0 + 1e-9)), 40, false, None);
    let (f, p, a) = measures(&t, &l);
    println!("Ec: fields {f:.3e}, points {p:.3e} m, angle {a:.3e} rad (the fields must be > {TOL:.0e})");
    assert!(f > TOL, "Ec: the measure does not see a torque 1e-9 larger");
}

// ---- the named pair (F-1030, F-1031) ----

fn folder(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rcfd_f1069_{}_{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// A part of a patch of `two_blocks`: the block, its patch, its point and cell offsets.
type Part<'a> = (&'a Mesh, &'a str, usize, usize);

/// `two_blocks` of `sliding_named_interface_f1031.rs`: the generator's two blocks one after the other, the patches
/// `inner`, `rotor_side`, `stator_side`, `outer`, `zmin`, `zmax` and the cell zone `rotor`.
fn two_blocks(a: &Mesh, b: &Mesh) -> Mesh {
    let (npa, nca) = (a.n_points(), a.n_cells());
    let mut points = a.points().to_vec();
    points.extend_from_slice(b.points());
    let (mut faces, mut owner, mut neighbour) = (Vec::new(), Vec::new(), Vec::new());
    for (m, dp, dc) in [(a, 0, 0), (b, npa, nca)] {
        for f in 0..m.n_internal_faces() {
            faces.push(m.face_points(f).iter().map(|q| q + dp).collect::<Vec<usize>>());
            owner.push(m.owner()[f] + dc);
            neighbour.push(m.neighbour()[f] + dc);
        }
    }
    let parts: [(&str, Vec<Part>); 6] = [
        ("inner", vec![(a, "inner", 0, 0)]),
        ("rotor_side", vec![(a, "outer", 0, 0)]),
        ("stator_side", vec![(b, "inner", npa, nca)]),
        ("outer", vec![(b, "outer", npa, nca)]),
        ("zmin", vec![(a, "zmin", 0, 0), (b, "zmin", npa, nca)]),
        ("zmax", vec![(a, "zmax", 0, 0), (b, "zmax", npa, nca)]),
    ];
    let mut patches = Vec::new();
    for (name, list) in parts {
        let mut size = 0;
        let kind = list[0].0.patch(list[0].1).unwrap().kind.clone();
        for (m, p, dp, dc) in list {
            for f in m.patch(p).unwrap().faces() {
                faces.push(m.face_points(f).iter().map(|q| q + dp).collect());
                owner.push(m.owner()[f] + dc);
                size += 1;
            }
        }
        patches.push((name.to_string(), kind, size));
    }
    let mut out = Mesh::from_face_lists(points, faces, owner, neighbour, patches).unwrap();
    out.add_cell_zone("rotor", (0..nca).collect()).unwrap();
    out
}

/// The annulus's two blocks with `ny` radial cells in the rotor block, in one file in `dir`; the `[mesh]` lines that
/// read it, and the entry `stage` of `mesh.interfaces`.
fn file_mesh(dir: &Path, ny: usize) -> (String, String) {
    let a = annulus_3d(144, ny, 1, 1.0, 1.5, 0.1, 0.0, Grading::Uniform).unwrap();
    let b = annulus_3d(120, 8, 1, 1.5, 2.0, 0.1, 0.0, Grading::Uniform).unwrap();
    let path = dir.join("f.rcfdmesh");
    let native = NativeMesh {
        mesh: Some(two_blocks(&a, &b)),
        ..Default::default()
    };
    write_file(&path, &native).unwrap();
    (
        format!("source = \"file\"\nfile = \"{}\"", path.to_string_lossy().replace('\\', "/")),
        "\n[mesh.interfaces.stage]\nrotor_zone = \"rotor\"\nrotor_patch = \"rotor_side\"\nstator_patch = \"stator_side\"\norigin = [0.0, 0.0, 0.0]\naxis = [0.0, 0.0, 1.0]\n".to_string(),
    )
}

#[test]
fn e6_the_named_pair_tree_equals_library() {
    let dir = folder("e6");
    let (mesh, entry) = file_mesh(&dir, 16);
    let text = case(
        &mesh,
        &format!("interface = \"stage\"\n{MOTION}"),
        0.0,
        &format!("{entry}{}", e2_tables(C)),
    );
    let t = tree(&text, 40);
    let (l, _) = library(false, 0.0, e2_system(C), 40, false, None);
    equal("E6 named pair", &t, &l);
}

// ---- a prescribed motion ----

/// The pairs of `motion_mesh_bits_f1065.rs` (B1, B2), `@MESH@` and `@SLIDING@` left open.
const BITS: &str = r#"[mesh]
@MESH@
@SLIDING@
[physics]
nu = 0.01

[initial]
velocity_expression_x = "-0.2 [1/s] * y"
velocity_expression_y = "0.2 [1/s] * x"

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
non_orthogonal_correctors = 6
momentum_rel_tol = 1e-13
pressure_rel_tol = 1e-13
pressure_abs_tol = 1e-16
momentum_max_iter = 5000
pressure_max_iter = 5000
dt = 0.005
end_time = 10.0
"#;

const BITS_BLOCKS: &str =
    "ny = 8\nnz = 1\nny_right = 8\nnz_right = 1\nr_in = 1.0\nr_interface = 1.5\nr_out = 2.0\nlz = 0.1";

/// A case of `BITS`: `key` is the lines of `[mesh.sliding]` beside `rotor_walls`, `tables` the motion.
fn bits(mesh: &str, key: &str, walls: &str, tables: &str) -> String {
    BITS.replace("@MESH@", mesh).replace(
        "@SLIDING@",
        &format!("\n[mesh.sliding]\n{key}\nrotor_walls = \"{walls}\"\n{tables}"),
    )
}

/// `[motions.rotor]`, prescribed, with the line `how`.
fn prescribed(how: &str) -> String {
    format!("\n[motions.rotor]\nregion = \"rotor\"\nkind = \"prescribed\"\naxis = [0.0, 0.0, 1.0]\n{how}\n")
}

/// The bit patterns of a run.
fn bit_patterns(o: &Out) -> Vec<u64> {
    let f = o.fields.iter().flatten().map(|x| x.to_bits());
    f.chain(o.points.iter().flatten().map(|x| x.to_bits())).collect()
}

/// The run with `angular_velocity = 1` and the run with a prescribed motion of `speed`, `steps` steps each.
fn key_and_motion(mesh: &str, extra_key: &str, entry: &str, walls: &str, speed: f64, steps: usize) -> (Out, Out) {
    let with_key = bits(mesh, &format!("{extra_key}angular_velocity = 1.0"), walls, entry);
    let with_motion = bits(
        mesh,
        &format!("{extra_key}{MOTION}"),
        walls,
        &format!("{entry}{}", prescribed(&format!("angular_velocity = {speed:?}"))),
    );
    (tree(&with_key, steps), tree(&with_motion, steps))
}

fn same_bits(what: &str, a: &Out, b: &Out) {
    let (x, y) = (bit_patterns(a), bit_patterns(b));
    let differing = x.iter().zip(&y).filter(|(p, q)| p != q).count();
    println!(
        "{what}: {} values, {differing} differ in their bits; angle {:?}",
        x.len(),
        a.angles.last()
    );
    assert!(x.len() == y.len() && differing == 0, "{what}");
}

#[test]
fn p1_a_prescribed_motion_gives_the_bits_of_angular_velocity_annulus() {
    let mesh = format!("{ANNULUS}\n{BITS_BLOCKS}");
    let (a, b) = key_and_motion(&mesh, "", "", "rotating", 1.0, 30);
    same_bits("P1 annulus", &a, &b);
    // P0c: one ulp of speed
    let (_, c) = key_and_motion(&mesh, "", "", "rotating", f64::from_bits(1f64.to_bits() + 1), 30);
    let differing = bit_patterns(&a)
        .iter()
        .zip(&bit_patterns(&c))
        .filter(|(p, q)| p != q)
        .count();
    println!("P0c: {differing} values differ in their bits (must be > 0)");
    assert!(differing > 0, "P0c: the comparison does not see one ulp of speed");
}

#[test]
fn p2_a_prescribed_motion_gives_the_bits_of_angular_velocity_sector() {
    let (a, b) = key_and_motion(&format!("{SECTOR}\n{BITS_BLOCKS}"), "", "", "rest", 1.0, 30);
    same_bits("P2 sector", &a, &b);
}

#[test]
fn p3_a_prescribed_motion_gives_the_bits_of_angular_velocity_named_pair() {
    // NF(rotating) of sliding_named_interface_f1031.rs: its file, its strain field, its time step
    let dir = folder("p3");
    let (mesh, entry) = file_mesh(&dir, 8);
    let nf = |text: String| {
        text.replace(
            "velocity_expression_x = \"-0.2 [1/s] * y\"",
            "velocity_expression_x = \"0.5 [1/s] * x\"",
        )
        .replace(
            "velocity_expression_y = \"0.2 [1/s] * x\"",
            "velocity_expression_y = \"-0.5 [1/s] * y\"",
        )
        .replace(
            "dt = 0.005\nend_time = 10.0",
            "dt = 0.00545415391248228\nend_time = 1.0",
        )
    };
    let key = "interface = \"stage\"\n";
    let with_key = nf(bits(&mesh, &format!("{key}angular_velocity = 1.0"), "rotating", &entry));
    let with_motion = nf(bits(
        &mesh,
        &format!("{key}{MOTION}"),
        "rotating",
        &format!("{entry}{}", prescribed("angular_velocity = 1.0")),
    ));
    assert!(with_key.contains("0.00545415391248228") && with_key.contains("0.5 [1/s] * x"));
    same_bits("P3 named pair", &tree(&with_key, 10), &tree(&with_motion, 10));
}

fn a1(sector: bool) {
    let mesh = format!("{}\n{BITS_BLOCKS}", if sector { SECTOR } else { ANNULUS });
    let how = "angle_expression = \"t / 1 [s] + 0.25 * (1 - cos(2 * t / 1 [s]))\"";
    let text = bits(&mesh, MOTION, "rotating", &prescribed(how));
    let mut sim = Simulation::new(&parse(&text)).unwrap_or_else(|e| panic!("{e:?}"));
    for n in 0..60 {
        sim.step();
        assert!(sim.failure().is_none(), "A1 step {n}: {:?}", sim.failure());
    }
    let m = sim.monitors.get("sliding_angle").unwrap();
    assert_eq!(m.y.len(), 60);
    let err = worst(
        m.x.iter()
            .zip(&m.y)
            .map(|(t, a)| (a - (t + 0.25 * (1.0 - (2.0 * t).cos()))).abs()),
    );
    println!(
        "A1 {}: the largest difference from theta(t) {err:.3e} rad over 60 steps to {:.6} rad (limit {TOL:.0e})",
        who(sector),
        m.y[59]
    );
    assert!(err <= TOL && m.y[59] > 0.3, "A1 {}", who(sector));
}

#[test]
fn a1_an_angle_expression_is_turned_annulus() {
    a1(false);
}

#[test]
fn a1_an_angle_expression_is_turned_sector() {
    a1(true);
}

// ---- force_patches ----

#[test]
fn f1_force_patches_choose_the_walls_of_the_load() {
    let zmin_wall = |text: String| {
        let t = text.replace(
            "velocity = \"symmetry\"\n\n[boundaries.zmax]",
            "velocity = \"fixed\"\n\n[boundaries.zmax]",
        );
        assert_ne!(t, text);
        t
    };
    let with = |patches: &str| {
        let tables = e2_tables(C).replace(
            "inertia = 1.0\n",
            &format!("inertia = 1.0\nforce_patches = {patches}\n"),
        );
        zmin_wall(case(&generator(false), MOTION, 0.0, &tables))
    };
    let t = tree(&with("[\"inner\"]"), 20);
    let (l, _) = library(false, 0.0, e2_system(C), 20, true, Some("inner"));
    equal("F1 annulus", &t, &l);
    // F1c: without the key the torque on zmin loads the rotor as well
    let all = tree(&zmin_wall(e2(false)), 20);
    let (f, _, a) = measures(&t, &all);
    println!("F1c: fields {f:.3e}, angle {a:.3e} rad (the fields must be > {TOL:.0e})");
    assert!(f > TOL, "F1c: force_patches changes nothing");
    // a patch that is not a rotor wall is refused when the run is built
    let e = match Simulation::new(&parse(&with("[\"outer\"]"))) {
        Err(e) => e,
        Ok(_) => panic!("F1: force_patches = [\"outer\"] is not refused"),
    };
    println!("F1 refusal: {}", e[0]);
    assert_eq!(e[0].path, "motions.rotor.force_patches");
    assert!(e[0].message.contains("'outer'"));
}

// ---- the refusals at load ----

/// The 1-based line of `text` that starts with `marker`.
fn line_of(text: &str, marker: &str) -> usize {
    let found = text.lines().position(|l| l.trim_start().starts_with(marker));
    found.unwrap_or_else(|| panic!("no line starts with {marker:?} in\n{text}")) + 1
}

/// `text` is refused by `Case::parse_toml` with a diagnostic at `path` on the line that starts with `marker`; its
/// message.
fn refused(what: &str, text: &str, path: &str, marker: &str) -> String {
    let d = match Case::parse_toml(text) {
        Err(d) => d,
        Ok(_) => panic!("{what}: not refused\n{text}"),
    };
    let shown: Vec<String> = d.iter().map(ToString::to_string).collect();
    let hit = d.iter().find(|x| x.path == path);
    let hit = hit.unwrap_or_else(|| panic!("{what}: no diagnostic at {path}: {shown:#?}"));
    println!("{what}: {hit}");
    assert_eq!(
        hit.line,
        Some(line_of(text, marker)),
        "{what}: the line of {path}: {shown:#?}"
    );
    hit.message.clone()
}

/// `text` with `old` replaced by `new` (`old` must be there).
fn with(text: &str, old: &str, new: &str) -> String {
    assert!(text.contains(old), "the text has no {old:?}");
    text.replacen(old, new, 1)
}

/// The planar slider of `sliding_planar_case_f729.rs` with the lines `sliding` and the tables `tables`.
fn planar(sliding: &str, tables: &str) -> String {
    format!(
        "[mesh]\ngenerator = \"{}\"\nnx = 20\nny = 16\nlx = 1.0\nly = 1.0\nperiodic_x = true\n\n[mesh.sliding]\nrotor_walls = \"rotating\"\n{sliding}\n[mesh.sliding.planar]\nslide_velocity = 1.0\nstator_nx = 16\n\n[physics]\nnu = 0.1\n\n[boundaries.ymin]\nvelocity = \"fixed\"\n\n[boundaries.ymax]\nvelocity = \"fixed\"\n\n[solver]\nalgorithm = \"piso\"\nconvection = \"central\"\ndt = 0.00493\nend_time = 10.0\n{tables}",
        "box_2d"
    )
}

#[test]
fn r1_a_missing_region_is_refused_with_its_key_and_line() {
    let base = e2(false);
    let m = refused(
        "R1 another zone",
        &with(&base, "region = \"rotor\"", "region = \"rotr\""),
        "motions.rotor.region",
        "region =",
    );
    assert!(m.contains("\"rotr\"") && m.contains("'rotor'"), "R1: {m}");
    refused(
        "R1 absent",
        &with(&base, "region = \"rotor\"\n", ""),
        "motions.rotor.region",
        "[motions.rotor]",
    );
}

#[test]
fn r2_an_unknown_connector_end_is_refused_with_its_key_and_line() {
    let base = e2(false);
    let a = "a = \"rotor.rotation\"";
    let m = refused(
        "R2 no motion",
        &with(&base, a, "a = \"rotr.rotation\""),
        "connectors.drive.a",
        "a =",
    );
    assert!(m.contains("'rotr.rotation'") && m.contains("rotor.rotation"), "R2: {m}");
    refused(
        "R2 no DOF",
        &with(&base, a, "a = \"rotor.spin\""),
        "connectors.drive.a",
        "a =",
    );
    refused(
        "R2 b",
        &with(&base, a, "a = \"rotor.rotation\"\nb = \"stator.rotation\""),
        "connectors.drive.b",
        "b =",
    );
    let other = format!(
        "{base}{}",
        prescribed("angular_velocity = 1.0")
            .replace("[motions.rotor]", "[motions.fan]")
            .replace("region = \"rotor\"\n", "")
    );
    let m = refused(
        "R2 a prescribed motion",
        &with(&other, a, "a = \"fan.rotation\""),
        "connectors.drive.a",
        "a =",
    );
    assert!(m.contains("prescribed"), "R2: {m}");
}

#[test]
fn r3_angular_velocity_and_motion_together_are_refused() {
    let text = with(&e2(false), MOTION, &format!("angular_velocity = 1.0\n{MOTION}"));
    let m = refused("R3", &text, "mesh.sliding.motion", "motion =");
    assert!(m.contains("angular_velocity") && m.contains("not both"), "R3: {m}");
}

#[test]
fn r4_an_axis_of_zero_length_is_refused() {
    let base = e2(false);
    let axis = "axis = [0.0, 0.0, 1.0]";
    let m = refused(
        "R4 zero",
        &with(&base, axis, "axis = [0.0, 0.0, 0.0]"),
        "motions.rotor.axis",
        "axis =",
    );
    assert!(m.contains("zero length"), "R4: {m}");
    refused(
        "R4 absent",
        &with(&base, &format!("{axis}\n"), ""),
        "motions.rotor.axis",
        "[motions.rotor]",
    );
}

#[test]
fn r5_a_region_moved_by_two_motions_is_refused_naming_both() {
    let second = prescribed("angular_velocity = 1.0").replace("[motions.rotor]", "[motions.second]");
    let text = format!("{}{second}", e2(false));
    let d = Case::parse_toml(&text).expect_err("R5: not refused");
    let hit = d
        .iter()
        .find(|x| x.path == "motions.second.region")
        .expect("R5: no diagnostic at the second motion");
    println!("R5: {hit}");
    // the second `region =` line of the text
    let line = text
        .lines()
        .enumerate()
        .filter(|(_, l)| l.starts_with("region ="))
        .nth(1)
        .unwrap()
        .0
        + 1;
    assert_eq!(hit.line, Some(line));
    assert!(
        hit.message.matches("'rotor'").count() == 2 && hit.message.contains("'second'"),
        "R5: {}",
        hit.message
    );
}

#[test]
fn r6_the_other_refusals_are_located() {
    let base = e2(false);
    let rotor_solved = "kind = \"solved\"\naxis = [0.0, 0.0, 1.0]\ninertia = 1.0\n";
    let drive = &format!("type = \"constant\"\na = \"rotor.rotation\"\nvalue = {C:?}\n");
    let key = "mesh.sliding.motion";
    // without the connector, for the faults of the motion alone
    let alone = |motion: &str| {
        with(
            &with(&base, rotor_solved, motion),
            &format!("\n[connectors.drive]\n{drive}"),
            "",
        )
    };
    let connector = |lines: &str| with(&base, drive, lines);
    let spec = "kind = \"prescribed\"\naxis = [0.0, 0.0, 1.0]\n";
    let sector_text = bits(
        &format!("{SECTOR}\n{BITS_BLOCKS}"),
        MOTION,
        "rest",
        &prescribed("angular_velocity = -1.0"),
    );
    let planar_tables = prescribed("angular_velocity = 1.0").replace("region = \"rotor\"\n", "");
    let rows: Vec<(&str, String, &str, &str)> = vec![
        ("no such motion", with(&base, MOTION, "motion = \"rotr\""), key, "motion ="),
        ("a fixed motion", alone("kind = \"fixed\"\n"), key, "motion ="),
        ("the planar slider", planar(&format!("{MOTION}\n"), &planar_tables), key, "motion ="),
        ("an axis along x", with(&base, "axis = [0.0, 0.0, 1.0]", "axis = [1.0, 0.0, 0.0]"), "motions.rotor.axis", "axis ="),
        ("an origin off the axis", with(&base, "inertia = 1.0", "inertia = 1.0\norigin = [0.1, 0.0, 0.0]"), "motions.rotor.origin", "origin ="),
        ("a negative speed on the sector", sector_text, "motions.rotor.angular_velocity", "angular_velocity ="),
        ("a translation", with(&base, "inertia = 1.0", "inertia = 1.0\ndofs = [\"translation\"]"), "motions.rotor.dofs", "dofs ="),
        ("speed and expression", alone(&format!("{spec}angular_velocity = 1.0\nangle_expression = \"t / 1 [s]\"\n")), "motions.rotor.angle_expression", "angle_expression ="),
        ("an expression with a dimension", alone(&format!("{spec}angle_expression = \"t\"\n")), "motions.rotor.angle_expression", "angle_expression ="),
        ("inertia on a prescribed motion", alone(&format!("{spec}angular_velocity = 1.0\ninertia = 1.0\n")), "motions.rotor.inertia", "inertia ="),
        ("inertia and inertia_from", with(&base, "inertia = 1.0\n", "inertia = 1.0\ninertia_from = { solid_case = \"blade.toml\", set = \"blade\" }\n"), "motions.rotor.inertia_from", "inertia_from ="),
        ("no inertia and no connector", alone("kind = \"solved\"\naxis = [0.0, 0.0, 1.0]\n"), "motions.rotor", "[motions.rotor]"),
        ("a table of one point", connector("type = \"table\"\na = \"rotor.rotation\"\npoints = [[0.0, 1.0]]\n"), "connectors.drive", "[connectors.drive]"),
        ("a limit against time", connector("type = \"limit\"\na = \"rotor.rotation\"\nagainst = \"time\"\nmax = 1.0\n"), "connectors.drive.against", "against ="),
        ("engage with both", connector("type = \"brake\"\na = \"rotor.rotation\"\ntorque = 1.0\nengage = { at_speed = 1.0, at_time = 1.0 }\n"), "connectors.drive.engage", "engage ="),
        ("output_limits of one number", connector("type = \"controller\"\na = \"rotor.rotation\"\nmeasured = \"rotor.rotation.speed\"\noutput_limits = [1.0]\n"), "connectors.drive.output_limits", "output_limits ="),
        ("a stiffness on a damper", connector("type = \"damper\"\na = \"rotor.rotation\"\ndamping = 1.0\nstiffness = 2.0\n"), "connectors.drive.stiffness", "stiffness ="),
    ];
    assert_eq!(rows.len(), 17);
    for (what, text, path, marker) in &rows {
        refused(&format!("R6 {what}"), text, path, marker);
    }
}

#[test]
fn rc_the_texts_without_their_faults_load() {
    let sector = bits(
        &format!("{SECTOR}\n{BITS_BLOCKS}"),
        MOTION,
        "rest",
        &prescribed("angular_velocity = 1.0"),
    );
    let clean = [
        ("E2 annulus", e2(false)),
        ("E1", case(&generator(false), MOTION, 1.0, &e1_tables())),
        ("E3", case(&generator(false), MOTION, 0.0, &e3_tables())),
        ("E4", case(&generator(true), MOTION, 0.0, &e4_tables())),
        ("E5", case(&generator(true), MOTION, 0.0, &e5_tables())),
        ("the sector, prescribed", sector),
        ("the planar slider", planar("", "")),
        // a fixed motion and a lumped solved one that no technique names
        ("unnamed motions", case(&generator(false), "angular_velocity = 1.0", 0.0, "\n[motions.casing]\nregion = \"stator\"\n\n[motions.flywheel]\nkind = \"solved\"\naxis = [1.0, 0.0, 0.0]\ninertia = 2.0\n")),
    ];
    for (what, text) in &clean {
        let d = Case::parse_toml(text).err().unwrap_or_default();
        println!("Rc {what}: {} diagnostics", d.len());
        assert!(d.is_empty(), "Rc {what}: {d:#?}\n{text}");
    }
}

// ---- the keys ----

#[test]
fn k1_the_keys_are_optional() {
    let js = rcfd_api::schema::case_schema().to_json_schema();
    let data = Case::new().tree.to_json();
    for table in ["motions", "connectors"] {
        let node = &js["properties"][table];
        println!(
            "K1 {table}: x-rcfd-optional {}, in Case::new() {}",
            node["x-rcfd-optional"],
            data.get(table).is_some()
        );
        assert_eq!(node["x-rcfd-optional"], json!(true), "K1 {table}");
        assert!(data.get(table).is_none(), "K1 {table}");
    }
    assert!(data["mesh"].get("sliding").is_none(), "K1 mesh.sliding");
    let motion = &js["properties"]["mesh"]["properties"]["sliding"]["properties"]["motion"];
    assert!(
        motion["type"] == json!("string") && motion["default"] == json!(""),
        "K1 mesh.sliding.motion"
    );
}

/// The keys of ADR 1241 as `case_key` rows of the Studio inventory: id and type.
const ROWS: [&str; 47] = [
    "case:connectors.*.a \"string\"",
    "case:connectors.*.action \"string\"",
    "case:connectors.*.against \"string\"",
    "case:connectors.*.b \"string\"",
    "case:connectors.*.damping \"number\"",
    "case:connectors.*.engage.at_speed \"number\"",
    "case:connectors.*.engage.at_time \"number\"",
    "case:connectors.*.expression \"string\"",
    "case:connectors.*.extrapolation \"string\"",
    "case:connectors.*.ki \"number\"",
    "case:connectors.*.kp \"number\"",
    "case:connectors.*.law \"string\"",
    "case:connectors.*.max \"number\"",
    "case:connectors.*.measured \"string\"",
    "case:connectors.*.min \"number\"",
    "case:connectors.*.output_limits \"array\"",
    "case:connectors.*.points \"array\"",
    "case:connectors.*.rest \"number\"",
    "case:connectors.*.restitution \"number\"",
    "case:connectors.*.setpoint \"number\"",
    "case:connectors.*.stiffness \"number\"",
    "case:connectors.*.torque \"number\"",
    "case:connectors.*.type \"string\"",
    "case:connectors.*.value \"number\"",
    "case:mesh.sliding.motion \"string\"",
    "case:motions.*.angle_expression \"string\"",
    "case:motions.*.angular_velocity \"number\"",
    "case:motions.*.axis \"array\"",
    "case:motions.*.coupling.first_factor \"number\"",
    "case:motions.*.coupling.max_iterations \"integer\"",
    "case:motions.*.coupling.relaxation \"string\"",
    "case:motions.*.coupling.scheme \"string\"",
    "case:motions.*.coupling.tolerance \"number\"",
    "case:motions.*.coupling.torque_scale \"number\"",
    "case:motions.*.dofs \"array\"",
    "case:motions.*.force_patches \"array\"",
    "case:motions.*.inertia \"number\"",
    "case:motions.*.inertia_from.set \"string\"",
    "case:motions.*.inertia_from.solid_case \"string\"",
    "case:motions.*.initial.angle \"number\"",
    "case:motions.*.initial.angular_velocity \"number\"",
    "case:motions.*.initial.position \"number\"",
    "case:motions.*.initial.velocity \"number\"",
    "case:motions.*.kind \"string\"",
    "case:motions.*.mass \"number\"",
    "case:motions.*.origin \"array\"",
    "case:motions.*.region \"string\"",
];

/// K2, the half a test can hold: the committed inventory has every key of ADR 1241 with its type. That it gained
/// nothing else and lost nothing is shown against the base's inventory in the addendum (the comparison needs the base).
#[test]
fn k2_the_inventory_holds_the_new_keys() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../apps/studio-web/capabilities/inventory.json");
    let inv: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    let committed: BTreeSet<String> = inv["capabilities"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c["kind"] == json!("case_key"))
        .map(|c| {
            format!(
                "{} {}",
                c["id"].as_str().unwrap(),
                c.get("type").cloned().unwrap_or(Value::Null)
            )
        })
        .collect();
    let missing: Vec<&str> = ROWS.iter().copied().filter(|r| !committed.contains(*r)).collect();
    let ours = |r: &&String| r.starts_with("case:motions.") || r.starts_with("case:connectors.");
    let extra: Vec<&String> = committed
        .iter()
        .filter(ours)
        .filter(|r| !ROWS.contains(&r.as_str()))
        .collect();
    println!(
        "K2: {} case_key rows committed; missing {missing:?}; rows of the tables not in the list {extra:?}",
        committed.len()
    );
    assert!(missing.is_empty() && extra.is_empty(), "K2");
}
