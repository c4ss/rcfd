//! F-1065 (ADR 1232): the sliding and dynamic-mesh cases give the bits they gave before the interface of ADR 0941 D3.
//! Checks B1, B2 (sliding annulus and sector, constant speed), B0c (its negative control), D1 to D6 (prescribed and six-DOF
//! dynamic mesh, loose and strong, and the compressible layered piston). Each hash was recorded by this file at ADR 1232's
//! registration commit, before any code of the interface; the limit is equality.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;

/// FNV-1a 64 over bytes.
fn fnv(h: &mut u64, bytes: &[u8]) {
    for b in bytes {
        *h ^= u64::from(*b);
        *h = h.wrapping_mul(0x100_0000_01b3);
    }
}

fn put(h: &mut u64, xs: impl IntoIterator<Item = f64>) {
    for x in xs {
        fnv(h, &x.to_bits().to_le_bytes());
    }
}

/// The hash of a run: every field the run has among the names below, the face flux, the mesh points and the body state.
fn hash(sim: &Simulation) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for name in ["ux", "uy", "uz", "p", "rho", "T", "e"] {
        if let Ok(v) = sim.field(name) {
            fnv(&mut h, name.as_bytes());
            put(&mut h, v);
        }
    }
    put(&mut h, sim.flux().iter().copied());
    put(&mut h, sim.geom.mesh.points().iter().flatten().copied());
    if let Some(b) = sim.dynamic_body() {
        fnv(&mut h, format!("{:?}", b.state).as_bytes());
    }
    h
}

fn run(text: &str, steps: usize) -> u64 {
    let c = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    let mut s = Simulation::new(&c).unwrap_or_else(|e| panic!("{e:?}"));
    for _ in 0..steps {
        s.step();
        assert!(s.failure().is_none(), "{:?}", s.failure());
    }
    hash(&s)
}

/// The rotor-stator pair of `sliding_sector_case_f711.rs` (`@GEN@`, `@SLIDING@` replaced), walls on both cylinders, a
/// vortical start.
const SLIDING: &str = r#"[mesh]
@GEN@
ny = 8
nz = 1
ny_right = 8
nz_right = 1
r_in = 1.0
r_interface = 1.5
r_out = 2.0
lz = 0.1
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

const ANNULUS: &str = "generator = \"annulus_3d_cylindrical_interface\"\nnx = 144\nnx_right = 120";
const SECTOR: &str =
    "generator = \"annulus_3d_sector_cylindrical_interface\"\nnx = 24\nnx_right = 20\nsector_angle = 60.0";

fn sliding(generator: &str, omega: f64, walls: &str) -> String {
    SLIDING.replace("@GEN@", generator).replace(
        "@SLIDING@",
        &format!("\n[mesh.sliding]\nangular_velocity = {omega:?}\nrotor_walls = \"{walls}\"\n"),
    )
}

/// The box of `dynamic_mesh.rs`.
const BOX: &str = r#"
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
"#;

/// The prescribed smoothed piston of `dynamic_mesh.rs`.
fn d1() -> String {
    format!(
        r#"{BOX}
[dynamic_mesh]
enabled = true
moving_patches = ["xmin"]
deformation = "smoothing"
displacement_expression_x = "1 [m/s^2] * t^2"
fixed_patches = ["xmax"]
"#
    )
}

/// A prescribed rigid motion with a rotation and a translation.
fn d2() -> String {
    format!(
        r#"{BOX}
[dynamic_mesh]
enabled = true
moving_patches = ["xmin"]
deformation = "rigid"
rotation_angle_expression = "0.2 * sin(2 * t / 1 [s])"
rotation_origin = [0.5, 0.1, 0.0]
displacement_expression_y = "0.05 [m/s] * t"
"#
    )
}

/// The six-DOF piston of `dynamic_mesh.rs` T4; `coupling` is added under it.
fn d3(coupling: &str) -> String {
    format!(
        r#"{BOX}
[dynamic_mesh]
enabled = true
motion = "six_dof"
moving_patches = ["xmin"]
fixed_patches = ["xmax"]
deformation = "smoothing"
[dynamic_mesh.six_dof]
mass = 0.2
inertia = [1.0, 1.0, 1.0]
translation_locked = [false, true, true]
gravity = true
{coupling}
"#
    )
    .replace("[physics]", "[physics]\ngravity = [5.0, 0.0, 0.0]")
}

