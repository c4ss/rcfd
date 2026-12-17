//! F-1066 (ADR 1233): a solved rotation (`rcfd_fv::motion_mesh::SolvedRotation` over F-1062's `DofSystem`) drives the
//! rotor zone of the sliding join with the fluid torque of the start of the step, on the annulus and the sector pair with
//! symmetry ends (ADR 0941 D10). Checks T0 (the torque of the prescribed Couette run), S1, S1h (free decay), S2, S2h
//! (constant torque), S3, S3h (table torque), H1, H2 (a heavy rotor equals the prescribed run), X1, X2 (the load of the
//! start of the step, the walls at the current speed), G (interface mass and GCL), P, R1, R2 and the controls S1c, S2c,
//! S3c, Hc. The limits are those registered in ADR 1233 before this code ran; each test prints every measured number and
//! then asserts.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_core::vec3;
use rcfd_fv::motion_mesh::{
    step_explicit, MeshTechnique, MotionSource, Prescribed, SlidingJoin, SlidingPair, SolvedRotation,
};
use rcfd_fv::pimple::PimpleSolver;
use rcfd_fv::region_dof::{
    Argument, ConnectorKind, ConnectorSpec, DofRef, DofSpec, DofSystem, ExtraConnectorSpec, ExtraKind, Extrapolation,
    MotionSpec,
};
use rcfd_fv::sixdof::Integrator;
use rcfd_mesh::gen::{annulus_3d, annulus_3d_sector, Grading};
use rcfd_mesh::sliding::SlidingInterface;
use rcfd_mesh::sliding_periodic::PeriodicSlidingInterface;
use std::f64::consts::PI;
use std::sync::OnceLock;

const DT: f64 = 0.005;
const NU: f64 = 1.0;
const LZ: f64 = 0.1;
/// `c = 4 pi mu L R1^2 R2^2 / (R2^2 - R1^2)` with `R1 = 1`, `R2 = 2`, `rho = 1` (ADR 0941 D10).
const C: f64 = 4.0 * PI * NU * LZ * 4.0 / 3.0;
/// The rigid inertia of the fluid, `rho pi L (R2^4 - R1^4) / 2`.
const I_FLUID: f64 = 2.356194490192345;
const AXIS: [f64; 3] = [0.0, 0.0, 1.0];

// The limits of ADR 1233.
const T0: f64 = 2.35e-2;
const S1: f64 = 2.15e-2;
const S1H: f64 = 9.7e-3;
const S2: f64 = 2.45e-2;
const S3: f64 = 1.28e-2;
const SH: f64 = 1e-3;
const H1: f64 = 3.56e-7;
const H2: f64 = 8.9e-7;
const X: f64 = 1e-12;
const NET: f64 = 1e-10;
const GCL: f64 = 1e-12;

/// The pairs of `motion_mesh_f1065.rs` with 16 radial cells in the rotor block; the tree builds the solver and never
/// steps.
const CASE: &str = r#"[mesh]
@GEN@
ny = 16
nz = 1
ny_right = 8
nz_right = 1
r_in = 1.0
r_interface = 1.5
r_out = 2.0
lz = 0.1

[mesh.sliding]
angular_velocity = 1.0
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
"#;

const ANNULUS: &str = "generator = \"annulus_3d_cylindrical_interface\"\nnx = 144\nnx_right = 120";
const SECTOR: &str =
    "generator = \"annulus_3d_sector_cylindrical_interface\"\nnx = 24\nnx_right = 20\nsector_angle = 60.0";

/// The Couette field of the inner wall at `omega`: `u = omega (-1/3 + (4/3)/r^2) (-y, x)`.
fn couette(omega: f64) -> String {
    let (a, b) = (-omega / 3.0, 4.0 * omega / 3.0);
    format!(
        "velocity_expression_x = \"-({a:?} [1/s] + {b:?} [m^2/s] / (x^2 + y^2)) * y\"\n\
         velocity_expression_y = \"({a:?} [1/s] + {b:?} [m^2/s] / (x^2 + y^2)) * x\""
    )
}

