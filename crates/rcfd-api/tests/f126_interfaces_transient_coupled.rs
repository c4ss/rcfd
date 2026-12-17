// ADR 1109: the record of this file (F-126).
//! F-126, ADR 1109: the frozen-rotor (MRF zone) and mixing-plane interfaces on the transient (piso, pimple) and coupled
//! solvers, opt-in through `sources.<n>.transient_coupled` and `mixing_plane.transient_coupled`. The checks and limits are
//! those registered in docs/adr/1109-f126-registration-frozen-rotor-and-mixing-plane-on-the-transient-and-coupled-solvers.md
//! before this file was written; each limit is repeated next to its assertion.
//!
//! R4 and R5 are the set-ups of ADR 0055 (tests/rotor_interface.rs); MPT is the MP7 set-up of ADR 0059
//! (tests/mixing_plane_run.rs) without the MRF source and with an open outlet.

use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::sim::Simulation;
use rcfd_fv::rotor_interface::{FrozenRotorInterface, RotorFrame};

const RI: f64 = 0.5;
const RO: f64 = 1.0;
const V_I: f64 = 0.5;

fn parse(t: &str) -> Case {
    Case::parse_toml(t).unwrap_or_else(|e| panic!("{e:?}\n{t}"))
}

fn sim_of(t: &str) -> Simulation {
    Simulation::new(&parse(t)).unwrap_or_else(|e| panic!("{e:?}\n{t}"))
}

fn run(t: &str, steps: usize) -> Simulation {
    let mut sim = sim_of(t);
    let n = sim.run(steps);
    println!(
        "  {n} steps, converged {}, stop {:?}, last {:?}",
        sim.is_converged(),
        sim.stop_reason(),
        sim.last()
    );
    assert!(sim.failure().is_none(), "{:?}", sim.failure());
    sim
}

/// The errors of a case: parse errors, else the semantic errors, else those of `Simulation::new`.
fn errors(t: &str) -> Vec<Diagnostic> {
    match Case::parse_toml(t) {
        Err(e) => e,
        Ok(c) => {
            let e = c.semantic_errors();
            if e.is_empty() {
                Simulation::new(&c).err().unwrap_or_default()
            } else {
                e
            }
        }
    }
}

fn has(errs: &[Diagnostic], path: &str, message: &str) -> bool {
    errs.iter().any(|d| d.path == path && d.message == message)
}

fn key(k: Option<bool>) -> String {
    k.map_or(String::new(), |v| format!("transient_coupled = {v}\n"))
}

fn mrf(omega: f64, z_max: f64, k: Option<bool>) -> String {
    format!(
        "[sources.rotor]\ntype = \"mrf\"\nrotation_axis = [0.0, 0.0, 1.0]\nangular_velocity = {omega:?}\nzone = \"box\"\nbox_min = [-2.0, -2.0, -1.0]\nbox_max = [2.0, 2.0, {z_max:?}]\n{}",
        key(k)
    )
}

const SIMPLEC: &str = "algorithm = \"simplec\"\nconvection = \"linear_upwind\"\nnon_orthogonal_correctors = 1\nmax_iterations = 4000\ntolerance_u = 1e-10\ntolerance_p = 1e-10\n";
const SIMPLEC_NO: &str = "algorithm = \"simplec\"\nconvection = \"linear_upwind\"\nmax_iterations = 4000\ntolerance_u = 1e-10\ntolerance_p = 1e-10\n";
const PISO_R4: &str = "algorithm = \"piso\"\nconvection = \"linear_upwind\"\nnon_orthogonal_correctors = 1\ntime_scheme = \"euler\"\nn_correctors = 2\ndt = 0.02\nend_time = 0.4\n";
const PIMPLE_R5: &str = "algorithm = \"pimple\"\nconvection = \"linear_upwind\"\nnon_orthogonal_correctors = 1\ntime_scheme = \"euler\"\nn_outer = 3\nn_correctors = 2\ndt = 0.05\nend_time = 5.0\n";
const PIMPLE_MPT: &str = "algorithm = \"pimple\"\nconvection = \"linear_upwind\"\nnon_orthogonal_correctors = 1\ntime_scheme = \"euler\"\nn_outer = 3\nn_correctors = 2\ndt = 0.05\nend_time = 20.0\n";

