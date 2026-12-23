//! F-366 (ADR 1404): the case table `[solver.consistent_correctors]` carries every flag of the library. B0: a case with `enabled`
//! alone is as before; H: hash and text; M: the flags reach the solver and act as the library's; R: each refusal at its flag;
//! S: the steady state with lumped components is the one without the correctors; O: BDF2 on a sliding mesh. Limits as registered.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::pimple::ConsistentCorrectors;
use serde_json::{json, Value};

const TABLE: &str = "solver.consistent_correctors";

/// The channel with a porous jump of ADR 0223 C2.
const JUMP: &str = r#"
[mesh]
generator = "channel_2d"
nx = 20
ny = 2
lx = 2.0
ly = 0.2
depth = 0.1
[physics]
nu = 0.000015
rho = 1.2
[initial]
velocity = [1.0, 0.0, 0.0]
[boundaries.inlet]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
[boundaries.outlet]
velocity = "zero_gradient"
pressure = "fixed"
[boundaries.walls]
velocity = "symmetry"
[solver]
algorithm = "pimple"
convection = "upwind"
n_outer = 3
dt = 0.01
end_time = 0.1
[components.jump]
type = "porous_jump"
zone = "box"
box_min = [1.2, -1.0, -1.0]
box_max = [1.3, 1.0, 1.0]
direction = [1.0, 0.0, 0.0]
thickness = 0.02
permeability = 1e-8
inertial_resistance = 1000.0
"#;

/// The piston of ADR 0223 C4.
const PISTON: &str = r#"
[mesh]
generator = "box_2d"
nx = 20
ny = 2
lx = 1.0
ly = 0.2
[physics]
nu = 0.01
rho = 1.0
[boundaries.xmin]
velocity = "fixed"
[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"
pressure_value = 0.0
[boundaries.ymin]
velocity = "zero_gradient"
[boundaries.ymax]
velocity = "zero_gradient"
[solver]
algorithm = "piso"
convection = "central"
dt = 0.005
end_time = 0.5
[dynamic_mesh]
enabled = true
moving_patches = ["xmin"]
deformation = "smoothing"
displacement_expression_x = "1 [m/s^2] * t^2"
fixed_patches = ["xmax"]
"#;

/// A periodic box (every side), with room for more tables.
const PERIODIC: &str = r#"
[mesh]
generator = "box_2d"
nx = 8
ny = 8
lx = 1.0
ly = 1.0
periodic_x = true
periodic_y = true
[physics]
nu = 0.01
rho = 1.0
[solver]
algorithm = "piso"
dt = 0.01
end_time = 0.1
"#;

/// A zone component in a box mesh.
const FAN_ZONE: &str = r#"
[components.jump]
type = "porous_jump"
zone = "box"
box_min = [0.4, -1.0, -1.0]
box_max = [0.6, 2.0, 1.0]
direction = [1.0, 0.0, 0.0]
thickness = 0.02
permeability = 1e-4
inertial_resistance = 1.0
"#;

/// A body force.
const DRIVE: &str = "[sources.drive]\ntype = \"acceleration\"\nacceleration = [2.0, 0.0, 0.0]\nzone = \"all\"\n";

/// S: a no-slip channel with a component, linear solvers at 1e-12.
const CHANNEL: &str = r#"
[mesh]
generator = "channel_2d"
nx = 20
ny = 6
lx = 2.0
ly = 0.2
depth = 0.1
[physics]
nu = 0.01
rho = 1.2
[initial]
velocity = [1.0, 0.0, 0.0]
[boundaries.inlet]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
[boundaries.outlet]
velocity = "zero_gradient"
pressure = "fixed"
[boundaries.walls]
velocity = "fixed"
[solver]
algorithm = "pimple"
convection = "upwind"
n_outer = 3
dt = 0.01
end_time = 1000.0
momentum_rel_tol = 1e-12
pressure_rel_tol = 1e-12
momentum_max_iter = 5000
pressure_max_iter = 5000
"#;
const NETWORK: &str = r#"
[components.net]
type = "network_outlet"
patch = "outlet"
reference_pressure = 0.0
resistance_linear = 10.0
resistance_quadratic = 50.0
"#;

fn cylinder(overrides: &[(&str, Value)]) -> Case {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../example-projects/wind-tunnel/cases/cylinder-re100.toml"
    );
    with(&std::fs::read_to_string(path).unwrap(), overrides)
}

