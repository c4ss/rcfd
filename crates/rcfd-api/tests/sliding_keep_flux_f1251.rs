//! F-1251 (ADR 1292): `Simulation::set_sliding_keep_interface_flux`. Checks Z, ZL (a rotor at rest is the frozen join, with
//! k-omega SST and laminar), U1 to U4 and X0 (the checks of ADR 0637 and ADR 0646, and a rotor that stops and starts, with the
//! opt-in on), T and S2 (turning steps keep their bits), S (a solved rotor at rest), E (refusals), P and P2 (records). Limits
//! as registered in ADR 1292 before this code ran; each test prints its numbers and `met` or `MISSED` before its assertion.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::fsi::Relaxation;
use rcfd_fv::motion_coupling::RotationCoupling;
use rcfd_fv::pimple::PimpleSettings;

const BASE: &str = r#"[mesh]
@MESH@
ny = 8
ny_right = 8
nz = 1
nz_right = 1
r_in = 1.0
r_interface = 1.5
r_out = 2.0
lz = 0.1
@TABLES@
[physics]
nu = @NU@

[initial]
@INITIAL@

[boundaries.inner]
@WALL@

[boundaries.outer]
@WALL@

[boundaries.zmin]
@PLANES@

[boundaries.zmax]
@PLANES@

[solver]
@ALG@
convection = "central"
non_orthogonal_correctors = 6
momentum_rel_tol = 1e-13
pressure_rel_tol = 1e-13
pressure_abs_tol = 1e-16
momentum_max_iter = 5000
pressure_max_iter = 5000
dt = @DT@
end_time = 1000.0
"#;

const ANNULUS: &str = "generator = \"annulus_3d_cylindrical_interface\"\nnx = 144\nnx_right = 120";
const SECTOR: &str =
    "generator = \"annulus_3d_sector_cylindrical_interface\"\nnx = 24\nnx_right = 20\nsector_angle = 60.0";
const PISO: &str = "algorithm = \"piso\"";
/// `piso` for a frozen join with a turbulence model: the same discrete step (ADR 1273, Z).
const PIMPLE_1: &str = "algorithm = \"pimple\"\nn_outer = 1";
const PIMPLE_2: &str = "algorithm = \"pimple\"\nn_outer = 2";
const WALL: &str = "velocity = \"fixed\"";
const SYM: &str = "velocity = \"symmetry\"";
const ACROSS: &str = "velocity = \"fixed\"\nvelocity_value = [1.0, 0.5, 0.0]";
const AXIAL: &str = "velocity = \"fixed\"\nvelocity_value = [0.0, 0.0, 1.0]";
const STRAIN: &str = "velocity_expression_x = \"0.5 [1/s] * x\"\nvelocity_expression_y = \"-0.5 [1/s] * y\"";
/// NAc of ADR 0637: the stream function `(q - 1)(4 - q) x y / 24`, `q = x^2 + y^2`.
const PSI: &str = "velocity_expression_x = \"0.041666666666666664 [m/s] * (x / 1 [m]) * (2 * (y / 1 [m])^2 * (5 - 2 * ((x / 1 [m])^2 + (y / 1 [m])^2)) + ((x / 1 [m])^2 + (y / 1 [m])^2 - 1) * (4 - ((x / 1 [m])^2 + (y / 1 [m])^2)))\"\nvelocity_expression_y = \"-0.041666666666666664 [m/s] * (y / 1 [m]) * (2 * (x / 1 [m])^2 * (5 - 2 * ((x / 1 [m])^2 + (y / 1 [m])^2)) + ((x / 1 [m])^2 + (y / 1 [m])^2 - 1) * (4 - ((x / 1 [m])^2 + (y / 1 [m])^2)))\"";
/// `dt` of ADR 0637: the rotor pitch over 8.
const PITCH_8: f64 = 0.00545415391248228;
const DT: f64 = 0.005;