fn coupled(iterations: usize) -> String {
    format!(
        "algorithm = \"coupled\"\nconvection = \"linear_upwind\"\nmax_iterations = {iterations}\ntolerance_u = 1e-10\ntolerance_p = 1e-10\n"
    )
}

/// R4 of ADR 0055 from the exact state u = (0, 0, 1).
fn r4(solver: &str, k: Option<bool>) -> String {
    format!(
        r#"
[mesh]
generator = "annulus_3d_interface"
nx = 48
ny = 8
nz = 3
ny_right = 11
nz_right = 4
r_in = {RI}
r_out = {RO}
lz = 0.8
[physics]
nu = 0.1
rho = 1.0
[initial]
velocity_expression_z = "1 [m/s]"
[boundaries.inner]
velocity = "fixed"
velocity_value = [0.0, 0.0, 1.0]
[boundaries.outer]
velocity = "fixed"
velocity_value = [0.0, 0.0, 1.0]
[boundaries.zmin]
velocity = "fixed"
velocity_value = [0.0, 0.0, 1.0]
[boundaries.zmax]
velocity = "zero_gradient"
pressure = "fixed"
[solver]
{solver}{}
"#,
        mrf(5.0, 0.4, k)
    )
}

/// R5 of ADR 0055 (Taylor-Couette, inner wall at Omega_i = 1, lower block an MRF zone at `omega`).
fn r5(solver: &str, omega: f64, k: Option<bool>) -> String {
    format!(
        r#"
[mesh]
generator = "annulus_3d_interface"
nx = 48
ny = 16
nz = 2
ny_right = 11
nz_right = 3
r_in = {RI}
r_out = {RO}
lz = 0.4
[physics]
nu = 0.1
rho = 1.0
[boundaries.inner]
velocity = "fixed"
velocity_expression_x = "-1.0 [m/s] * y / 1 [m]"
velocity_expression_y = "1.0 [m/s] * x / 1 [m]"
[boundaries.outer]
velocity = "fixed"
velocity_value = [0.0, 0.0, 0.0]
[boundaries.zmin]
velocity = "zero_gradient"
pressure = "fixed"
[boundaries.zmax]
velocity = "zero_gradient"
pressure = "fixed"
[solver]
{solver}{}
"#,
        mrf(omega, 0.2, k)
    )
}

/// The small R5 case of ADR 0059 MP5.
fn r5_small(k: Option<bool>) -> String {
    format!(
        r#"
[mesh]
generator = "annulus_3d_interface"
nx = 24
ny = 6
nz = 2
ny_right = 8
nz_right = 3
r_in = 0.5
r_out = 1.0
lz = 0.4
[physics]
nu = 0.1
rho = 1.0
[boundaries.inner]
velocity = "fixed"
velocity_expression_x = "-1.0 [m/s] * y / 1 [m]"
velocity_expression_y = "1.0 [m/s] * x / 1 [m]"
[boundaries.outer]
velocity = "fixed"
velocity_value = [0.0, 0.0, 0.0]
[boundaries.zmin]
velocity = "zero_gradient"
pressure = "fixed"
[boundaries.zmax]
velocity = "zero_gradient"
pressure = "fixed"
[solver]
algorithm = "simplec"
convection = "linear_upwind"
non_orthogonal_correctors = 1
max_iterations = 60
{}
"#,
        mrf(0.5, 0.2, k)
    )
}

/// MPT: ADR 0059's MP7 set-up (distorted free-vortex inlet), no MRF source, open outlet.
fn mpt(solver: &str, k: Option<bool>) -> String {
    let swirl = |name: &str| {
        format!(
            "[boundaries.{name}]\nvelocity = \"fixed\"\nvelocity_expression_x = \"-0.4 [m/s] * y * 1 [m] / (x * x + y * y)\"\nvelocity_expression_y = \"0.4 [m/s] * x * 1 [m] / (x * x + y * y)\"\nvelocity_expression_z = \"1 [m/s]\"\n"
        )
    };
    format!(
        r#"
[mesh]
generator = "annulus_3d_stage"
nx = 48
ny = 8
nz = 4
nz_right = 6
r_in = {RI}
r_out = {RO}
lz = 0.8
[physics]
nu = 0.1
rho = 1.0
[initial]
velocity_expression_z = "1 [m/s]"
{inner}{outer}[boundaries.zmin]
velocity = "fixed"
velocity_expression_x = "-0.4 [m/s] * y * 1 [m] / (x * x + y * y)"
velocity_expression_y = "0.4 [m/s] * x * 1 [m] / (x * x + y * y)"
velocity_expression_z = "1 [m/s] * (1 + 0.3 * x / sqrt(x * x + y * y))"
[boundaries.plane_out]
velocity = "zero_gradient"
pressure = "fixed"
pressure_value = 0.0
[boundaries.plane_in]
velocity = "fixed"
velocity_value = [0.0, 0.0, 1.0]
[boundaries.zmax]
velocity = "zero_gradient"
pressure = "fixed"
[solver]
{solver}
[mixing_plane]
enabled = true
upstream_patch = "plane_out"
downstream_patch = "plane_in"
bands = 8
relax = 0.5
tolerance = 1e-9
{key}
"#,
        inner = swirl("inner"),
        outer = swirl("outer"),
        key = key(k),
    )
}