fn pair(sector: bool) -> SlidingPair {
    if sector {
        let angle = 60f64.to_radians();
        let a = annulus_3d_sector(24, 16, 1, 1.0, 1.5, LZ, angle, Grading::Uniform).unwrap();
        let b = annulus_3d_sector(20, 8, 1, 1.5, 2.0, LZ, angle, Grading::Uniform).unwrap();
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
        let a = annulus_3d(144, 16, 1, 1.0, 1.5, LZ, 0.0, Grading::Uniform).unwrap();
        let b = annulus_3d(120, 8, 1, 1.5, 2.0, LZ, 0.0, Grading::Uniform).unwrap();
        let iface = SlidingInterface::cylindrical(a, "outer", b, "inner", [0.0; 3], AXIS, 1e-8).unwrap();
        let mut cur = iface.mesh_at(0.0).unwrap();
        let n = cur.n_rotor_cells();
        cur.mesh.add_cell_zone("rotor", (0..n).collect()).unwrap();
        SlidingPair::Annulus { iface, cur }
    }
}

fn name(sector: bool) -> &'static str {
    if sector {
        "sector"
    } else {
        "annulus"
    }
}

/// The sectors of the whole rotor that the pair carries one of.
fn sectors(sector: bool) -> usize {
    if sector {
        6
    } else {
        1
    }
}

/// A run: the solver on the Couette field of `omega0` with the rotor walls at `omega0`, and the join.
struct Run {
    sim: Simulation,
    join: SlidingJoin,
    net: f64,
    gcl: f64,
}

impl Run {
    fn new(sector: bool, omega0: f64) -> Run {
        let text = CASE
            .replace("@GEN@", if sector { SECTOR } else { ANNULUS })
            .replace("@INITIAL@", &couette(omega0));
        let c = Case::parse_toml(&text).unwrap_or_else(|e| panic!("{e:?}"));
        let mut sim = Simulation::new(&c).unwrap_or_else(|e| panic!("{e:?}"));
        let join = SlidingJoin::new(pair(sector), vec!["inner".to_string()], false, 1.0, NU);
        join.set_wall_speed(sim.pimple_solver_mut().unwrap(), omega0).unwrap();
        Run {
            sim,
            join,
            net: 0.0,
            gcl: 0.0,
        }
    }

    fn solver(&mut self) -> &mut PimpleSolver {
        self.sim.pimple_solver_mut().unwrap()
    }

    /// The torque of the fluid on the join's walls about the axis.
    fn torque(&self) -> f64 {
        let s = self.sim.pimple_solver().unwrap();
        self.join.load(s, [0.0; 3]).unwrap().moment[2]
    }

    /// One explicit step; the net interface flux over (1 m/s times the interface area) and the GCL residual are kept (G).
    fn step(&mut self, src: &mut dyn MotionSource) -> Result<(), String> {
        let s = self.sim.pimple_solver_mut().unwrap();
        step_explicit(src, &mut self.join, s, DT)?;
        let m = &s.geom.mesh;
        let wraps = self.join.wrap_pairs().unwrap_or(&[]);
        let faces = self.join.interface_faces();
        let flux: f64 =
            faces.iter().map(|&f| s.phi[f]).sum::<f64>() + wraps.iter().map(|&(a, _)| s.phi[a]).sum::<f64>();
        let area: f64 = faces
            .iter()
            .map(|&f| m.face_area(f))
            .chain(wraps.iter().map(|&(a, _)| m.face_area(a)))
            .sum();
        let net = flux.abs() / area;
        let gcl = self.join.record().unwrap().gcl;
        self.net = if net.is_nan() { f64::INFINITY } else { self.net.max(net) };
        self.gcl = if gcl.is_nan() { f64::INFINITY } else { self.gcl.max(gcl) };
        Ok(())
    }

    fn assert_g(&self, what: &str) {
        println!(
            "G {what}: net {:.3e}, GCL {:.3e} (limits {NET:.0e}, {GCL:.0e})",
            self.net, self.gcl
        );
        assert!(self.net <= NET && self.gcl <= GCL, "G {what}");
    }
}

/// What drives the rotor beside the fluid.
enum Drive {
    Free,
    Constant(f64),
    Table(Vec<[f64; 2]>),
}