/// ADR 0646's FS field: the stream function `(1/12) (r^2 - 1)(4 - r^2) sin 6 theta`.
fn fs_field() -> String {
    let sub = |e: &str| {
        e.replace('R', "sqrt((x / 1 [m])^2 + (y / 1 [m])^2)")
            .replace('T', "atan2(y / 1 [m], x / 1 [m])")
    };
    let ux = "0.08333333333333333 [m/s] * (6 * (R^2 - 1) * (4 - R^2) / R * cos(6 * T) * cos(T) + 2 * R * (5 - 2 * R^2) * sin(6 * T) * sin(T))";
    let uy = "0.08333333333333333 [m/s] * (6 * (R^2 - 1) * (4 - R^2) / R * cos(6 * T) * sin(T) - 2 * R * (5 - 2 * R^2) * sin(6 * T) * cos(T))";
    format!(
        "velocity_expression_x = \"{}\"\nvelocity_expression_y = \"{}\"",
        sub(ux),
        sub(uy)
    )
}

/// One set-up; `tables` are `[mesh.sliding]`, `[motions]` and `[turbulence]`.
struct Setup {
    sector: bool,
    tables: String,
    nu: &'static str,
    initial: String,
    wall: &'static str,
    planes: &'static str,
    alg: &'static str,
    dt: f64,
}

impl Setup {
    fn text(&self) -> String {
        BASE.replace("@MESH@", if self.sector { SECTOR } else { ANNULUS })
            .replace("@TABLES@", &self.tables)
            .replace("@NU@", self.nu)
            .replace("@INITIAL@", &self.initial)
            .replace("@WALL@", self.wall)
            .replace("@PLANES@", self.planes)
            .replace("@ALG@", self.alg)
            .replace("@DT@", &format!("{:?}", self.dt))
    }

    fn with(mut self, tables: &str) -> Setup {
        self.tables = tables.to_string();
        self
    }
}

fn speed(omega: f64, walls: &str) -> String {
    format!("\n[mesh.sliding]\nangular_velocity = {omega:?}\nrotor_walls = \"{walls}\"\n")
}

fn moved(walls: &str, kind: &str) -> String {
    format!(
        "\n[mesh.sliding]\nmotion = \"rotor\"\nrotor_walls = \"{walls}\"\n\n[motions.rotor]\nregion = \"rotor\"\naxis = [0.0, 0.0, 1.0]\n{kind}\n"
    )
}

/// The rotor slows from 2 rad/s to rest at 0.2 s, rests to 0.4 s and is at 2 rad/s again at 0.6 s.
fn stop_and_start() -> String {
    moved(
        "rest",
        "kind = \"prescribed\"\nangle_expression = \"0.2 - 5 * max(0, 0.2 - t / 1 [s])^2 + 5 * max(0, t / 1 [s] - 0.4)^2\"",
    )
}

/// The vortical flow of ADR 1273 (FA, FS) with walls at rest.
fn flow(sector: bool, alg: &'static str) -> Setup {
    Setup {
        sector,
        tables: String::new(),
        nu: "1e-3",
        initial: if sector { fs_field() } else { STRAIN.to_string() },
        wall: WALL,
        planes: SYM,
        alg,
        dt: DT,
    }
}

/// NAc (annulus) and FS (sector) without their table.
fn vortex(sector: bool, dt: f64) -> Setup {
    Setup {
        nu: "0.01",
        initial: if sector { fs_field() } else { PSI.to_string() },
        dt,
        ..flow(sector, PISO)
    }
}

/// UTc, UTd (annulus) and US (sector) without their table.
fn uniform(sector: bool, dt: f64) -> Setup {
    let u = if sector { AXIAL } else { ACROSS };
    Setup {
        nu: if sector { "0.01" } else { "0.1" },
        initial: format!(
            "velocity = {}",
            if sector { "[0.0, 0.0, 1.0]" } else { "[1.0, 0.5, 0.0]" }
        ),
        wall: u,
        planes: u,
        dt,
        ..flow(sector, PISO)
    }
}

fn sim(s: &Setup) -> Simulation {
    let t = s.text();
    let c = Case::parse_toml(&t).unwrap_or_else(|e| panic!("{e:?}\n{t}"));
    Simulation::new(&c).unwrap_or_else(|e| panic!("{e:?}\n{t}"))
}

/// The run with the opt-in.
fn keeping(s: &Setup) -> Simulation {
    let mut s = sim(s);
    s.set_sliding_keep_interface_flux(true).unwrap();
    s
}

fn step(s: &mut Simulation) {
    s.step();
    assert!(s.failure().is_none(), "{:?}", s.failure());
}