fn bits(sim: &Simulation) -> Vec<u64> {
    let mut v: Vec<u64> = ["ux", "uy", "uz", "p"]
        .iter()
        .flat_map(|n| sim.field(n).unwrap())
        .map(f64::to_bits)
        .collect();
    v.extend(sim.flux().iter().map(|x| x.to_bits()));
    v
}

/// K1: the five refusals of the base, word for word, for every case that does not ask for the new path.
#[test]
fn t1_refusals_kept_without_the_key() {
    let s1 = |alg: &str| {
        format!("\"mrf\" sources are available with the steady algorithms (simple, simplec) only, not with \"{alg}\"")
    };
    let s2 = |alg: &str| {
        format!("momentum sources are available with the algorithms simple, simplec, piso and pimple, not with \"{alg}\" (it has no momentum-source hook)")
    };
    let m1 = |alg: &str| {
        format!("the mixing plane is available with the steady simple and simplec algorithms, not \"{alg}\"")
    };
    let piso = PIMPLE_R5.replace("\"pimple\"", "\"piso\"");
    let coupled = coupled(100);
    let mut rows = 0;
    for k in [None, Some(false)] {
        for (solver, alg) in [(PIMPLE_R5, "pimple"), (piso.as_str(), "piso")] {
            let e = errors(&r5(solver, 1.0, k));
            assert!(has(&e, "sources.rotor.type", &s1(alg)), "S1 {alg} {k:?}: {e:?}");
            rows += 1;
        }
        let e = errors(&r5(&coupled, 1.0, k));
        assert!(has(&e, "sources.rotor.type", &s2("coupled")), "S2 {k:?}: {e:?}");
        rows += 1;
        for (solver, alg) in [
            (PIMPLE_MPT, "pimple"),
            (&*PIMPLE_MPT.replace("\"pimple\"", "\"piso\""), "piso"),
            (&*coupled, "coupled"),
        ] {
            let e = errors(&mpt(solver, k));
            assert!(has(&e, "mixing_plane.enabled", &m1(alg)), "M1 {alg} {k:?}: {e:?}");
            rows += 1;
        }
    }
    // the key on a source that is not mrf changes nothing: S2 stays on coupled
    let porous = format!(
        "{}[sources.pz]\ntype = \"porous\"\nzone = \"all\"\npermeability = 1.0\ntransient_coupled = true\n",
        r5(&coupled, 1.0, Some(true))
    );
    let e = errors(&porous);
    assert!(has(&e, "sources.pz.type", &s2("coupled")), "S2 porous: {e:?}");
    rows += 1;
    println!("K1: {rows} refusals equal to the base text (limit: all)");
}

/// K2: the keys are inert on the steady segregated path (bit for bit).
#[test]
fn t2_key_is_a_no_op_on_the_steady_path() {
    let mut a = sim_of(&r5_small(None));
    let mut b = sim_of(&r5_small(Some(true)));
    a.run(60);
    b.run(60);
    assert_eq!(bits(&a), bits(&b), "mrf key on simplec");
    let steady =
        "algorithm = \"simplec\"\nconvection = \"linear_upwind\"\nnon_orthogonal_correctors = 1\nmax_iterations = 60\n";
    let mut c = sim_of(&mpt(steady, None));
    let mut d = sim_of(&mpt(steady, Some(true)));
    c.run(60);
    d.run(60);
    assert_eq!(bits(&c), bits(&d), "mixing key on simplec");
    println!("K2: bits equal for both keys (limit: equal)");
}

