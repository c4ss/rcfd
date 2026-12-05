//! F-966 (ADR 1024): the second-order wall force integral of rcfd-post, `wall_force_and_moment_second_order`.
//!
//! * `a1_...` (A1): exact on a quadratic wall profile (velocity quadratic and pressure linear in the wall distance) on
//!   the 90 x 70 O-grid of ADR 0771, per face and for the force, to a relative error of at most 1e-9.
//! * `n1_...` (N1): negative control, the standard integral is not exact on the same field.
//! * `e1_...` (E1): refusals.
//! * `g1_...` (G1, X1, X2): the cylinder set-up B0 of ADR 0771 on 90 x 70, 40 steps through the heavy path.
//! * `h1_...` (ignored, A2, R0, R1, K): the order of the mean drag on the sequence of ADR 0763, three solves:
//!   `cargo test --release -p rcfd-post --test f966_second_order_wall_force -- --ignored --nocapture --test-threads=1`.
//!
//! Every limit is registered in ADR 1024 and is not changed after a run. The set-up B0, the window and the Richardson
//! procedure are copied unchanged from `crates/rcfd-api/tests/f881_cylinder_drag_order.rs` (ADR 0771).

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::pimple::{PimpleSettings, PimpleSolver};
use rcfd_fv::pressure::{boundary_values, pressure_bc};
use rcfd_fv::{FixedValue, Freestream, FvGeometry, ScalarField, VectorField};
use rcfd_mesh::gen::{box_mesh, cylinder_ogrid, Grading};
use rcfd_post::integrals::{second_order_wall_terms, wall_force_and_moment, wall_force_and_moment_second_order};
use std::sync::Arc;

const DEPTH: f64 = 0.1;
const NU: f64 = 0.01;
const R_OUT: f64 = 30.0;
const DT: f64 = 0.025;
/// The meshes of ADR 0763 (n_theta, n_r), coarse to fine.
const MESHES: [(usize, usize); 3] = [(90, 70), (128, 100), (181, 141)];
/// The range of the acceptance of F-966 (row "Observed order of accuracy").
const ORDER_RANGE: (f64, f64) = (1.5, 2.5);
/// The record of ADR 0763 (addendum 1), mean drag on the three meshes by the standard integral.
const RECORD_0763: [f64; 3] = [1.32259, 1.33285, 1.33900];
/// The record of ADR 0771 (addendum 1), mean drag by its C1 (second-order wall terms).
const RECORD_0771_C1: [f64; 3] = [1.33528, 1.34223, 1.34586];

/// Collected checks: every row is printed, and the test fails at the end if any missed.
#[derive(Default)]
struct Checks {
    missed: Vec<String>,
}

impl Checks {
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        let met = value <= limit;
        println!(
            "CHECK {name}: {value:.3e} (limit at most {limit:.0e}): {}",
            if met { "met" } else { "MISSED" }
        );
        if !met {
            self.missed.push(name.to_string());
        }
    }
    fn at_least(&mut self, name: &str, value: f64, limit: f64) {
        let met = value >= limit;
        println!(
            "CHECK {name}: {value:.3e} (limit at least {limit:.0e}): {}",
            if met { "met" } else { "MISSED" }
        );
        if !met {
            self.missed.push(name.to_string());
        }
    }
    fn is_true(&mut self, name: &str, ok: bool, detail: &str) {
        println!("CHECK {name}: {detail}: {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.missed.push(name.to_string());
        }
    }
    fn finish(self) {
        assert!(self.missed.is_empty(), "missed: {:?}", self.missed);
    }
}

fn rel_vec(x: Vec3, exact: Vec3) -> f64 {
    vec3::norm(vec3::sub(x, exact)) / vec3::norm(exact)
}

// ---------------------------------------------------------------------------------------------------------------------
// The manufactured field of A1 and N1 (ADR 1024, "The test file")