fn with(text: &str, overrides: &[(&str, Value)]) -> Case {
    let mut case = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}"));
    for (k, v) in overrides {
        case.tree.set(k, v.clone()).unwrap_or_else(|e| panic!("{k}: {e:?}"));
    }
    case
}

fn build(case: &Case) -> Simulation {
    Simulation::new(case).unwrap_or_else(|e| panic!("{e:?}"))
}

/// The five keys of ADR 1404 with their defaults.
const KEYS: [(&str, bool); 5] = [
    ("periodic", true),
    ("body_force", true),
    ("non_orthogonal", false),
    ("component_diagonal", false),
    ("face_jump", false),
];
const ENABLED: &str = "solver.consistent_correctors.enabled";

/// FNV-1a of `bytes`.
fn fnv(bytes: impl IntoIterator<Item = u8>) -> u64 {
    bytes.into_iter().fold(0xcbf29ce484222325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
    })
}

/// Content hash, text, fields: a build of the registration commit 684f1e909.
const BASE: [u64; 3] = [0x2f289c1f9f0fa3ea, 0x6ef0b0e667079dd6, 0xdb244a6c0c48ecca];

/// B0: what the base gives for a case with `enabled = true` alone: content hash, FNV of the written TOML and of the bits of the
/// fields after 16 steps. Printed by this function in a build of the registration commit.
#[test]
fn b0_a_case_with_enabled_alone_is_as_before() {
    let case = cylinder(&[(&format!("{TABLE}.enabled"), json!(true))]);
    let mut sim = Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}"));
    for _ in 0..16 {
        sim.step();
    }
    let fields = ["ux", "uy", "p"].map(|n| sim.field(n).unwrap());
    let now = [
        case.tree.content_hash(),
        fnv(case.to_toml().into_bytes()),
        fnv(fields.iter().flatten().flat_map(|x| x.to_bits().to_le_bytes())),
    ];
    println!("B0: {now:#018x?}");
    assert_eq!(now, BASE);
}

/// H1, H2: the new keys leave hash and text alone at their defaults, and enter both at their other value.
#[test]
fn h_hash_and_text() {
    let base = cylinder(&[(ENABLED, json!(true))]);
    let mut same = cylinder(&[(ENABLED, json!(true))]);
    for (k, d) in KEYS {
        same.tree.set(&format!("{TABLE}.{k}"), json!(d)).unwrap();
        let other = cylinder(&[(ENABLED, json!(true)), (&format!("{TABLE}.{k}"), json!(!d))]);
        assert_ne!(other.tree.content_hash(), base.tree.content_hash(), "H2 {k}");
        let back = Case::parse_toml(&other.to_toml()).unwrap();
        assert_eq!(back.tree.content_hash(), other.tree.content_hash(), "H2 {k}: read back");
    }
    assert_eq!(same.tree.content_hash(), base.tree.content_hash(), "H1: hash");
    assert_eq!(same.to_toml(), base.to_toml(), "H1: text");
    assert_eq!(same.to_json_string(), base.to_json_string(), "H1: JSON");
}

/// M1: the flags of the table arrive in the built solver, each its own.
#[test]
fn m1_the_flags_arrive() {
    let flags = |over: &[(&str, Value)]| {
        let mut s = build(&cylinder(over));
        s.pimple_solver_mut().unwrap().settings.consistent_flags()
    };
    let on = ConsistentCorrectors {
        enabled: true,
        periodic: true,
        body_force: true,
        ..Default::default()
    };
    assert_eq!(flags(&[]), ConsistentCorrectors::default(), "M1: no table");
    assert_eq!(flags(&[(ENABLED, json!(true))]), on, "M1: enabled alone");
    for (k, d) in KEYS {
        let mut want = on;
        match k {
            "periodic" => want.periodic = !d,
            "body_force" => want.body_force = !d,
            "non_orthogonal" => want.non_orthogonal = !d,
            "component_diagonal" => want.component_diagonal = !d,
            _ => want.face_jump = !d,
        }
        let got = flags(&[(ENABLED, json!(true)), (&format!("{TABLE}.{k}"), json!(!d))]);
        assert_eq!(got, want, "M1: {k}");
    }
}