/// A six-DOF body turning about z with a torsion spring, the mesh moved rigidly.
fn d4() -> String {
    format!(
        r#"{BOX}
[dynamic_mesh]
enabled = true
motion = "six_dof"
moving_patches = ["xmin"]
deformation = "rigid"
[dynamic_mesh.six_dof]
mass = 1.0
inertia = [1.0, 1.0, 0.5]
translation_locked = [true, true, true]
rotation = "about_axis"
axis = [0.0, 0.0, 1.0]
position = [0.5, 0.1, 0.0]
angular_velocity = [0.0, 0.0, 0.5]
torsion_stiffness = 2.0
torsion_damping = 0.1
"#
    )
}

/// The layered compressible piston of `tree_wiring_f259.rs` (`piston([20, 1, 1], 4.0, 4.0, "")`).
fn d6() -> String {
    r#"
[mesh]
generator = "box_3d"
nx = 20
ny = 1
nz = 1
lx = 1.0
ly = 0.1
lz = 0.1

[solver]
algorithm = "compressible"
end_time = 4.0

[compressible]
flux = "hllc"
reconstruction = "tvd_van_leer"
rk_order = 3
cfl = 0.4
gamma = 1.4
gas_constant = 1.0

[compressible.initial.left]
density = 1.0
pressure = 1.0
velocity = []

[dynamic_mesh]
enabled = true
deformation = "layering"
moving_patches = ["xmax"]
displacement_expression_x = "-0.3 [m] * (1 - cos(pi * t / 4.0 [s]))"
"#
    .to_string()
}

const STRONG: &str = "[dynamic_mesh.six_dof.coupling]\nscheme = \"strong\"\nadded_mass = 0.2\nat_cap = \"continue\"";

/// The hashes recorded at ADR 1232's registration commit (0da80210c and its amendment 1),
/// with the build of 58195c682 and no code of the interface.
const B1: u64 = 0xac3e_4fcc_6a66_bac8;
const B2: u64 = 0xf882_f987_4ae8_0b4f;
const D1: u64 = 0xbd4b_00b1_d1a1_072f;
const D2: u64 = 0x34ac_0ecb_2d10_4a47;
const D3: u64 = 0x2469_2310_1bc8_bc2b;
const D4: u64 = 0x35bf_92d0_5f34_8bbd;
const D5: u64 = 0x411d_8f27_7fbd_14d8;
const D6: u64 = 0xd935_be73_0ec9_6f01;

fn check(id: &str, got: u64, want: u64) {
    println!("{id}: hash {got:#018x} (recorded {want:#018x})");
    assert_eq!(got, want, "{id}: the run's bits changed");
}

#[test]
fn b1_annulus_constant_speed_keeps_its_bits() {
    check("B1", run(&sliding(ANNULUS, 1.0, "rotating"), 30), B1);
}

#[test]
fn b2_sector_constant_speed_keeps_its_bits() {
    check("B2", run(&sliding(SECTOR, 1.0, "rest"), 30), B2);
}

#[test]
fn b0c_one_ulp_of_speed_changes_the_hash() {
    let up = f64::from_bits(1.0f64.to_bits() + 1);
    let h = run(&sliding(ANNULUS, up, "rotating"), 30);
    println!("B0c: hash {h:#018x} against B1 {B1:#018x}");
    assert_ne!(h, B1, "B0c: the hash does not see one ulp of speed");
}

#[test]
fn d1_prescribed_smoothed_piston_keeps_its_bits() {
    check("D1", run(&d1(), 30), D1);
}

#[test]
fn d2_prescribed_rigid_rotation_and_translation_keep_their_bits() {
    check("D2", run(&d2(), 30), D2);
}

#[test]
fn d3_six_dof_loose_smoothed_keeps_its_bits() {
    check("D3", run(&d3(""), 30), D3);
}

#[test]
fn d4_six_dof_about_axis_rigid_keeps_its_bits() {
    check("D4", run(&d4(), 30), D4);
}

#[test]
fn d5_six_dof_strong_keeps_its_bits() {
    check("D5", run(&d3(STRONG), 20), D5);
}

#[test]
fn d6_compressible_layered_piston_keeps_its_bits() {
    check("D6", run(&d6(), 30), D6);
}