/// The rotor `rotor.spin` about +z with the inertia `inertia` at the speed `omega0`.
fn rotor(inertia: f64, omega0: f64, drive: Drive) -> DofSystem {
    let motions = vec![MotionSpec {
        name: "rotor".into(),
        region: Some("rotor".into()),
        dofs: vec![DofSpec::rotation("spin", AXIS, [0.0; 3], inertia).starting(0.0, omega0)],
    }];
    let a = DofRef::new("rotor", "spin");
    match drive {
        Drive::Free => DofSystem::new(motions, vec![]),
        Drive::Constant(value) => DofSystem::new(
            motions,
            vec![ConnectorSpec {
                name: "drive".into(),
                kind: ConnectorKind::ConstantLoad { value },
                a,
                b: None,
            }],
        ),
        Drive::Table(points) => DofSystem::with_connectors(
            motions,
            vec![],
            vec![ExtraConnectorSpec {
                name: "drive".into(),
                kind: ExtraKind::Table {
                    against: Argument::Speed,
                    points,
                    extrapolation: Extrapolation::Refuse,
                },
                a,
                b: None,
            }],
            false,
        ),
    }
    .unwrap()
}

fn source(sector: bool, system: DofSystem) -> SolvedRotation {
    SolvedRotation::new(system, "rotor", "spin", Integrator::Rk4, sectors(sector)).unwrap()
}

/// T0's `c_h` of a pair: the mean of `-sectors T_z / Omega` over the last 100 of 200 prescribed steps at `Omega = 1`.
fn c_h(sector: bool) -> f64 {
    static CH: [OnceLock<f64>; 2] = [OnceLock::new(), OnceLock::new()];
    *CH[sector as usize].get_or_init(|| {
        let mut r = Run::new(sector, 1.0);
        let mut src = Prescribed::constant_speed([0.0; 3], AXIS, 1.0);
        let mut sum = 0.0;
        for n in 0..200 {
            r.step(&mut src)
                .unwrap_or_else(|e| panic!("T0 {} step {n}: {e}", name(sector)));
            if n >= 100 {
                sum -= sectors(sector) as f64 * r.torque();
            }
        }
        sum / 100.0
    })
}

fn t0(sector: bool) {
    let ch = c_h(sector);
    println!(
        "T0 {}: c_h = {ch:.9}, c = {C:.9}, c_h/c - 1 = {:.4e} (limit {T0:.2e})",
        name(sector),
        ch / C - 1.0
    );
    assert!((ch / C - 1.0).abs() <= T0, "T0 {}", name(sector));
}

/// S1's measures of a free rotor of inertia 20 over 1200 steps: against `exp(-c t/I)`, against `exp(-c_h t/I)`, and the
/// change of the speed in the first 50 steps (Hc).
fn decay(sector: bool, n_sectors: usize) -> (f64, f64, f64) {
    let (inertia, ch) = (20.0, c_h(sector));
    let mut r = Run::new(sector, 1.0);
    let mut src = SolvedRotation::new(
        rotor(inertia, 1.0, Drive::Free),
        "rotor",
        "spin",
        Integrator::Rk4,
        n_sectors,
    )
    .unwrap();
    let (mut worst, mut worst_h, mut first50) = (0f64, 0f64, 0f64);
    for n in 0..1200 {
        r.step(&mut src)
            .unwrap_or_else(|e| panic!("S1 {} step {n}: {e}", name(sector)));
        let (t, om) = (r.solver().time, src.system().rate(0));
        worst = worst.max((om / (-C * t / inertia).exp() - 1.0).abs());
        worst_h = worst_h.max((om / (-ch * t / inertia).exp() - 1.0).abs());
        if n < 50 {
            first50 = first50.max((om - 1.0).abs());
        }
    }
    println!(
        "S1 {} ({n_sectors} sectors): Omega(6) = {:.9}, closed form {:.9}; against c {worst:.4e} (limit {S1:.2e}), against c_h {worst_h:.4e} (limit {S1H:.1e}); first 50 steps {first50:.4e}",
        name(sector),
        src.system().rate(0),
        (-C * 6.0 / inertia).exp()
    );
    if n_sectors == sectors(sector) {
        r.assert_g(&format!("S1 {}", name(sector)));
    }
    (worst, worst_h, first50)
}

fn s1(sector: bool) {
    let (worst, worst_h, first50) = decay(sector, sectors(sector));
    assert!(worst <= S1, "S1 {}", name(sector));
    assert!(worst_h <= S1H, "S1h {}", name(sector));
    println!("Hc {}: {first50:.4e} (must be > {H1:.2e})", name(sector));
    assert!(first50 > H1, "Hc {}", name(sector));
}