/// K3: the fractional step stays refused with the keys.
#[test]
fn t9_fractional_step_refusals_with_the_key() {
    let s3 = "momentum sources are not available with solver.time_advance = \"fractional_step\" (no outer iteration to re-evaluate them in; use iterative)";
    let frac = format!("{PIMPLE_R5}time_advance = \"fractional_step\"\n");
    let e = errors(&r5(&frac, 1.0, Some(true)));
    assert!(has(&e, "sources.rotor.type", s3), "S3: {e:?}");
    let frac = format!("{PIMPLE_MPT}time_advance = \"fractional_step\"\n");
    let e = errors(&mpt(&frac, Some(true)));
    assert!(
        e.iter().any(|d| d.path == "mixing_plane.transient_coupled"),
        "mixing fractional: {e:?}"
    );
    println!("K3: S3 kept, the mixing plane refused on the fractional step (limit: as stated)");
}

/// The R4 measures: velocity deviation, pressure range, flux error, relative-frame flux difference.
fn r4_measures(sim: &Simulation) -> [f64; 4] {
    let (ux, uy, uz) = (
        sim.field("ux").unwrap(),
        sim.field("uy").unwrap(),
        sim.field("uz").unwrap(),
    );
    let dev = (0..ux.len())
        .map(|c| ux[c].abs().max(uy[c].abs()).max((uz[c] - 1.0).abs()))
        .fold(0.0, f64::max);
    let p = sim.field("p").unwrap();
    let range = p.iter().cloned().fold(f64::MIN, f64::max) - p.iter().cloned().fold(f64::MAX, f64::min);
    let m = &sim.geom.mesh;
    let phi = sim.flux();
    let sum = |n: &str| m.patch(n).unwrap().faces().map(|f| phi[f]).sum::<f64>();
    let (m_in, m_out) = (sum("zmin"), sum("zmax"));
    let cc = m.cell_centres();
    let a: Vec<bool> = cc.iter().map(|c| c[2] < 0.4).collect();
    let b: Vec<bool> = a.iter().map(|x| !x).collect();
    let z = [0.0, 0.0, 1.0];
    let fri = FrozenRotorInterface::new(
        &sim.geom,
        &a,
        &b,
        RotorFrame::new([0.0; 3], z, 5.0).unwrap(),
        RotorFrame::new([0.0; 3], z, 0.0).unwrap(),
    )
    .unwrap();
    let abs = fri.closure(phi);
    let rel = fri.closure_relative_a(&sim.geom, phi);
    let flux_err = ((m_in + m_out).abs() / m_in.abs()).max((abs.net - m_in.abs()).abs() / m_in.abs());
    let frame_err = (rel.net - abs.net).abs() / abs.net.abs();
    [dev, range, flux_err, frame_err]
}

fn check_r4(name: &str, sim: &Simulation) {
    let [dev, range, flux_err, frame_err] = r4_measures(sim);
    println!(
        "{name}: max |u - (0,0,1)| {dev:.3e} (1e-6), pressure range {range:.3e} (1e-6), flux error {flux_err:.3e} (1e-9), relative-frame flux difference {frame_err:.3e} (1e-12)"
    );
    assert!(dev <= 1e-6, "{name} velocity {dev:e}");
    assert!(range <= 1e-6, "{name} pressure {range:e}");
    assert!(flux_err <= 1e-9, "{name} flux {flux_err:e}");
    assert!(frame_err <= 1e-12, "{name} frame {frame_err:e}");
}

/// T3: R4 on piso holds the exact state.
#[test]
fn t3_piso_frozen_rotor_holds_uniform_axial_flow() {
    let sim = run(&r4(PISO_R4, Some(true)), 1000);
    assert!(sim.time() >= 0.4 - 1e-9, "end time {}", sim.time());
    check_r4("T3", &sim);
}

/// T5: R4 on coupled holds the exact state.
#[test]
fn t5_coupled_frozen_rotor_holds_uniform_axial_flow() {
    let sim = run(&r4(&coupled(300), Some(true)), 300);
    check_r4("T5", &sim);
}

/// Polar velocity (u_theta, u_r, u_z, r) of every cell.
fn polar(sim: &Simulation) -> Vec<(f64, f64, f64, f64)> {
    let cc = sim.geom.mesh.cell_centres();
    let (ux, uy, uz) = (
        sim.field("ux").unwrap(),
        sim.field("uy").unwrap(),
        sim.field("uz").unwrap(),
    );
    (0..cc.len())
        .map(|c| {
            let (x, y) = (cc[c][0], cc[c][1]);
            let r = x.hypot(y);
            ((-y * ux[c] + x * uy[c]) / r, (x * ux[c] + y * uy[c]) / r, uz[c], r)
        })
        .collect()
}