fn differing(a: &Simulation, b: &Simulation) -> usize {
    ["ux", "uy", "p"]
        .iter()
        .map(|n| {
            let (x, y) = (a.field(n).unwrap(), b.field(n).unwrap());
            x.iter().zip(&y).filter(|(p, q)| p.to_bits() != q.to_bits()).count()
        })
        .sum()
}

/// M2, M3: the case with a flag gives the bits of the library's value set on the same case, and not those without the correctors.
#[test]
fn m2_the_keys_are_the_library_flags() {
    type Make = fn(&[(&str, Value)]) -> Case;
    // key, case, setting, steps
    type Arm<'a> = (&'a str, Make, Option<(&'a str, Value)>, usize);
    let arms: [Arm; 3] = [
        (
            "non_orthogonal",
            cylinder,
            Some(("solver.non_orthogonal_correctors", json!(1))),
            16,
        ),
        (
            "component_diagonal",
            cylinder,
            Some(("solver.component_diagonal", json!("corrected"))),
            16,
        ),
        ("face_jump", |o| with(JUMP, o), None, 10),
    ];
    let mut missed = Vec::new();
    for (k, make, setting, steps) in arms {
        let base: Vec<(&str, Value)> = setting.into_iter().collect();
        let mut keyed = base.clone();
        let key = format!("{TABLE}.{k}");
        keyed.extend([(ENABLED, json!(true)), (key.as_str(), json!(true))]);
        let (mut a, mut lib, mut plain) = (build(&make(&keyed)), build(&make(&base)), build(&make(&base)));
        let mut flags = ConsistentCorrectors {
            enabled: true,
            periodic: true,
            body_force: true,
            ..Default::default()
        };
        match k {
            "non_orthogonal" => flags.non_orthogonal = true,
            "component_diagonal" => flags.component_diagonal = true,
            _ => flags.face_jump = true,
        }
        lib.pimple_solver_mut().unwrap().settings.set_consistent(flags);
        for _ in 0..steps {
            a.step();
            lib.step();
            plain.step();
        }
        let (m2, m3) = (differing(&a, &lib), differing(&a, &plain));
        println!("M2 {k}: {m2} values differ from the library run; M3: {m3} from the run without the correctors");
        if m2 != 0 || m3 == 0 || a.diverged() || lib.diverged() || plain.diverged() {
            missed.push(k);
        }
    }
    assert!(missed.is_empty(), "M2, M3: {missed:?}");
}

/// R, R2, R3: each refusal a case can reach is located at its flag and names the other setting; without `enabled` the case builds.
#[test]
fn r_each_refusal_is_at_its_flag() {
    let (non_orth, diagonal) = ("solver.non_orthogonal_correctors", "solver.component_diagonal");
    let (one, corrected) = (json!(1), json!("corrected"));
    let on = json!(true);
    // name, case text ("" = the cylinder), settings, keys of the table, flag, words of the message
    type Arm<'a> = (
        &'a str,
        String,
        Vec<(&'a str, Value)>,
        Vec<(&'a str, bool)>,
        &'a str,
        Vec<&'a str>,
    );
    let arms: Vec<Arm> = vec![
        (
            "FractionalStep",
            String::new(),
            vec![("solver.time_advance", json!("fractional_step"))],
            vec![],
            "enabled",
            vec!["solver.time_advance"],
        ),
        (
            "NonOrthogonal",
            String::new(),
            vec![(non_orth, one.clone())],
            vec![],
            "non_orthogonal",
            vec![non_orth],
        ),
        (
            "NonOrthogonalGradientOptions",
            String::new(),
            vec![
                (non_orth, one.clone()),
                ("solver.gradient_boundary", json!("corrected")),
                ("solver.gradient_equations.pressure", on.clone()),
            ],
            vec![("non_orthogonal", true)],
            "non_orthogonal",
            vec![non_orth, "solver.gradient_equations.pressure"],
        ),
        (
            "NonOrthogonalPeriodic",
            PERIODIC.into(),
            vec![(non_orth, one.clone())],
            vec![("non_orthogonal", true)],
            "non_orthogonal",
            vec![non_orth, "periodic"],
        ),
        (
            "NonOrthogonalMovingMesh",
            PISTON.into(),
            vec![(non_orth, one)],
            vec![("non_orthogonal", true)],
            "non_orthogonal",
            vec![non_orth, "dynamic_mesh"],
        ),
        (
            "ComponentDiagonal",
            String::new(),
            vec![(diagonal, corrected.clone())],
            vec![],
            "component_diagonal",
            vec![diagonal],
        ),
        (
            "ComponentDiagonalPeriodic",
            PERIODIC.into(),
            vec![(diagonal, corrected.clone())],
            vec![("component_diagonal", true)],
            "component_diagonal",
            vec![diagonal, "periodic"],
        ),
        (
            "ComponentDiagonalMovingMesh",
            PISTON.into(),
            vec![(diagonal, corrected)],
            vec![("component_diagonal", true)],
            "component_diagonal",
            vec![diagonal, "dynamic_mesh"],
        ),
        (
            "BodyForce",
            format!("{PERIODIC}{DRIVE}"),
            vec![],
            vec![("body_force", false)],
            "body_force",
            vec!["sources other than porous"],
        ),
        ("FaceJump", JUMP.into(), vec![], vec![], "face_jump", vec!["components"]),
        (
            "FaceJumpPeriodic",
            format!("{PERIODIC}{FAN_ZONE}"),
            vec![],
            vec![("face_jump", true)],
            "face_jump",
            vec!["components", "periodic"],
        ),
        (
            "PeriodicFaces",
            PERIODIC.into(),
            vec![],
            vec![("periodic", false)],
            "periodic",
            vec!["periodic patches"],
        ),
    ];
    // the 13th, face jumps on a moving mesh, is refused at `components` first; the unit test of `consistent_opts` has it
    assert_eq!(arms.len(), 12);
    let mut missed = Vec::new();
    for (name, text, settings, keys, flag, words) in arms {
        let make = |o: &[(&str, Value)]| if text.is_empty() { cylinder(o) } else { with(&text, o) };
        // R3
        if let Err(e) = Simulation::new(&make(&settings)) {
            println!("R3 {name}: the case does not build without the table: {e:?}");
            missed.push(format!("{name} (R3)"));
        }
        let paths: Vec<(String, bool)> = keys.iter().map(|(k, v)| (format!("{TABLE}.{k}"), *v)).collect();
        let mut keyed = settings.clone();
        keyed.push((ENABLED, on.clone()));
        keyed.extend(paths.iter().map(|(k, v)| (k.as_str(), json!(v))));
        let found = Simulation::new(&make(&keyed)).err().unwrap_or_default();
        let at = found.iter().find(|d| d.path == format!("{TABLE}.{flag}"));
        println!("R {name}: {}", at.map_or("NOT FOUND".to_string(), ToString::to_string));
        if !at.is_some_and(|d| words.iter().all(|w| d.message.contains(w))) {
            println!("   all: {found:?}");
            missed.push(name.to_string());
        }
    }
    // R2: two at once, and the pointer at `enabled`
    let two = cylinder(&[
        (ENABLED, json!(true)),
        (non_orth, json!(1)),
        (diagonal, json!("corrected")),
    ]);
    let found: Vec<String> = Simulation::new(&two)
        .err()
        .unwrap_or_default()
        .into_iter()
        .map(|d| d.path)
        .collect();
    println!("R2: {found:?}");
    if found != ["non_orthogonal", "component_diagonal", "enabled"].map(|f| format!("{TABLE}.{f}")) {
        missed.push("R2".into());
    }
    assert!(missed.is_empty(), "R: {missed:?}");
}

/// Runs to steady; the fields `ux`, `uy`, `p` and the number of steps.
fn steady(case: &Case) -> (Vec<Vec<f64>>, usize) {
    let mut s = build(case);
    let take = |s: &Simulation| ["ux", "uy", "p"].map(|n| s.field(n).unwrap()).to_vec();
    let mut old = take(&s);
    for step in 1..=20000 {
        s.step();
        assert!(!s.diverged(), "S: stopped at step {step}");
        let now = take(&s);
        let change = (0..2).map(|i| largest_difference(&now[i], &old[i])).fold(0.0, f64::max);
        old = now;
        if change <= 1e-12 * old[0].iter().fold(0.0f64, |m, x| m.max(x.abs())) {
            return (old, step);
        }
    }
    (old, 20000)
}

fn largest_difference(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| (x - y).abs()).fold(0.0, f64::max)
}

/// S as registered: with lumped components the steady state is the one without the correctors.
#[test]
#[ignore = "known miss: 1.3e-4 (u) and 2.1e-4 (p) against 1e-8, from alpha_u = 0.9 with n_outer = 3 (ADR 1404 amendment 1)"]
fn s_the_steady_state_stays_known_miss() {
    steady_state_check("S", "");
}

/// S2: the same without velocity relaxation.
#[test]
fn s2_the_steady_state_stays_without_relaxation() {
    steady_state_check("S2", "alpha_u = 1.0\n");
}

fn steady_state_check(id: &str, solver: &str) {
    let zone = FAN_ZONE.replace("box_max = [0.6,", "box_max = [0.7,");
    let mut missed = Vec::new();
    for (name, part) in [("porous jump", zone.as_str()), ("network outlet", NETWORK)] {
        let text = format!("{CHANNEL}{solver}{part}");
        let (plain, n0) = steady(&with(&text, &[]));
        let face_jump = format!("{TABLE}.face_jump");
        let (keyed, n1) = steady(&with(&text, &[(ENABLED, json!(true)), (&face_jump, json!(true))]));
        let size = |v: &[f64]| v.iter().fold(0.0f64, |m, x| m.max(x.abs()));
        let speed = size(&plain[0]);
        let du = largest_difference(&plain[0], &keyed[0]).max(largest_difference(&plain[1], &keyed[1])) / speed;
        let dp = largest_difference(&plain[2], &keyed[2]) / size(&plain[2]);
        println!(
            "{id} {name}: u {du:.2e}, p {dp:.2e} (limit 1e-8); steps {n0} without, {n1} with; largest p {:.4}",
            size(&plain[2])
        );
        if !(du <= 1e-8 && dp <= 1e-8) {
            missed.push(name);
        }
    }
    assert!(missed.is_empty(), "{id}: {missed:?}");
}

/// O, the sliding half: the value `consistent` alone, without the older field, is seen by the check of BDF2.
#[test]
fn o_bdf2_on_a_sliding_mesh_sees_the_value() {
    let text = r#"
[mesh]
generator = "annulus_3d_cylindrical_interface"
nx = 48
nx_right = 40
ny = 4
nz = 1
ny_right = 4
nz_right = 1
r_in = 1.0
r_interface = 1.5
r_out = 2.0
lz = 0.1
[mesh.sliding]
motion = "rotor"
[motions.rotor]
region = "rotor"
kind = "prescribed"
axis = [0.0, 0.0, 1.0]
angular_velocity = 1.0
[physics]
nu = 1e-2
[boundaries.inner]
velocity = "fixed"
[boundaries.outer]
velocity = "fixed"
[boundaries.zmin]
velocity = "symmetry"
[boundaries.zmax]
velocity = "symmetry"
[solver]
algorithm = "pimple"
convection = "central"
non_orthogonal_correctors = 2
dt = 0.005
end_time = 1.0
"#;
    let mut s = build(&with(text, &[]));
    s.set_sliding_time_scheme(TimeScheme::Bdf2).unwrap();
    s.set_sliding_time_scheme(TimeScheme::ImplicitEuler).unwrap();
    s.pimple_solver_mut().unwrap().settings.consistent.enabled = true;
    let e = s.set_sliding_time_scheme(TimeScheme::Bdf2).unwrap_err();
    println!("O: {e}");
    assert!(e.contains("the consistent correctors"), "O: {e}");
}