fn last(s: &Simulation, name: &str) -> f64 {
    let m = s.monitors.get(name).unwrap_or_else(|| panic!("no monitor {name}"));
    *m.y.last().unwrap()
}

/// NaN counts as infinite.
fn worst(m: &mut f64, x: f64) {
    *m = if x.is_nan() { f64::INFINITY } else { m.max(x) };
}

fn met(id: &str, ok: bool, what: String) -> bool {
    println!("{id}: {what} -> {}", if ok { "met" } else { "MISSED" });
    ok
}

/// Largest difference over the largest value of `b`.
fn relative(a: &[f64], b: &[f64]) -> f64 {
    let (mut d, mut top) = (0.0, 0.0);
    for (x, y) in a.iter().zip(b) {
        worst(&mut d, (x - y).abs());
        worst(&mut top, y.abs());
    }
    d / top
}

/// Velocity (over the largest speed of `b`) and pressure apart.
fn apart(a: &Simulation, b: &Simulation) -> [f64; 2] {
    let (mut d, mut top) = (0.0, 0.0);
    for (x, y) in a.velocity().values.iter().zip(&b.velocity().values) {
        worst(&mut d, vec3::norm(vec3::sub(*x, *y)));
        worst(&mut top, vec3::norm(*y));
    }
    [d / top, relative(&a.field("p").unwrap(), &b.field("p").unwrap())]
}

/// The bits of velocity, pressure and flux.
fn bits(s: &Simulation) -> Vec<u64> {
    let u = s.velocity().values.iter().flatten().map(|x| x.to_bits());
    let p = s.field("p").unwrap();
    u.chain(p.iter().chain(s.flux()).map(|x| x.to_bits())).collect()
}

// ---------------------------------------------------------------- Z: a rotor at rest is the frozen join

fn sst(wall: &str) -> String {
    format!("\n[turbulence]\nmodel = \"k_omega_sst\"\nk_initial = 0.01\nomega_initial = 5.0\nwall_omega = \"{wall}\"\n")
}

/// Tight k and omega solves (ADR 1273 D9).
fn tight(mut s: Simulation) -> Simulation {
    let m = s.turbulence_model_mut().unwrap();
    m.set_option("linear_tolerance", "1e-14").unwrap();
    s
}

/// The rotor at 0 rad/s with the opt-in and the run without the table, 10 steps.
fn zero_speed(sector: bool, wall: &str, piso: bool, bdf2: bool) -> (Simulation, Simulation) {
    let (alg, frozen_alg) = if piso { (PISO, PIMPLE_1) } else { (PIMPLE_2, PIMPLE_2) };
    let table = speed(0.0, "rotating");
    let mut s = tight(keeping(&flow(sector, alg).with(&(table + &sst(wall)))));
    let mut f = tight(sim(&flow(sector, frozen_alg).with(&sst(wall))));
    if bdf2 {
        s.set_sliding_time_scheme(TimeScheme::Bdf2).unwrap();
        f.pimple_solver_mut().unwrap().settings.time_scheme = TimeScheme::Bdf2;
    }
    for _ in 0..10 {
        step(&mut s);
        step(&mut f);
    }
    (s, f)
}

fn differences(s: &Simulation, f: &Simulation) -> ([f64; 5], String) {
    let [u, p] = apart(s, f);
    let [k, omega, nut] = ["k", "omega", "nut"].map(|q| relative(&s.field(q).unwrap(), &f.field(q).unwrap()));
    let said = format!("u {u:.2e}, p {p:.2e}, k {k:.2e}, omega {omega:.2e}, nut {nut:.2e}");
    ([u, p, k, omega, nut], said)
}

#[test]
fn z_sst_at_rest_is_the_frozen_join() {
    let mut ok = true;
    for (id, sector, wall, piso) in [
        ("Z1", false, "automatic", false),
        ("Z2", false, "low_re", true),
        ("Z3", true, "automatic", true),
        ("Z4", true, "low_re", false),
    ] {
        let (s, f) = zero_speed(sector, wall, piso, false);
        let (d, said) = differences(&s, &f);
        ok &= met(id, d.iter().all(|x| *x <= 1e-12), format!("{said} (1e-12 each)"));
    }
    assert!(ok);
}