const A: Vec3 = [0.8, -0.3, 0.2];
const ALPHA: Vec3 = [0.5, 0.4, -0.1];
const B: Vec3 = [-5.0, 7.0, 3.0];
const PC: f64 = 0.2;
const PG: f64 = 0.5;
const PE: f64 = -1.3;
const PH: f64 = 0.9;
const RHO: f64 = 1.2;

struct Manufactured {
    geom: FvGeometry,
    u: VectorField,
    p: ScalarField,
    r_f: f64,
}

fn manufactured() -> Manufactured {
    let (n_theta, n_r) = MESHES[0];
    let mesh = Arc::new(cylinder_ogrid(n_theta, n_r, 0.5, R_OUT, Grading::Expansion(150.0), DEPTH).unwrap());
    let geom = FvGeometry::new(mesh).unwrap();
    let r_f = 0.5 * (std::f64::consts::PI / n_theta as f64).cos();
    let polar = move |c: Vec3| {
        let r = (c[0] * c[0] + c[1] * c[1]).sqrt();
        (r - r_f, c[0] / r)
    };
    let mut u = VectorField::from_fn("U", &geom, |c| {
        let (s, ct) = polar(c);
        [0, 1, 2].map(|k| (A[k] + ALPHA[k] * ct) * s + B[k] * s * s)
    });
    u.set_bc(&geom, "cylinder", Box::new(FixedValue::vector([0.0; 3])))
        .unwrap();
    let p = ScalarField::from_fn("p", &geom, |c| {
        let (s, ct) = polar(c);
        PC + PG * ct + (PE + PH * ct) * s
    });
    Manufactured { geom, u, p, r_f }
}

/// The cosine of the angle of a point.
fn cos_t(c: Vec3) -> f64 {
    c[0] / (c[0] * c[0] + c[1] * c[1]).sqrt()
}

/// The closed form of the pressure force: `rho sum p_w S` with `p_w = c + g cos t_f`.
fn exact_pressure_force(m: &Manufactured) -> Vec3 {
    let mesh = &m.geom.mesh;
    let (sf, cf) = (mesh.face_area_vectors(), mesh.face_centres());
    mesh.patch("cylinder").unwrap().faces().fold(vec3::ZERO, |acc, f| {
        vec3::add(acc, vec3::scale(sf[f], RHO * (PC + PG * cos_t(cf[f]))))
    })
}