fn tc_analytic(r: f64) -> f64 {
    let d = RO * RO - RI * RI;
    -RI * RI / d * r + RI * RI * RO * RO / d / r
}

fn analytic_error(f: &[(f64, f64, f64, f64)]) -> f64 {
    f.iter()
        .map(|&(ut, _, _, r)| (ut - tc_analytic(r)).abs())
        .fold(0.0, f64::max)
}

fn max_diff(a: &[(f64, f64, f64, f64)], b: &[(f64, f64, f64, f64)]) -> f64 {
    a.iter()
        .zip(b)
        .map(|(a, b)| (a.0 - b.0).abs().max((a.1 - b.1).abs()).max((a.2 - b.2).abs()))
        .fold(0.0, f64::max)
}

/// T4 and T6: (a) analytic within 2e-2 V_i, (b) Omega 1 and 0 within 1e-2 V_i, (c) Omega 1 within 1e-3 V_i of SIMPLEC.
/// ADR 1109 amendment 2: (a) and (b) are the live checks; (c) is kept as an ignored known-miss record.
fn check_r5(name: &str, solver: &str, steady: &str, steps: usize, c_record: bool) {
    let f1 = polar(&run(&r5(solver, 1.0, Some(true)), steps));
    if c_record {
        let fs = polar(&run(&r5(steady, 1.0, None), 4000));
        let ds = max_diff(&f1, &fs) / V_I;
        println!("{name}: (c) against SIMPLEC {ds:.3e} V_i (1e-3)");
        assert!(ds <= 1e-3, "{name} (c) {ds:e}");
        return;
    }
    let f0 = polar(&run(&r5(solver, 0.0, Some(true)), steps));
    let (e1, e0) = (analytic_error(&f1) / V_I, analytic_error(&f0) / V_I);
    let d10 = max_diff(&f1, &f0) / V_I;
    println!(
        "{name}: (a) analytic error Omega 1 {e1:.3e}, Omega 0 {e0:.3e} V_i (2e-2); (b) Omega 1 against 0 {d10:.3e} V_i (1e-2)"
    );
    assert!(e1 <= 2e-2 && e0 <= 2e-2, "{name} (a) {e1:e} {e0:e}");
    assert!(d10 <= 1e-2, "{name} (b) {d10:e}");
}

/// T4: R5 on pimple, (a) and (b).
#[test]
fn t4_pimple_frozen_rotor_taylor_couette() {
    check_r5("T4", PIMPLE_R5, SIMPLEC, 1000, false);
}

/// T4 (c) as registered, a known-miss record (ADR 1109 addendum 1 and amendment 2): the set-up compares two solvers whose
/// steady states differ by 6.8e-3 V_i on this mesh without any frame.
#[test]
#[ignore = "known miss: T4 (c) against SIMPLEC 6.76e-3 V_i, limit 1e-3 V_i (ADR 1109 addendum 1, amendment 2)"]
fn t4_pimple_against_simplec_known_miss() {
    check_r5("T4", PIMPLE_R5, SIMPLEC, 1000, true);
}

/// T6: R5 on coupled, (a) and (b).
#[test]
fn t6_coupled_frozen_rotor_taylor_couette() {
    check_r5("T6", &coupled(2000), SIMPLEC_NO, 2000, false);
}

/// T6 (c) as registered, a known-miss record (ADR 1109 addendum 1 and amendment 2).
#[test]
#[ignore = "known miss: T6 (c) against SIMPLEC 6.88e-3 V_i, limit 1e-3 V_i (ADR 1109 addendum 1, amendment 2)"]
fn t6_coupled_against_simplec_known_miss() {
    check_r5("T6", &coupled(2000), SIMPLEC_NO, 2000, true);
}

