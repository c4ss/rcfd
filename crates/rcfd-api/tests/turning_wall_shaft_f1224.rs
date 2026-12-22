//! F-1224 (ADR 1263): a turning wall of `[mesh.sliding.pressure]` on the shaft of a solved rotation. The limits are those
//! registered in ADR 1263 before this code ran; each test prints its numbers, then asserts. Every case text is assembled
//! from a template, so `rules_w19c` E2 does not evaluate it.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::motion_mesh::{MeshTechnique, Pose, RigidMap, SlidingJoin, SlidingPair, StepData, Turn};
use rcfd_fv::sixdof::patch_force_moment;
use rcfd_mesh::gen::{annulus_3d, Grading};
use rcfd_mesh::sliding::SlidingInterface;
use std::f64::consts::PI;

const AXIS: Vec3 = [0.0, 0.0, 1.0];
/// `c = 4 pi mu L R1^2 R2^2 / (R2^2 - R1^2)` of the annulus (`mu = 1`, `L = 0.1`, `R1 = 1`, `R2 = 2`).
const C: f64 = 4.0 * PI * 0.1 * 4.0 / 3.0;

/// ADR 1233's case text on the annulus, with the outer wall, the pressure table, the start and the motions left open.
const CASE: &str = r#"[mesh]
generator = "annulus_3d_cylindrical_interface"
nx = 144
nx_right = 120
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
rotor_walls = "@WALLS@"
@PRESSURE@
[physics]
nu = 1.0

[initial]
@INITIAL@

[boundaries.inner]
velocity = "fixed"

[boundaries.outer]
@OUTER@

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

const TURNING: &str = "\n[mesh.sliding.pressure]\nturning_walls = [\"outer\"]\n";
const REST: &str = "velocity = \"fixed\"";

/// The outer wall's boundary, a turning wall at `rate` (0: the key not written).
fn turning(rate: f64) -> String {
    let r = if rate == 0.0 {
        String::new()
    } else {
        format!("\nwall_rotation_rate = {rate:?}")
    };
    format!("velocity = \"moving_wall\"\nwall_velocity_projection = \"tangential\"{r}")
}

/// The case: the line `sliding` of `[mesh.sliding]`, the start `u = (a + b/r^2) (-y, x)`, the outer wall, the tables.
fn case(sliding: &str, walls: &str, (a, b): (f64, f64), outer: &str, pressure: &str, tables: &str) -> String {
    let initial = if (a, b) == (0.0, 0.0) {
        "velocity = [0.0, 0.0, 0.0]".to_string()
    } else {
        format!(
            "velocity_expression_x = \"-({a:?} [1/s] + {b:?} [m^2/s] / (x^2 + y^2)) * y\"\n\
             velocity_expression_y = \"({a:?} [1/s] + {b:?} [m^2/s] / (x^2 + y^2)) * x\""
        )
    };
    CASE.replace("@SLIDING@", sliding)
        .replace("@WALLS@", walls)
        .replace("@PRESSURE@", pressure)
        .replace("@INITIAL@", &initial)
        .replace("@OUTER@", outer)
        .replace("@TABLES@", tables)
}

/// `[motions.rotor]`, solved, of the inertia `inertia`, with the lines `more`, and the constant torque `q`.
fn rotor(inertia: f64, more: &str, q: f64) -> String {
    format!(
        "\n[motions.rotor]\nregion = \"rotor\"\nkind = \"solved\"\naxis = [0.0, 0.0, 1.0]\ninertia = {inertia:?}\n{more}\n\
         [connectors.drive]\ntype = \"constant\"\na = \"rotor.rotation\"\nvalue = {q:?}\n"
    )
}

const MOTION: &str = "motion = \"rotor\"";

/// The cases whose bits the item keeps: B1 a turning wall and no motion, B2 a solved motion and no turning wall, B3 a
/// solved motion beside a turning wall it is not assigned.
fn base_cases() -> [(&'static str, String); 3] {
    [
        (
            "B1",
            case(
                "angular_velocity = 1.0",
                "rotating",
                (1.0, 0.0),
                &turning(1.0),
                TURNING,
                "",
            ),
        ),
        ("B2", case(MOTION, "rotating", (0.0, 0.0), REST, "", &rotor(1.0, "", C))),
        (
            "B3",
            case(
                MOTION,
                "rotating",
                (0.0, 0.0),
                &turning(0.5),
                TURNING,
                &rotor(1.0, "", C),
            ),
        ),
    ]
}

fn sim(text: &str) -> Simulation {
    let c = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    Simulation::new(&c).unwrap_or_else(|e| panic!("{e:?}"))
}

fn step(s: &mut Simulation) {
    s.step();
    assert!(s.failure().is_none(), "{:?}", s.failure());
}

/// FNV-1a 64 of `u`, `p`, the face flux and the mesh points.
fn hash(sim: &Simulation) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    let s = sim.pimple_solver().unwrap();
    let (u, x) = (s.u.values.iter().flatten(), s.geom.mesh.points().iter().flatten());
    for v in u.chain(&s.p.values).chain(&s.phi).chain(x) {
        for b in v.to_bits().to_le_bytes() {
            h = (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3);
        }
    }
    h
}