/// A1 (ADR 1024): exact on a quadratic wall profile, per face and for the force.
#[test]
fn a1_the_second_order_wall_terms_and_force_are_exact_on_a_quadratic_wall_profile() {
    let m = manufactured();
    let mesh = &m.geom.mesh;
    let (sf, cf, cc) = (mesh.face_area_vectors(), mesh.face_centres(), mesh.cell_centres());
    let terms = second_order_wall_terms(&m.geom, "cylinder", &m.u, &m.p.values).unwrap();
    assert_eq!(terms.len(), MESHES[0].0);
    let rel = |x: f64, exact: f64| (x / exact - 1.0).abs();
    let (mut worst_dn, mut worst_p) = (0.0f64, 0.0f64);
    for t in &terms {
        let ct = cos_t(cf[t.face]);
        for k in 0..3 {
            worst_dn = worst_dn.max(rel(t.dn[k], -(A[k] + ALPHA[k] * ct)));
        }
        worst_p = worst_p.max(rel(t.p_wall, PC + PG * ct));
    }
    let (f2, _) =
        wall_force_and_moment_second_order(&m.geom, "cylinder", &m.u, &m.p.values, NU, RHO, vec3::ZERO).unwrap();
    // the standard integral, whose wall derivative is -(a + alpha cos t + b s_P) (ADR 0771, G1); the change to the
    // second-order derivative is D = b s_P per face, and the viscous force changes by -rho nu A (D + (n . D) n)
    let pf_std = vec![0.0; mesh.n_boundary_faces()];
    let (fs, _) = wall_force_and_moment(&m.geom, "cylinder", &m.u, &pf_std, NU, RHO, vec3::ZERO).unwrap();
    let mut change = vec3::ZERO;
    for f in mesh.patch("cylinder").unwrap().faces() {
        let cp = mesh.owner()[f];
        let s_p = (cc[cp][0] * cc[cp][0] + cc[cp][1] * cc[cp][1]).sqrt() - m.r_f;
        let n = vec3::unit(sf[f]);
        let d = vec3::scale(B, s_p);
        let dtr = vec3::add(d, vec3::scale(n, vec3::dot(n, d)));
        change = vec3::add(change, vec3::scale(dtr, -RHO * NU * vec3::norm(sf[f])));
    }
    let viscous_exact = vec3::add(fs.viscous, change);
    let pressure_exact = exact_pressure_force(&m);
    println!("A1 pressure force {:?} against {:?}", f2.pressure, pressure_exact);
    println!("A1 viscous force {:?} against {:?}", f2.viscous, viscous_exact);
    let mut c = Checks::default();
    c.at_most(
        "A1 dn of every face and component against -(a + alpha cos t)",
        worst_dn,
        1e-9,
    );
    c.at_most("A1 p_wall of every face against c + g cos t", worst_p, 1e-9);
    c.at_most(
        "A1 pressure force against rho sum p_w S",
        rel_vec(f2.pressure, pressure_exact),
        1e-9,
    );
    c.at_most(
        "A1 viscous force against the standard plus the change",
        rel_vec(f2.viscous, viscous_exact),
        1e-9,
    );
    c.finish();
}

/// N1 (ADR 1024): negative control, the standard integral misses the closed form on the same field.
#[test]
fn n1_the_standard_integral_is_not_exact_on_the_quadratic_wall_profile() {
    let m = manufactured();
    let pbc = pressure_bc(&m.geom, &m.u, &m.p);
    let pf = boundary_values(&m.geom, &pbc.coeffs, &m.p.values);
    let (fs, _) = wall_force_and_moment(&m.geom, "cylinder", &m.u, &pf, NU, RHO, vec3::ZERO).unwrap();
    let exact = exact_pressure_force(&m);
    println!("N1 standard pressure force {:?} against {:?}", fs.pressure, exact);
    let mut c = Checks::default();
    c.at_least(
        "N1 standard pressure force against rho sum p_w S",
        rel_vec(fs.pressure, exact),
        1e-4,
    );
    c.finish();
}