/// T7 and T8: MP1, MP2, MP3, MP7 of ADR 0059 on the plane of a transient or coupled run.
fn check_mpt(name: &str, sim: &Simulation) {
    let res = sim.monitors.last("res_mixing").unwrap();
    let g = &sim.geom;
    let m = &g.mesh;
    let mx = sim.mixing().expect("mixing plane");
    let u = sim.velocity();
    let ub = u.boundary_values(g);
    let phi = sim.flux();
    let (fc, own, ni) = (m.face_centres(), m.owner(), g.n_internal);
    let nb = mx.plane().n_bands();
    let torque = |x: [f64; 3], v: [f64; 3]| x[0] * v[1] - x[1] * v[0];
    let (mut up, mut dn) = (vec![[0.0; 2]; nb], vec![[0.0; 2]; nb]);
    for &f in mx.up_faces() {
        let b = mx.plane().band_of(fc[f]).unwrap();
        up[b][0] += phi[f];
        up[b][1] += phi[f] * torque(fc[f], u.values[own[f]]);
    }
    let mut inlet: Vec<Vec<[f64; 3]>> = vec![Vec::new(); nb];
    for &f in mx.dn_faces() {
        let b = mx.plane().band_of(fc[f]).unwrap();
        let v = ub[f - ni];
        dn[b][0] -= phi[f];
        dn[b][1] -= phi[f] * torque(fc[f], v);
        let (x, r) = (fc[f], fc[f][0].hypot(fc[f][1]));
        inlet[b].push([(x[0] * v[0] + x[1] * v[1]) / r, (x[0] * v[1] - x[1] * v[0]) / r, v[2]]);
    }
    let band = |k: usize| {
        up.iter()
            .zip(&dn)
            .map(|(a, b)| (a[k] - b[k]).abs() / a[k].abs())
            .fold(0.0, f64::max)
    };
    let (su, sd): (f64, f64) = (up.iter().map(|x| x[0]).sum(), dn.iter().map(|x| x[0]).sum());
    let total = (su - sd).abs() / su.abs();
    let sum = |n: &str| m.patch(n).unwrap().faces().map(|f| phi[f]).sum::<f64>();
    let duct = (sum("zmin") + sum("zmax")).abs() / sum("zmin").abs();
    let mut spread: f64 = 0.0;
    for faces in &inlet {
        for k in 0..3 {
            let lo = faces.iter().map(|v| v[k]).fold(f64::MAX, f64::min);
            let hi = faces.iter().map(|v| v[k]).fold(f64::MIN, f64::max);
            spread = spread.max(hi - lo);
        }
    }
    let (mq, mg) = (band(0), band(1));
    println!(
        "{name}: MP1 res_mixing {res:.3e} (1e-8); MP2 mass band {mq:.3e} (1e-7) total {total:.3e} (1e-9) duct {duct:.3e} (1e-9); MP3 torque band {mg:.3e} (1e-7); MP7 plane_in polar spread {spread:.3e} (1e-12); {} exchanges",
        mx.exchanges()
    );
    assert!(res <= 1e-8, "{name} MP1 {res:e}");
    assert!(mq <= 1e-7, "{name} MP2 band {mq:e}");
    assert!(total <= 1e-9, "{name} MP2 total {total:e}");
    assert!(duct <= 1e-9, "{name} MP2 duct {duct:e}");
    assert!(mg <= 1e-7, "{name} MP3 band {mg:e}");
    assert!(spread <= 1e-12, "{name} MP7 spread {spread:e}");
}

/// T7: the mixing plane on pimple.
#[test]
fn t7_pimple_mixing_plane() {
    let sim = run(&mpt(PIMPLE_MPT, Some(true)), 10_000);
    assert!(sim.time() >= 20.0 - 1e-9, "end time {}", sim.time());
    check_mpt("T7", &sim);
}

/// T8: the mixing plane on coupled.
#[test]
fn t8_coupled_mixing_plane() {
    let sim = run(&mpt(&coupled(3000), Some(true)), 3000);
    check_mpt("T8", &sim);
}

/// C2 of ADR 1109 amendment 1: the path with the frame (Omega 1 in the lower zone) against the same path without the source;
/// limit 1e-2 V_i (ADR 0055 R5 (b)).
fn check_c2(name: &str, solver: &str, steps: usize) {
    let with = r5(solver, 1.0, Some(true));
    let without = with.split("[sources.rotor]").next().unwrap().to_string();
    let d = max_diff(&polar(&run(&with, steps)), &polar(&run(&without, steps))) / V_I;
    println!("{name}: frame against no frame {d:.3e} V_i (1e-2)");
    assert!(d <= 1e-2, "{name} {d:e}");
}

/// C2a: pimple.
#[test]
fn t10_pimple_frame_against_no_frame() {
    check_c2("C2a", PIMPLE_R5, 1000);
}