/// The line (from 1) of the first line of `text` that starts with `key`.
fn line_of(text: &str, key: &str) -> usize {
    1 + text.lines().position(|l| l.starts_with(key)).unwrap()
}

/// B1 to B3 after 30 steps against the hashes recorded at 9a7278cef, before any code of F-1224.
#[test]
fn b_bits_of_the_cases_the_item_leaves_alone() {
    let want = [0x4bfa_2b7c_f5b0_4085u64, 0xb72f_0291_49ed_49bb, 0x545d_ed7e_6b95_e044];
    let mut ok = true;
    for ((name, text), w) in base_cases().iter().zip(want) {
        let mut s = sim(text);
        (0..30).for_each(|_| step(&mut s));
        let h = hash(&s);
        println!("{name}: {h:#018x} (base {w:#018x})");
        ok &= h == w;
    }
    assert!(ok);
}

/// `I_f = rho pi L (R2^4 - R1^4) / 2`, the rigid inertia of the fluid.
const I_FLUID: f64 = PI * 0.1 * 15.0 / 2.0;
const DT: f64 = 0.005;
const EXACT: f64 = 1e-12;
const NET: f64 = 1e-10;
const BOTH: &str = "force_patches = [\"inner\", \"outer\"]\n";
const OUTER: &str = "force_patches = [\"outer\"]\n";

/// The damper `b` from the shaft to ground.
fn damper(b: f64) -> String {
    format!("\n[connectors.load]\ntype = \"damper\"\na = \"rotor.rotation\"\ndamping = {b:?}\n")
}

/// A rotor of inertia 1 from rest with the outer wall a turning wall: `more` its `force_patches`, `q` the torque, `b` the
/// damper (0: none).
fn shaft_case(walls: &str, more: &str, q: f64, b: f64) -> String {
    let load = if b == 0.0 { String::new() } else { damper(b) };
    let tables = format!("{}{load}", rotor(1.0, more, q));
    case(MOTION, walls, (0.0, 0.0), &turning(0.0), TURNING, &tables)
}

/// The velocity of every face of `patch`, and the tangential part of `a x x_f` on it.
fn wall(sim: &Simulation, patch: &str) -> Vec<(Vec3, Vec3)> {
    let s = sim.pimple_solver().unwrap();
    let (m, ub) = (&s.geom.mesh, s.u.boundary_values(&s.geom));
    m.patch(patch)
        .unwrap()
        .faces()
        .map(|f| {
            let n = vec3::unit(m.face_area_vectors()[f]);
            let t = vec3::cross(AXIS, m.face_centres()[f]);
            (ub[f - s.geom.n_internal], vec3::sub(t, vec3::scale(n, vec3::dot(t, n))))
        })
        .collect()
}

/// The speed the faces of `patch` turn at (their mean).
fn speed(sim: &Simulation, patch: &str) -> f64 {
    let w = wall(sim, patch);
    w.iter()
        .map(|(u, t)| vec3::dot(*u, *t) / vec3::dot(*t, *t))
        .sum::<f64>()
        / w.len() as f64
}

/// The fluid torque on `patches` about the axis.
fn torque(sim: &Simulation, patches: &[String]) -> f64 {
    let s = sim.pimple_solver().unwrap();
    patch_force_moment(&s.geom, &s.u, &s.p, 1.0, 1.0, patches, [0.0; 3])
        .unwrap()
        .1[2]
}

fn last(sim: &Simulation, name: &str) -> f64 {
    *sim.monitors.get(name).unwrap().y.last().unwrap()
}

/// One RK4 step of `Omega' = q + t - b Omega` (inertia 1).
fn rk4(w: f64, q: f64, b: f64, t: f64) -> f64 {
    let f = |w: f64| q + t - b * w;
    let k1 = f(w);
    let k2 = f(w + 0.5 * DT * k1);
    let k3 = f(w + 0.5 * DT * k2);
    let k4 = f(w + DT * k3);
    w + DT / 6.0 * (k1 + 2.0 * k2 + 2.0 * k3 + k4)
}