/// E1 (ADR 1024): an unknown patch and a wall cell without a second cell are refused.
#[test]
fn e1_the_function_refuses_an_unknown_patch_and_a_wall_cell_without_a_second_cell() {
    let m = manufactured();
    let mut c = Checks::default();
    let r = wall_force_and_moment_second_order(&m.geom, "nope", &m.u, &m.p.values, NU, RHO, vec3::ZERO);
    c.is_true("E1 unknown patch refused", r.is_err(), &format!("{:?}", r.err()));
    let mesh = box_mesh([4, 1, 1], [2.0, 1.0, 0.5], [Grading::Uniform; 3]).unwrap();
    let g = FvGeometry::new(Arc::new(mesh)).unwrap();
    let mut u = VectorField::uniform("U", &g, [1.0, 0.0, 0.0]);
    u.set_bc(&g, "ymin", Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    let p = vec![0.0; g.n_cells()];
    let r = wall_force_and_moment_second_order(&g, "ymin", &u, &p, NU, RHO, vec3::ZERO);
    c.is_true(
        "E1 one cell across the wall refused",
        r.is_err(),
        &format!("{:?}", r.err()),
    );
    c.finish();
}

// ---------------------------------------------------------------------------------------------------------------------
// The cylinder set-up B0 of ADR 0771 (copied unchanged)

fn setup(n_theta: usize, n_r: usize) -> PimpleSolver {
    let mesh = Arc::new(cylinder_ogrid(n_theta, n_r, 0.5, R_OUT, Grading::Expansion(150.0), DEPTH).unwrap());
    let geom = Arc::new(FvGeometry::new(mesh).unwrap());
    let uinf = [1.0, 0.0, 0.0];
    let mut u = VectorField::from_fn("U", &geom, |c| {
        let blob = 0.1 * (-((c[0] - 2.0).powi(2) + (c[1] - 0.3).powi(2))).exp();
        [1.0, blob, 0.0]
    });
    u.set_bc(&geom, "cylinder", Box::new(FixedValue::vector([0.0; 3])))
        .unwrap();
    u.set_bc(
        &geom,
        "farfield",
        Box::new(Freestream {
            u_ref: uinf,
            value: uinf,
            fixed_on_inflow: true,
        }),
    )
    .unwrap();
    let mut p = ScalarField::uniform("p", &geom, 0.0);
    p.set_bc(
        &geom,
        "farfield",
        Box::new(Freestream {
            u_ref: uinf,
            value: [0.0; 3],
            fixed_on_inflow: false,
        }),
    )
    .unwrap();
    let mut st = PimpleSettings::piso(NU);
    st.time_scheme = TimeScheme::Bdf2;
    st.convection = ConvScheme::LinearUpwind;
    st.n_outer = 2;
    st.amg_pressure = true;
    st.alpha_u = 0.9;
    st.alpha_p = 0.9;
    PimpleSolver::new(geom, u, p, st)
}

/// X1: ADR 0771's own route, the standard x-force plus the change of its C1 wall terms, with Q = P + n_theta.
fn x_force_by_adr_0771(s: &PimpleSolver, n_theta: usize, fx_std: f64, pf: &[f64]) -> f64 {
    let geom = &s.geom;
    let mesh = &geom.mesh;
    let (sf, cf, cc, own) = (
        mesh.face_area_vectors(),
        mesh.face_centres(),
        mesh.cell_centres(),
        mesh.owner(),
    );
    let coeffs: Vec<_> = (0..3).map(|k| s.u.boundary_coeffs(geom, k)).collect();
    let (mut dp, mut dv) = (0.0, vec3::ZERO);
    for f in mesh.patch("cylinder").unwrap().faces() {
        let i = f - geom.n_internal;
        let (cp, cq) = (own[f], own[f] + n_theta);
        let n = vec3::unit(sf[f]);
        let area = vec3::norm(sf[f]);
        let s_p = vec3::dot(vec3::sub(cf[f], cc[cp]), n);
        let s_q = vec3::dot(vec3::sub(cf[f], cc[cq]), n);
        let (up, uq) = (s.u.values[cp], s.u.values[cq]);
        let dn_code = [0, 1, 2].map(|k| coeffs[k][i].gradient(up[k]));
        let dn_second = [0, 1, 2].map(|k| -(up[k] * s_q * s_q - uq[k] * s_p * s_p) / (s_p * s_q * (s_q - s_p)));
        let (pp, pq) = (s.p.values[cp], s.p.values[cq]);
        let p_second = pp - (pq - pp) * s_p / (s_q - s_p);
        dp += n[0] * area * (p_second - pf[i]);
        let delta = vec3::sub(dn_second, dn_code);
        let dtr = vec3::add(delta, vec3::scale(n, vec3::dot(n, delta)));
        dv = vec3::add(dv, vec3::scale(dtr, -NU * area));
    }
    fx_std + dp + dv[0]
}

struct Series {
    label: String,
    t: Vec<f64>,
    v: Vec<f64>,
    tc: Vec<f64>,
    /// The x-force by the standard integral and by the second-order one.
    fx: [Vec<f64>; 2],
    fy: Vec<f64>,
    /// X1: the largest relative difference of the second-order drag from ADR 0771's route.
    x1: f64,
}

fn advance(n_theta: usize, n_r: usize, t_end: f64, t_probe: f64, t_force: f64) -> Series {
    let label = format!("B0 {n_theta}x{n_r}");
    let mut s = setup(n_theta, n_r);
    let probe = {
        let c = s.geom.mesh.cell_centres();
        (0..c.len())
            .min_by(|&a, &b| {
                let d = |i: usize| (c[i][0] - 3.0).powi(2) + c[i][1].powi(2);
                d(a).total_cmp(&d(b))
            })
            .unwrap()
    };
    let mut out = Series {
        label: label.clone(),
        t: Vec::new(),
        v: Vec::new(),
        tc: Vec::new(),
        fx: Default::default(),
        fy: Vec::new(),
        x1: 0.0,
    };
    let t0 = std::time::Instant::now();
    let mut next_report = 20.0;
    while s.time < t_end {
        let info = s.step(DT);
        // the blow-up guard of ADR 0763
        assert!(
            info.courant.is_finite() && info.courant < 1e4,
            "blow-up of {label} at t = {:.2}: Courant number {}",
            s.time,
            info.courant
        );
        if s.time >= next_report {
            println!("PROGRESS {label}: t {:.1}, {:.0} s", s.time, t0.elapsed().as_secs_f64());
            next_report += 20.0;
        }
        if s.time > t_probe {
            out.t.push(s.time);
            out.v.push(s.u.values[probe][1]);
        }
        if s.time > t_force {
            let pbc = pressure_bc(&s.geom, &s.u, &s.p);
            let pf = boundary_values(&s.geom, &pbc.coeffs, &s.p.values);
            let (f, _) = wall_force_and_moment(&s.geom, "cylinder", &s.u, &pf, NU, 1.0, vec3::ZERO).unwrap();
            let (f2, _) =
                wall_force_and_moment_second_order(&s.geom, "cylinder", &s.u, &s.p.values, NU, 1.0, vec3::ZERO)
                    .unwrap();
            let (fx, fx2) = (f.total()[0], f2.total()[0]);
            let route = x_force_by_adr_0771(&s, n_theta, fx, &pf);
            out.x1 = out.x1.max((fx2 / route - 1.0).abs());
            out.tc.push(s.time);
            out.fx[0].push(fx);
            out.fx[1].push(fx2);
            out.fy.push(f.total()[1]);
        }
    }
    println!("RAN {label} to t {:.3} in {:.0} s", s.time, t0.elapsed().as_secs_f64());
    out
}

/// G1, X1, X2 (ADR 1024): B0 on 90 x 70, 40 steps through the path of the heavy record.
#[test]
fn g1_the_cylinder_set_up_advances_with_both_integrals() {
    let (n_theta, n_r) = MESHES[0];
    let s = advance(n_theta, n_r, 0.9999, 0.0, 0.0);
    let mut c = Checks::default();
    c.is_true(
        "G1 40 samples of both drags",
        s.t.len() == 40 && s.tc.len() == 40 && s.fx.iter().all(|f| f.len() == 40),
        &format!("{} {} {} {}", s.t.len(), s.tc.len(), s.fx[0].len(), s.fx[1].len()),
    );
    c.is_true(
        "G1 every value finite",
        s.v.iter()
            .chain(s.fx.iter().flatten())
            .chain(&s.fy)
            .all(|x| x.is_finite()),
        "",
    );
    c.at_most("X1 second-order drag against ADR 0771's route, every step", s.x1, 1e-12);
    let (d0, d2) = (s.fx[0][39], s.fx[1][39]);
    println!(
        "G1 after 40 steps: C_D standard {:.5}, second order {:.5}",
        d0 / (0.5 * DEPTH),
        d2 / (0.5 * DEPTH)
    );
    c.at_least(
        "X2 second-order drag differs from the standard (relative)",
        (d2 / d0 - 1.0).abs(),
        1e-8,
    );
    c.finish();
}

// ---------------------------------------------------------------------------------------------------------------------
// The heavy record (A2, R0, R1, K)

fn crossings(t: &[f64], v: &[f64]) -> Vec<f64> {
    let mean = v.iter().sum::<f64>() / v.len() as f64;
    let mut cross = Vec::new();
    for i in 1..v.len() {
        if v[i - 1] - mean < 0.0 && v[i] - mean >= 0.0 {
            let w = (mean - v[i - 1]) / (v[i] - v[i - 1]);
            cross.push(t[i - 1] + w * (t[i] - t[i - 1]));
        }
    }
    cross
}

fn mean_coefficient(t: &[f64], f: &[f64], ta: f64, tb: f64) -> f64 {
    let (mut integral, mut span) = (0.0, 0.0);
    for i in 1..t.len() {
        let (a, b) = (t[i - 1].max(ta), t[i].min(tb));
        if b > a {
            integral += 0.5 * (f[i - 1] + f[i]) * (b - a);
            span += b - a;
        }
    }
    integral / span / (0.5 * DEPTH)
}

/// One run over the window of its last 8 whole periods (ADR 0763) and its two halves.
struct Shed {
    label: String,
    crossings: usize,
    st: f64,
    /// Mean C_D of the standard and the second-order integral over W, and over W1 and W2.
    cd: [f64; 2],
    cd_half: [[f64; 2]; 2],
    cl_amplitude: f64,
    cl_rms: f64,
    window: (f64, f64),
    x1: f64,
}

fn statistics(s: &Series) -> Shed {
    let cross = crossings(&s.t, &s.v);
    let n_use = 8;
    let k = cross.len();
    assert!(k > n_use, "{}: only {k} zero crossings, no sustained shedding", s.label);
    let (ta, tm, tb) = (cross[k - 1 - n_use], cross[k - 1 - n_use / 2], cross[k - 1]);
    let mean = |a: f64, b: f64| -> [f64; 2] { std::array::from_fn(|v| mean_coefficient(&s.tc, &s.fx[v], a, b)) };
    let cl_mean = mean_coefficient(&s.tc, &s.fy, ta, tb);
    let cl: Vec<f64> =
        s.tc.iter()
            .zip(&s.fy)
            .filter(|(&time, _)| time >= ta && time <= tb)
            .map(|(_, &y)| y / (0.5 * DEPTH))
            .collect();
    let cl_max = cl.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let cl_min = cl.iter().cloned().fold(f64::INFINITY, f64::min);
    let cl_rms = (cl.iter().map(|c| (c - cl_mean).powi(2)).sum::<f64>() / cl.len() as f64).sqrt();
    Shed {
        label: s.label.clone(),
        crossings: k,
        st: n_use as f64 / (tb - ta),
        cd: mean(ta, tb),
        cd_half: [mean(ta, tm), mean(tm, tb)],
        cl_amplitude: 0.5 * (cl_max - cl_min),
        cl_rms,
        window: (ta, tb),
        x1: s.x1,
    }
}

fn run(n_theta: usize, n_r: usize) -> Shed {
    let r = statistics(&advance(n_theta, n_r, 160.0, 60.0, 85.0));
    println!(
        "RESULT {}: {} crossings, St {:.5}, C_L amplitude {:.4}, rms {:.4}, window {:.1}..{:.1}; C_D standard {:.5} \
         ({:.5}, {:.5}); C_D second order {:.5} ({:.5}, {:.5}); X1 {:.2e}",
        r.label,
        r.crossings,
        r.st,
        r.cl_amplitude,
        r.cl_rms,
        r.window.0,
        r.window.1,
        r.cd[0],
        r.cd_half[0][0],
        r.cd_half[1][0],
        r.cd[1],
        r.cd_half[0][1],
        r.cd_half[1][1],
        r.x1
    );
    r
}

/// The ratios (r21, r32) from the cell counts, h = N^(-1/2) (ADR 0763).
fn ratios() -> (f64, f64) {
    let n = |m: (usize, usize)| (m.0 * m.1) as f64;
    (
        (n(MESHES[1]) / n(MESHES[0])).sqrt(),
        (n(MESHES[2]) / n(MESHES[1])).sqrt(),
    )
}

/// The observed order by the bisection of ADR 0763 for unequal ratios, and the Richardson value; NaN where the
/// sequence is not monotone or has no root. Copied from `f881_cylinder_drag_order.rs`.
fn richardson(f: [f64; 3]) -> (f64, f64) {
    let (r21, r32) = ratios();
    let g = |p: f64| r32.powf(p) * (r21.powf(p) - 1.0) / (r32.powf(p) - 1.0);
    let (d21, d32) = (f[0] - f[1], f[1] - f[2]);
    if d21 * d32 <= 0.0 {
        return (f64::NAN, f64::NAN);
    }
    let target = d21 / d32;
    let (mut lo, mut hi) = (0.01, 20.0);
    if !(g(lo) < target && target < g(hi)) {
        return (f64::NAN, f64::NAN);
    }
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if g(mid) < target {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let p = 0.5 * (lo + hi);
    (p, f[2] + (f[2] - f[1]) / (r32.powf(p) - 1.0))
}

/// Heavy record of ADR 1024: the order of the mean drag by the second-order integral on the sequence of ADR 0763.
#[test]
#[ignore = "heavy record of ADR 1024 (three solves): cargo test --release -p rcfd-post --test f966_second_order_wall_force -- --ignored --nocapture --test-threads=1"]
fn h1_the_order_of_the_mean_drag_on_the_sequence_of_adr_0763_heavy_record() {
    let m: Vec<Shed> = std::thread::scope(|scope| {
        let handles: Vec<_> = MESHES
            .iter()
            .map(|&(n_theta, n_r)| scope.spawn(move || run(n_theta, n_r)))
            .collect();
        handles.into_iter().map(|h| h.join().expect("a run failed")).collect()
    });
    let mut c = Checks::default();
    for r in &m {
        c.is_true(
            &format!("K {}", r.label),
            r.crossings > 9,
            &format!("{} crossings", r.crossings),
        );
    }
    for (v, name) in ["standard", "second order"].iter().enumerate() {
        let w = richardson([m[0].cd[v], m[1].cd[v], m[2].cd[v]]);
        let h1 = richardson([m[0].cd_half[0][v], m[1].cd_half[0][v], m[2].cd_half[0][v]]).0;
        let h2 = richardson([m[0].cd_half[1][v], m[1].cd_half[1][v], m[2].cd_half[1][v]]).0;
        println!(
            "W {name}: C_D {:.5}, {:.5}, {:.5}; order {:.4} (W1 {:.4}, W2 {:.4}); Richardson value {:.5}",
            m[0].cd[v], m[1].cd[v], m[2].cd[v], w.0, h1, h2, w.1
        );
    }
    let p2 = richardson([m[0].cd[1], m[1].cd[1], m[2].cd[1]]).0;
    c.is_true(
        "A2 the order of the mean drag by the second-order integral in [1.5, 2.5]",
        p2.is_finite() && p2 >= ORDER_RANGE.0 && p2 <= ORDER_RANGE.1,
        &format!("{p2:.4}"),
    );
    for (r, rec) in m.iter().zip(RECORD_0763) {
        c.at_most(
            &format!("R0 {} standard against {rec}", r.label),
            (r.cd[0] - rec).abs(),
            1e-5,
        );
    }
    for (r, rec) in m.iter().zip(RECORD_0771_C1) {
        c.at_most(
            &format!("R1 {} second order against {rec}", r.label),
            (r.cd[1] - rec).abs(),
            1e-5,
        );
    }
    c.finish();
}
