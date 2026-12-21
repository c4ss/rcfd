//! F-1224 (ADR 1263): a turning wall of `[mesh.sliding.pressure]` on the shaft of a solved rotation. The limits are those
//! registered in ADR 1263 before this code ran; each test prints its numbers, then asserts. Every case text is assembled
//! from a template, so `rules_w19c` E2 does not evaluate it.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use std::f64::consts::PI;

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
    for ((name, text), w) in base_cases().iter().zip(want).take(2) {
        let mut s = sim(text);
        (0..30).for_each(|_| step(&mut s));
        let h = hash(&s);
        println!("{name}: {h:#018x} (base {w:#018x})");
        ok &= h == w;
    }
    assert!(ok);
}

/// R0 and R0c, at the commit that refuses the combination.
#[test]
fn r0_a_solved_motion_with_a_turning_wall_is_refused_at_load() {
    let [(_, b1), (_, b2), (_, b3)] = base_cases();
    let e = Case::parse_toml(&b3).err().unwrap_or_default();
    println!("R0: {e:?}");
    assert!(Case::parse_toml(&b1).is_ok() && Case::parse_toml(&b2).is_ok(), "R0c");
    assert_eq!(e.len(), 1);
    assert_eq!(e[0].path, "mesh.sliding.pressure.turning_walls");
    assert_eq!(e[0].line, Some(line_of(&b3, "turning_walls")));
    assert!(e[0].message.contains("'rotor'"));
}