/// `steps` steps of a shaft case whose load is on `on`; every step X1, X2 and G; the outer wall's speed after every step.
fn run(what: &str, walls: &str, more: &str, on: &[&str], (q, b): (f64, f64), steps: usize) -> Vec<f64> {
    let mut s = sim(&shaft_case(walls, more, q, b));
    let on: Vec<String> = on.iter().map(|p| p.to_string()).collect();
    let (mut w, mut x1, mut x2, mut net, mut gcl) = (vec![0.0], 0.0f64, 0.0f64, 0.0f64, 0.0f64);
    for _ in 0..steps {
        let next = rk4(w[w.len() - 1], q, b, torque(&s, &on));
        step(&mut s);
        let now = speed(&s, "outer");
        x1 = x1.max((now - next).abs());
        for p in &on {
            for (u, t) in wall(&s, p) {
                x2 = x2.max(vec3::norm(vec3::sub(u, vec3::scale(t, next))));
            }
        }
        let faces = s.sliding_interface_faces().unwrap();
        let area: f64 = faces.iter().map(|&f| s.geom.mesh.face_area(f)).sum();
        net = net.max(last(&s, "sliding_interface_flux").abs() / area);
        gcl = gcl.max(last(&s, "sliding_gcl"));
        w.push(now);
    }
    println!("X1 {what}: {x1:.3e} rad/s; X2 {what}: {x2:.3e} m/s (limits {EXACT:.0e})");
    println!("G {what}: net {net:.3e} ({NET:.0e}), GCL {gcl:.3e} ({EXACT:.0e})");
    assert!(x1 <= EXACT, "X1 {what}");
    assert!(x2 <= EXACT, "X2 {what}");
    assert!(net <= NET && gcl <= EXACT, "G {what}");
    w
}

/// The steps of a control, whose wall is not on the shaft; the speed is the monitor's angle over the last step.
fn control(text: &str, steps: usize) -> Vec<f64> {
    let mut s = sim(text);
    let mut angle = vec![0.0];
    for _ in 0..steps {
        step(&mut s);
        angle.push(last(&s, "sliding_angle"));
    }
    std::iter::once(0.0)
        .chain(angle.windows(2).map(|a| (a[1] - a[0]) / DT))
        .collect()
}

const SD: f64 = 1e-3;
const SA: f64 = 1.65e-2;
const SO: f64 = 5.7e-3;

/// SD's and SO's measure: the speed after the run against the balance speed 1.
fn steady(w: &[f64]) -> f64 {
    (w[w.len() - 1] - 1.0).abs()
}

/// SA's measure: the acceleration over the last 100 of 400 steps against `Q / (I + I_f)`.
fn acceleration(w: &[f64]) -> f64 {
    ((w[400] - w[300]) / (100.0 * DT) * (1.0 + I_FLUID) / C - 1.0).abs()
}

#[test]
fn sd_two_cylinders_turning_together_reach_the_balance_speed() {
    let w = run("SD", "rotating", BOTH, &["inner", "outer"], (10.0 * C, 10.0 * C), 500);
    println!("SD: |Omega b/Q - 1| = {:.3e} (limit {SD:.2e})", steady(&w));
    assert!(steady(&w) <= SD);
}

#[test]
fn sd_control_the_outer_wall_not_assigned() {
    let w = control(&shaft_case("rotating", "", 10.0 * C, 10.0 * C), 500);
    println!("SDc: {:.3e} (> {SD:.2e})", steady(&w));
    assert!(steady(&w) > SD);
}

#[test]
fn sa_two_cylinders_accelerate_the_fluid_with_them() {
    let w = run("SA", "rotating", BOTH, &["inner", "outer"], (C, 0.0), 400);
    println!("SA: |a (I + I_f)/Q - 1| = {:.3e} (limit {SA:.2e})", acceleration(&w));
    assert!(acceleration(&w) <= SA);
}

#[test]
fn sa_control_the_outer_wall_not_assigned() {
    let w = control(&shaft_case("rotating", "", C, 0.0), 400);
    println!("SAc: {:.3e} (> {SA:.2e})", acceleration(&w));
    assert!(acceleration(&w) > SA);
}

#[test]
fn so_the_outer_cylinder_alone_reaches_its_couette_balance() {
    let w = run("SO", "rest", OUTER, &["outer"], (5.0 * C, 4.0 * C), 600);
    println!("SO: |Omega (b + c)/Q - 1| = {:.3e} (limit {SO:.2e})", steady(&w));
    assert!(steady(&w) <= SO);
}