#[test]
fn zl_laminar_at_rest_is_the_frozen_join() {
    let mut ok = true;
    for (id, sector, alg) in [
        ("ZL1", false, PIMPLE_2),
        ("ZL2", false, PISO),
        ("ZL3", true, PISO),
        ("ZL4", true, PIMPLE_2),
    ] {
        let mut s = keeping(&flow(sector, alg).with(&speed(0.0, "rotating")));
        let mut f = sim(&flow(sector, alg));
        for _ in 0..10 {
            step(&mut s);
            step(&mut f);
        }
        let [u, p] = apart(&s, &f);
        ok &= met(
            id,
            u <= 1e-12 && p <= 1e-12,
            format!("u {u:.2e}, p {p:.2e} (1e-12 each)"),
        );
    }
    assert!(ok);
}

// ---------------------------------------------------------------- U: ADR 0637's and ADR 0646's checks with the opt-in on

/// U1 (for a uniform flow `u0`), U2 to U4 and X0 on every one of `steps` steps.
fn conserves(name: &str, setup: &Setup, steps: usize, u0: Option<Vec3>) -> bool {
    let mut s = keeping(setup);
    let (mut eu, mut ep, mut gcl, mut cont, mut net, mut deg) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    for _ in 0..steps {
        step(&mut s);
        let m = &s.geom.mesh;
        let faces = s.sliding_interface_faces().unwrap().iter().copied();
        let wraps = s.sliding_wrap_pairs().unwrap_or(&[]).iter().map(|w| w.0);
        let area: f64 = faces.chain(wraps).map(|f| m.face_area(f)).sum();
        let scale = u0.map_or(1.0, vec3::norm);
        worst(&mut net, last(&s, "sliding_interface_flux").abs() / (scale * area));
        worst(&mut gcl, last(&s, "sliding_gcl"));
        worst(&mut cont, last(&s, "continuity"));
        worst(&mut deg, last(&s, "sliding_non_orthogonality"));
        if let Some(u0) = u0 {
            let (p, v) = (s.field("p").unwrap(), m.cell_volumes());
            let mean = p.iter().zip(v).map(|(a, b)| a * b).sum::<f64>() / v.iter().sum::<f64>();
            p.iter().for_each(|x| worst(&mut ep, (x - mean).abs() / scale.powi(2)));
            for x in &s.velocity().values {
                worst(&mut eu, vec3::norm(vec3::sub(*x, u0)) / scale);
            }
        }
    }
    println!("{name}: {steps} steps");
    let mut ok = true;
    if u0.is_some() {
        ok &= met(
            "U1",
            eu <= 1e-10 && ep <= 1e-10,
            format!("{name}: velocity {eu:.2e}, pressure {ep:.2e} (1e-10)"),
        );
    }
    ok &= met("U2", gcl <= 1e-12, format!("{name}: GCL {gcl:.2e} (1e-12)"));
    ok &= met("U3", cont <= 1e-9, format!("{name}: continuity {cont:.2e} (1e-9)"));
    ok &= met("U4", net <= 1e-10, format!("{name}: interface flux {net:.2e} (1e-10)"));
    ok & met(
        "X0",
        deg <= 70.0,
        format!("{name}: non-orthogonality {deg:.2} deg (70)"),
    )
}

const U_ACROSS: Option<Vec3> = Some([1.0, 0.5, 0.0]);
const U_AXIAL: Option<Vec3> = Some([0.0, 0.0, 1.0]);

#[test]
fn u_the_checks_of_adr_0637_and_0646_with_the_opt_in() {
    let (on, rest) = (speed(1.0, "rotating"), speed(1.0, "rest"));
    let mut ok = conserves("UTc", &uniform(false, PITCH_8).with(&on), 40, U_ACROSS);
    ok &= conserves("UTd", &uniform(false, DT).with(&on), 40, U_ACROSS);
    ok &= conserves("NAc", &vortex(false, PITCH_8).with(&rest), 48, None);
    ok &= conserves("US", &uniform(true, DT).with(&on), 440, U_AXIAL);
    ok &= conserves("FS", &vortex(true, DT).with(&rest), 440, None);
    assert!(ok);
}