/// C2b: coupled.
#[test]
fn t11_coupled_frame_against_no_frame() {
    check_c2("C2b", &coupled(2000), 2000);
}

/// W3 of ADR 1109 amendment 3: the two keys are left out of the written TOML and JSON at their default, written when set, and
/// read back equal; a hash-omitted key without the write flag (`solver.corrector_control`) is written as before. All exact.
#[test]
fn t12_written_text_of_the_two_keys() {
    let cases = [
        (
            "R5",
            r5(SIMPLEC, 1.0, None),
            r5(PIMPLE_R5, 1.0, Some(true)),
            "sources.rotor.transient_coupled",
        ),
        (
            "MPT",
            mpt(SIMPLEC, None),
            mpt(PIMPLE_MPT, Some(true)),
            "mixing_plane.transient_coupled",
        ),
    ];
    for (name, without, with, path) in cases {
        // (i), (iii): without the key the case is on simplec (piso / pimple refuse it without the key)
        let c = parse(&without);
        let (t, j) = (c.to_toml(), c.to_json_string());
        assert!(
            !t.contains("transient_coupled") && !j.contains("transient_coupled"),
            "W3 (i) {name}\n{t}"
        );
        assert!(t.contains("corrector_control = \"fixed\""), "W3 (iii) {name}\n{t}");
        assert_eq!(c.get(path).unwrap(), serde_json::json!(false), "W3 (i) {name} read");
        // (ii)
        let c = parse(&with);
        assert_eq!(c.get(path).unwrap(), serde_json::json!(true), "W3 (ii) {name} set");
        let (t, j) = (c.to_toml(), c.to_json_string());
        assert!(t.contains("transient_coupled = true"), "W3 (ii) {name} toml\n{t}");
        assert!(j.contains("\"transient_coupled\": true"), "W3 (ii) {name} json");
        for back in [Case::parse_toml(&t).unwrap(), Case::parse_json(&j).unwrap()] {
            assert_eq!(back.tree.to_json(), c.tree.to_json(), "W3 (ii) {name} read back");
            assert_eq!(back.tree.content_hash(), c.tree.content_hash(), "W3 (ii) {name} hash");
        }
        println!("W3 {name}: ok");
    }
}

/// N4 of ADR 1109 amendment 4: in the exported JSON schema the two write-omitted keys are properties but not required, every
/// other non-optional field of `mixing_plane` and the source item's `type` still are, and a case with either key `true`
/// validates against the export. All exact.
#[test]
fn t13_flagged_keys_are_not_required() {
    use rcfd_core::settings::{validate_json_schema, Kind};
    let schema = rcfd_api::schema::case_schema();
    let js = schema.to_json_schema();
    let names = |v: &serde_json::Value| -> Vec<String> {
        v.as_array()
            .unwrap()
            .iter()
            .map(|x| x.as_str().unwrap().to_string())
            .collect()
    };
    let mp = &js["properties"]["mixing_plane"];
    let item = &js["properties"]["sources"]["additionalProperties"];
    for (name, node) in [("mixing_plane", mp), ("sources item", item)] {
        assert!(
            node["properties"]["transient_coupled"].is_object(),
            "N4 {name} property"
        );
        assert!(
            !names(&node["required"]).contains(&"transient_coupled".to_string()),
            "N4 {name} required"
        );
    }
    assert!(
        names(&item["required"]).contains(&"type".to_string()),
        "N4 sources item type"
    );
    let Kind::Object(top) = &schema.kind else {
        panic!("the case schema is an object")
    };
    let mp_schema = &top.iter().find(|f| f.name == "mixing_plane").unwrap().schema;
    let Kind::Object(fields) = &mp_schema.kind else {
        panic!("mixing_plane is an object")
    };
    let expect: Vec<String> = fields
        .iter()
        .filter(|f| !f.schema.optional && !matches!(f.schema.kind, Kind::Command(_)) && f.name != "transient_coupled")
        .map(|f| f.name.clone())
        .collect();
    assert!(!expect.is_empty(), "N4 mixing_plane has other fields");
    assert_eq!(names(&mp["required"]), expect, "N4 mixing_plane required");
    for t in [r5(PIMPLE_R5, 1.0, Some(true)), mpt(PIMPLE_MPT, Some(true))] {
        validate_json_schema(&js, &parse(&t).tree.to_json()).unwrap();
    }
    println!("N4: ok, mixing_plane required {expect:?}");
}