/// S2 (`table` false: the constant torque `c`, 1150 steps, the control at step 286) or S3 (the table torque
/// `2c - c Omega`, 600 steps, the control at step 143) from rest with inertia 1; the balance speed is 1.
fn balance(sector: bool, table: bool) {
    let (what, steps, control, limit) = if table {
        ("S3", 600, 143, S3)
    } else {
        ("S2", 1150, 286, S2)
    };
    let (who, k, ch) = (name(sector), sectors(sector) as f64, c_h(sector));
    let drive = if table {
        Drive::Table(vec![[0.0, 2.0 * C], [4.0, -2.0 * C]])
    } else {
        Drive::Constant(C)
    };
    // Omega c / Q0 for S2, Omega (b + c) / a for S3, with the torque coefficient `c`
    let reach = |om: f64, c: f64| if table { om * (C + c) / (2.0 * C) } else { om * c / C };
    let mut r = Run::new(sector, 0.0);
    let mut src = source(sector, rotor(1.0, 0.0, drive));
    let (mut at_control, mut x1, mut x2) = (0.0, 0f64, 0f64);
    for n in 0..steps {
        let (t_n, om_n) = (r.torque(), src.system().rate(0));
        r.step(&mut src)
            .unwrap_or_else(|e| panic!("{what} {who} step {n}: {e}"));
        let om = src.system().rate(0);
        if !table {
            // X1: the load of the start of the step (Q0 = c, inertia 1); X2: the walls at the speed of the end of the step
            x1 = x1.max((om - (om_n + DT * (C + k * t_n))).abs());
            let s = r.sim.pimple_solver().unwrap();
            let (g, ub) = (&s.geom, s.u.boundary_values(&s.geom));
            for f in g.mesh.patch("inner").unwrap().faces() {
                let want = vec3::scale(vec3::cross(AXIS, g.mesh.face_centres()[f]), om);
                x2 = x2.max(vec3::norm(vec3::sub(ub[f - g.n_internal], want)));
            }
        }
        if n + 1 == control {
            at_control = (reach(om, C) - 1.0).abs();
        }
    }
    let om = src.system().rate(0);
    let (e, eh) = ((reach(om, C) - 1.0).abs(), (reach(om, ch) - 1.0).abs());
    println!(
        "{what} {who}: Omega_end = {om:.9}; against c {e:.4e} (limit {limit:.2e}), against c_h {eh:.4e} (limit {SH:.0e}); control at step {control}: {at_control:.4e} (must be > {limit:.2e})"
    );
    r.assert_g(&format!("{what} {who}"));
    assert!(e <= limit, "{what} {who}");
    assert!(eh <= SH, "{what}h {who}");
    assert!(at_control > limit, "{what}c {who}");
    if !table {
        println!("X1 {who}: {x1:.3e}; X2 {who}: {x2:.3e} (limits {X:.0e})");
        assert!(x1 <= X, "X1 {who}");
        assert!(x2 <= X, "X2 {who}");
        if sector {
            let image = r.join.image();
            println!("P: the sector's image at the end {image:?}");
            assert!(image.is_some_and(|i| i >= 1), "P");
        }
    }
}

/// H: a rotor of inertia `1e6 I_f` against the prescribed run from the same state, 50 steps.
fn heavy(sector: bool) {
    let who = name(sector);
    let (mut solved, mut prescribed) = (Run::new(sector, 1.0), Run::new(sector, 1.0));
    let mut src = source(sector, rotor(1e6 * I_FLUID, 1.0, Drive::Free));
    let mut pre = Prescribed::constant_speed([0.0; 3], AXIS, 1.0);
    let mut h1 = 0f64;
    for n in 0..50 {
        solved
            .step(&mut src)
            .unwrap_or_else(|e| panic!("H {who} step {n}: {e}"));
        prescribed
            .step(&mut pre)
            .unwrap_or_else(|e| panic!("H {who} prescribed step {n}: {e}"));
        h1 = h1.max((src.system().rate(0) - 1.0).abs());
    }
    let (a, b) = (
        solved.sim.pimple_solver().unwrap(),
        prescribed.sim.pimple_solver().unwrap(),
    );
    let diff = |x: &[[f64; 3]], y: &[[f64; 3]]| {
        assert_eq!(x.len(), y.len());
        x.iter()
            .zip(y)
            .map(|(p, q)| vec3::norm(vec3::sub(*p, *q)))
            .fold(0f64, |m, d| if d.is_nan() { f64::INFINITY } else { m.max(d) })
    };
    let du = diff(&a.u.values, &b.u.values);
    let dx = diff(a.geom.mesh.points(), b.geom.mesh.points());
    println!(
        "H {who}: H1 speed {h1:.4e} (limit {H1:.2e}); H2 velocity {du:.4e}, points {dx:.4e} m (limit {H2:.1e}); c T/I = {:.4e}",
        C * 0.25 / (1e6 * I_FLUID)
    );
    solved.assert_g(&format!("H {who}"));
    assert!(h1 <= H1, "H1 {who}");
    assert!(du <= H2 && dx <= H2, "H2 {who}");
}