#[test]
fn u_a_rotor_that_stops_and_starts_with_the_opt_in() {
    let motion = stop_and_start();
    let mut ok = conserves("RU", &uniform(false, DT).with(&motion), 120, U_ACROSS);
    ok &= conserves("RS", &uniform(true, DT).with(&motion), 120, U_AXIAL);
    ok &= conserves("RA", &vortex(false, DT).with(&motion), 120, None);
    ok &= conserves("RF", &vortex(true, DT).with(&motion), 120, None);
    assert!(ok);
}

// ---------------------------------------------------------------- T, S: turning steps, a solved rotor

#[test]
fn t_a_turning_rotor_keeps_its_bits() {
    let mut ok = true;
    for (name, sector, dt, steps) in [("NAc", false, PITCH_8, 48), ("FS", true, DT, 220)] {
        let setup = vortex(sector, dt).with(&speed(1.0, "rest"));
        let (mut a, mut b) = (keeping(&setup), sim(&setup));
        let mut same = 0;
        for _ in 0..steps {
            step(&mut a);
            step(&mut b);
            same += usize::from(bits(&a) == bits(&b));
        }
        ok &= met(
            "T",
            same == steps,
            format!("{name}: {same} of {steps} steps with equal bits"),
        );
    }
    assert!(ok);
}

fn coupled(s: &mut Simulation, relaxation: Relaxation, torque_scale: f64) {
    let c = RotationCoupling {
        relaxation,
        tolerance: 1e-10,
        torque_scale,
        max_iterations: 20,
    };
    s.set_rotation_coupling(Some(c)).unwrap();
}

/// S with the torque scale of the coupling [N m].
fn solved_at_rest(torque_scale: f64) -> bool {
    let mut ok = true;
    for (id, sector, alg) in [("ZL1", false, PIMPLE_2), ("ZL3", true, PISO)] {
        let mut s = keeping(&flow(sector, alg).with(&moved("rotating", "kind = \"solved\"\ninertia = 1e200")));
        coupled(&mut s, Relaxation::Fixed(1.0), torque_scale);
        let mut f = sim(&flow(sector, alg));
        for _ in 0..10 {
            step(&mut s);
            step(&mut f);
        }
        let least = *s.motion_histories()[0].coupling_iterations[1..].iter().min().unwrap();
        let [u, p] = apart(&s, &f);
        ok &= met(
            "S",
            u <= 1e-12 && p <= 1e-12 && least >= 2,
            format!("{id}: u {u:.2e}, p {p:.2e} (1e-12 each), at least {least} iterations (2)"),
        );
    }
    ok
}

/// S of ADR 1292, the torque scale of amendment 1.
#[test]
fn s_a_solved_rotor_at_rest() {
    assert!(solved_at_rest(1e-20));
}

/// S as registered: on the annulus 1 iteration a step against 2, because the torque of the strain is zero by symmetry and the
/// first trial is within `1e-10 * 1e-3` N m (ADR 1292 amendment 1).
#[test]
#[ignore = "known miss: S 1 iteration against 2, a set-up defect (ADR 1292 amendment 1)"]
fn s_a_solved_rotor_at_rest_known_miss() {
    assert!(solved_at_rest(1e-3));
}

#[test]
fn s2_a_solved_turning_rotor_keeps_its_bits() {
    let mut ok = true;
    let solved = moved(
        "rotating",
        "kind = \"solved\"\ninertia = 0.1\ninitial = { angular_velocity = 1.0 }",
    );
    for sector in [false, true] {
        let setup = flow(sector, PISO).with(&solved);
        let (mut a, mut b) = (keeping(&setup), sim(&setup));
        let mut same = 0;
        for s in [&mut a, &mut b] {
            coupled(s, Relaxation::Aitken { initial: 0.5, max: 2.0 }, 1e-3);
        }
        for _ in 0..5 {
            step(&mut a);
            step(&mut b);
            same += usize::from(bits(&a) == bits(&b));
        }
        let turned = last(&a, "sliding_angle");
        ok &= met(
            "S2",
            same == 5 && turned > 0.0,
            format!("sector {sector}: {same} of 5 steps with equal bits, turned {turned:.3e} rad"),
        );
    }
    assert!(ok);
}

// ---------------------------------------------------------------- E: refusals