#[test]
fn so_control_the_outer_wall_not_assigned() {
    let w = control(
        &shaft_case("rest", "force_patches = [\"inner\"]\n", 5.0 * C, 4.0 * C),
        600,
    );
    println!("SOc: {:.3e} (> {SO:.2e})", steady(&w));
    assert!(steady(&w) > SO);
}

#[test]
fn in_a_shaft_that_starts_at_speed_keeps_it() {
    let more = format!("{BOTH}\n[motions.rotor.initial]\nangular_velocity = 1.0\n");
    let tables = rotor(1.0, &more, 0.0);
    let tables = &tables[..tables.find("[connectors.drive]").unwrap()];
    let mut s = sim(&case(MOTION, "rotating", (1.0, 0.0), &turning(0.0), TURNING, tables));
    let mut e = 0.0f64;
    for _ in 0..50 {
        step(&mut s);
        e = e.max((speed(&s, "outer") - 1.0).abs());
    }
    println!("IN: largest |Omega - 1| over 50 steps {e:.3e} (limit 1e-3)");
    assert!(e <= 1e-3);
}

/// ADR 1233's annulus pair, its mesh at angle 0.
fn pair() -> SlidingPair {
    let a = annulus_3d(144, 16, 1, 1.0, 1.5, 0.1, 0.0, Grading::Uniform).unwrap();
    let b = annulus_3d(120, 8, 1, 1.5, 2.0, 0.1, 0.0, Grading::Uniform).unwrap();
    let iface = SlidingInterface::cylindrical(a, "outer", b, "inner", [0.0; 3], AXIS, 1e-8).unwrap();
    let mut cur = iface.mesh_at(0.0).unwrap();
    let n = cur.n_rotor_cells();
    cur.mesh.add_cell_zone("rotor", (0..n).collect()).unwrap();
    SlidingPair::Annulus { iface, cur }
}

#[test]
fn x3_the_pressure_gradient_follows_the_speed_of_the_pose() {
    let pose = Pose {
        turn: Some(Turn {
            angle: 0.0035,
            speed: 0.7,
            acceleration: 0.0,
        }),
        map: RigidMap::AxisAngle {
            origin: [0.0; 3],
            axis: AXIS,
            angle: 0.0035,
            translation: [0.0; 3],
        },
    };
    let mut ok = true;
    for (what, omega2) in [("on the shaft", 0.49), ("constant 0.5", 0.25)] {
        let mut s = sim(&base_cases()[0].1);
        let join = SlidingJoin::new(pair(), vec!["inner".into()], false, 1.0, 1.0);
        let mut join = if omega2 == 0.49 {
            join.with_shaft_walls(vec!["outer".into()])
        } else {
            join.with_turning_walls(vec![("outer".into(), [0.0; 3], AXIS, 0.5)])
        };
        let data = join.step_data(s.pimple_solver_mut().unwrap(), &pose, DT).unwrap();
        let StepData::Sliding(st, dpdn) = data else {
            panic!("not the annulus step")
        };
        let m = &st.geom.mesh;
        let e = m
            .patch("outer")
            .unwrap()
            .faces()
            .map(|f| {
                let x = m.face_centres()[f];
                (dpdn[f - st.geom.n_internal] / (omega2 * x[0].hypot(x[1])) - 1.0).abs()
            })
            .fold(0.0, f64::max);
        println!("X3 {what}: {e:.3e} (limit {EXACT:.0e})");
        ok &= e <= EXACT;
    }
    assert!(ok);
}

#[test]
fn r_the_refusals_of_an_assigned_wall() {
    let good = shaft_case("rotating", BOTH, C, 0.0);
    assert!(Case::parse_toml(&good).is_ok(), "the text without a fault");
    let wall = turning(0.0);
    for (key, value) in [
        ("wall_rotation_rate", "0.5"),
        ("wall_rotation_axis", "[1.0, 0.0, 0.0]"),
        ("wall_rotation_origin", "[0.1, 0.0, 0.0]"),
    ] {
        let t = good.replace(&wall, &format!("{wall}\n{key} = {value}"));
        let e = Case::parse_toml(&t).err().unwrap_or_default();
        println!("R1 {key}: {e:?}");
        assert_eq!(e.len(), 1);
        assert_eq!(e[0].path, format!("boundaries.outer.{key}"));
        assert_eq!(e[0].line, Some(line_of(&t, key)));
    }
    let c = Case::parse_toml(&good.replace("[\"inner\", \"outer\"]", "[\"inner\", \"zmin\"]")).unwrap();
    let e = Simulation::new(&c).err().unwrap_or_default();
    println!("R2: {e:?}");
    assert!(e.len() == 1 && e[0].path == "motions.rotor.force_patches");
}