#[test]
fn t0_prescribed_couette_torque_annulus() {
    t0(false);
}

#[test]
fn t0_prescribed_couette_torque_sector() {
    t0(true);
}

#[test]
fn s1_free_rotor_decays_annulus() {
    s1(false);
}

#[test]
fn s1_free_rotor_decays_sector() {
    s1(true);
}

#[test]
fn s2_constant_torque_reaches_its_balance_annulus() {
    balance(false, false);
}

#[test]
fn s2_constant_torque_reaches_its_balance_sector() {
    balance(true, false);
}

#[test]
fn s3_table_torque_reaches_its_balance_annulus() {
    balance(false, true);
}

#[test]
fn s3_table_torque_reaches_its_balance_sector() {
    balance(true, true);
}

#[test]
fn h_heavy_rotor_equals_the_prescribed_run_annulus() {
    heavy(false);
}

#[test]
fn h_heavy_rotor_equals_the_prescribed_run_sector() {
    heavy(true);
}

#[test]
fn s1c_the_load_of_one_sector_misses_the_decay() {
    let (worst, _, _) = decay(true, 1);
    println!("S1c: {worst:.4e} (must be > {S1:.2e})");
    assert!(worst > S1, "S1c: the measure does not see a sixth of the torque");
}

#[test]
fn r1_the_source_refuses_what_is_not_a_rotation() {
    let two = || {
        DofSystem::new(
            vec![MotionSpec {
                name: "rotor".into(),
                region: None,
                dofs: vec![
                    DofSpec::rotation("spin", AXIS, [0.0; 3], 1.0),
                    DofSpec::translation("lift", AXIS, 1.0),
                ],
            }],
            vec![],
        )
        .unwrap()
    };
    let refused = |motion: &str, dof: &str, n: usize| {
        let e = SolvedRotation::new(two(), motion, dof, Integrator::Rk4, n)
            .err()
            .unwrap_or_else(|| panic!("R1: {motion}.{dof} with {n} sectors is not refused"));
        println!("R1: {e}");
        assert!(
            e.contains(&format!("'{motion}'")) && e.contains(&format!("'{dof}'")),
            "R1: {e}"
        );
        e
    };
    refused("stator", "spin", 1);
    refused("rotor", "tilt", 1);
    assert!(refused("rotor", "lift", 1).contains("translation"));
    assert!(refused("rotor", "spin", 0).contains("sectors"));
    assert!(SolvedRotation::new(two(), "rotor", "spin", Integrator::Rk4, 1).is_ok());
}

#[test]
fn r2_a_table_left_with_refuse_stops_the_step() {
    let mut r = Run::new(true, 0.0);
    let mut src = source(
        true,
        rotor(1.0, 0.0, Drive::Table(vec![[0.0, 2.0 * C], [0.5, 1.5 * C]])),
    );
    let mut stopped = None;
    for n in 0..400 {
        let t = r.solver().time;
        if let Err(e) = r.step(&mut src) {
            assert_eq!(r.solver().time, t, "R2: the flow stepped");
            stopped = Some((n, e));
            break;
        }
    }
    let (n, e) = stopped.expect("R2: the table was never left");
    println!("R2: step {n} at Omega = {:.6}: {e}", src.system().rate(0));
    assert!(e.contains("'drive'"), "R2: {e}");
}