/// The planar slider of ADR 1035.
const PLANAR: &str = r#"[mesh]
generator = "box_2d"
nx = 20
ny = 16
lx = 1.0
ly = 1.0
periodic_x = true

[mesh.sliding]

[mesh.sliding.planar]
slide_velocity = 1.0
stator_nx = 16

[physics]
nu = 0.1

[boundaries.ymin]
velocity = "fixed"

[boundaries.ymax]
velocity = "fixed"

[solver]
algorithm = "piso"
dt = 0.00493
end_time = 10.0
"#;

type Change = fn(&mut PimpleSettings);

#[test]
fn e_what_is_not_supported_is_refused_by_name() {
    let planar = Simulation::new(&Case::parse_toml(PLANAR).unwrap()).unwrap();
    for (mut s, name) in [
        (planar, "planar slider"),
        (sim(&flow(false, PISO)), "no [mesh.sliding]"),
    ] {
        let e = s.set_sliding_keep_interface_flux(true).unwrap_err();
        println!("E: {e}");
        assert!(e.contains(name));
    }
    let table = speed(0.0, "rotating");
    let changes: [(&str, Change); 3] = [
        ("rhie_chow_step_consistent", |s| s.rhie_chow_step_consistent = true),
        ("the fractional step", |s| s.fractional = Some(Default::default())),
        ("coupled_ddt_correction", |s| s.coupled_ddt_correction = true),
    ];
    for (name, change) in changes {
        let setup = flow(true, PISO).with(&table);
        // set before: the switch refuses it, and the run goes on without the opt-in
        let (mut a, mut b) = (sim(&setup), sim(&setup));
        change(&mut a.pimple_solver_mut().unwrap().settings);
        let e = a.set_sliding_keep_interface_flux(true).unwrap_err();
        println!("E: {e}");
        assert!(e.contains(name));
        a.pimple_solver_mut().unwrap().settings = b.pimple_solver().unwrap().settings.clone();
        step(&mut a);
        step(&mut b);
        step(&mut a);
        step(&mut b);
        assert_eq!(bits(&a), bits(&b), "E {name}: the refused switch changed the run");
        // set after: the step refuses it
        let mut c = keeping(&setup);
        change(&mut c.pimple_solver_mut().unwrap().settings);
        c.step();
        let e = format!("{:?}", c.failure().expect("E: the step ran"));
        assert!(e.contains(name), "{e}");
    }
}

// ---------------------------------------------------------------- P: records

/// The largest change of the pressure in the last step over the largest pressure before it.
fn change(now: &[f64], before: &[f64]) -> f64 {
    relative(now, before)
}

#[test]
fn p_the_pulse_at_a_start_from_rest_recorded() {
    for dt in [DT, DT / 2.0] {
        let setup = vortex(false, dt).with(&stop_and_start());
        let (mut a, mut b) = (keeping(&setup), sim(&setup));
        let (first, turning) = ((0.2 / dt).round() as usize + 1, (0.4 / dt).round() as usize + 1);
        for n in 1..=turning + 2 {
            let [pa, pb] = [&a, &b].map(|s| s.field("p").unwrap());
            step(&mut a);
            step(&mut b);
            let [ca, cb] = [(&a, pa), (&b, pb)].map(|(s, p)| change(&s.field("p").unwrap(), &p));
            let [u, p] = apart(&a, &b);
            let at = match n {
                _ if n + 1 == first => "last turning step",
                _ if n == first => "first step at rest",
                _ if n + 1 == turning => "last step at rest",
                _ if n == turning => "first step turning again",
                _ if n == turning + 1 => "second step turning again",
                _ if n == turning + 2 => "third step turning again",
                _ => continue,
            };
            println!(
                "P: dt {dt}, step {n}, {at}: with against without u {u:.2e}, p {p:.2e}; pressure change with {ca:.2e}, without {cb:.2e} (recorded)"
            );
            if n + 1 == first {
                assert_eq!(bits(&a), bits(&b));
            }
        }
    }
}

#[test]
fn p2_sst_with_bdf2_at_rest_recorded() {
    let (s, f) = zero_speed(false, "automatic", false, true);
    println!("P2: {} (recorded)", differences(&s, &f).1);
}
