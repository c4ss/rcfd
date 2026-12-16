//! ADR 1123, F-250: a swirl check that sees the rotor mesh flux (ADR 0216 question 7). W0 checks
//! `rcfd_fv::sliding_check::swirl_max` on closed-form fields; W1 to W3, M1, M2 and X0 run ADR 0216's radial source flow
//! SF6 through the turning rotor (SW) and the same with the rotor mesh flux dropped (SWN, the negative control). The
//! limits are those registered in ADR 1123 before this code ran; each test prints its numbers and then asserts them.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::{FixedValue, ZeroGradient};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::pimple::{PimpleSettings, PimpleSolver};
use rcfd_fv::sliding::{interface_balance, sliding_step, SlidingStep};
use rcfd_fv::sliding_check::swirl_max;
use rcfd_fv::{FvGeometry, Profile, ScalarField, VectorField};
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::{cylinder_ogrid, Grading};
use rcfd_mesh::non_conformal::interface_non_orthogonality;
use rcfd_mesh::sliding::{SlidingInterface, SlidingMesh};
use rcfd_mesh::Mesh;
use std::f64::consts::TAU;
use std::sync::Arc;

const L: f64 = 0.1;
const RI: f64 = 1.0;
const RM: f64 = 1.5;
const RO: f64 = 2.0;
const Z: Vec3 = [0.0, 0.0, 1.0];
const TIGHT: SolveControl = SolveControl {
    tol_abs: 1e-16,
    tol_rel: 1e-13,
    max_iter: 5000,
};

/// Pair P of ADR 0216.
fn pair() -> SlidingInterface {
    let a = cylinder_ogrid(144, 8, RI, RM, Grading::Uniform, L).unwrap();
    let b = cylinder_ogrid(120, 8, RM, RO, Grading::Uniform, L).unwrap();
    SlidingInterface::cylindrical(a, "farfield", b, "cylinder", vec3::ZERO, Z, 1e-8).unwrap()
}

fn geom_of(m: &Mesh) -> Arc<FvGeometry> {
    Arc::new(FvGeometry::new(Arc::new(m.clone())).unwrap())
}

fn xhat(x: Vec3) -> Vec3 {
    vec3::unit([x[0], x[1], 0.0])
}

fn radial(x: Vec3) -> Vec3 {
    vec3::scale(xhat(x), RI / x[0].hypot(x[1]))
}

fn inlet(g: &FvGeometry) -> Box<FixedValue> {
    let cf = g.mesh.face_centres();
    Box::new(FixedValue(Profile::PerFace(
        g.mesh.patch("cylinder").unwrap().faces().map(|k| xhat(cf[k])).collect(),
    )))
}

fn check(fails: &mut Vec<String>, id: &str, ok: bool, what: String) {
    println!("{id}: {what} -> {}", if ok { "met" } else { "MISSED" });
    if !ok {
        fails.push(format!("{id}: {what}"));
    }
}

/// SWN's alteration: the rotor faces' mesh flux set to zero and the interface closure solved again (F-303's NAN).
fn drop_rotor_flux(st: &mut SlidingStep, new: &SlidingMesh, dt: f64) {
    let m = &st.geom.mesh;
    let (n, nf, ni) = (m.n_cells(), m.n_faces(), m.n_internal_faces());
    for f in 0..nf {
        if new.is_rotor_face(f) {
            st.mesh_flux[f] = 0.0;
        }
    }
    let v1 = m.cell_volumes();
    let mut t: Vec<f64> = (0..n).map(|c| (v1[c] - st.vol_old[c]) / dt).collect();
    for f in 0..nf {
        if !new.is_interface(f) {
            t[m.owner()[f]] -= st.mesh_flux[f];
            if f < ni {
                t[m.neighbour()[f]] += st.mesh_flux[f];
            }
        }
    }
    let sol = interface_balance(m, &st.interface_faces, &t).unwrap();
    for (k, &f) in st.interface_faces.iter().enumerate() {
        st.mesh_flux[f] = sol.values[k];
    }
}

/// GCL residual of a step: `max_c abs(V1 - V0 - dt sum sigma m) / mean(V1)`.
fn gcl_of(st: &SlidingStep, dt: f64) -> f64 {
    let m = &st.geom.mesh;
    let ni = m.n_internal_faces();
    let mut s = vec![0.0; m.n_cells()];
    for f in 0..m.n_faces() {
        s[m.owner()[f]] += st.mesh_flux[f] * dt;
        if f < ni {
            s[m.neighbour()[f]] -= st.mesh_flux[f] * dt;
        }
    }
    let v1 = m.cell_volumes();
    let mean = v1.iter().sum::<f64>() / v1.len() as f64;
    (0..v1.len()).fold(0.0f64, |a, c| a.max((v1[c] - st.vol_old[c] - s[c]).abs())) / mean
}

struct Run {
    /// `W` over all cells, the rotor cells, the stator cells.
    w: [f64; 3],
    /// ADR 0216's `max abs(u - U_in r_i / r)`.
    err: f64,
    mass: f64,
    cont: f64,
    gcl: f64,
    non_orth: f64,
    angle: f64,
}

/// SW (`drop = false`) or SWN (`drop = true`) of ADR 1123: ADR 0216's SF6, `U_in = 1`.
fn sw(drop: bool) -> Run {
    let (nu, omega, dt) = (0.1, 1.0, 0.005);
    let sc = pair();
    let mut cur = sc.mesh_at(0.0).unwrap();
    let g = geom_of(&cur.mesh);
    let mut u = VectorField::from_fn("U", &g, radial);
    u.set_bc(&g, "cylinder", inlet(&g)).unwrap();
    u.set_bc(&g, "farfield", Box::new(ZeroGradient)).unwrap();
    let mut p = ScalarField::uniform("p", &g, 0.0);
    p.set_bc(&g, "farfield", Box::new(FixedValue::scalar(0.0))).unwrap();
    let mut set = PimpleSettings::piso(nu);
    set.convection = ConvScheme::Central;
    set.non_orth_correctors = 6;
    set.momentum_solver = TIGHT;
    set.pressure_solver = TIGHT;
    let mut s = PimpleSolver::new(g, u, p, set);
    let (mut mass, mut cont, mut gcl, mut non_orth) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
    for n in 1..=100 {
        let new = sc.mesh_at(omega * n as f64 * dt).unwrap();
        let mut st = sliding_step(&s.geom, &cur, &new, &s.phi, &s.u.values, dt).unwrap();
        if drop {
            drop_rotor_flux(&mut st, &new, dt);
        }
        gcl = gcl.max(gcl_of(&st, dt));
        non_orth = non_orth.max(
            interface_non_orthogonality(&new.mesh, &st.interface_faces, 70.0)
                .unwrap()
                .worst_deg,
        );
        s.u.set_bc(&st.geom, "cylinder", inlet(&st.geom)).unwrap();
        let info = s.step_sliding(dt, st, Vec::new()).unwrap();
        assert!(
            s.u.values.iter().flatten().all(|x| x.is_finite()),
            "non-finite velocity at step {n}"
        );
        cont = cont.max(info.continuity);
        let m = &s.geom.mesh;
        let q_in = -m.patch("cylinder").unwrap().faces().map(|f| s.phi[f]).sum::<f64>();
        let q_i: f64 = new.report.interface_faces.iter().map(|&f| s.phi[f]).sum();
        mass = mass.max((q_i - q_in).abs() / q_in);
        cur = new;
    }
    let cc = s.geom.mesh.cell_centres();
    let nr = cur.n_rotor_cells();
    let all: Vec<usize> = (0..cc.len()).collect();
    let w = [
        swirl_max(cc, &s.u.values, &all, vec3::ZERO, Z),
        swirl_max(cc, &s.u.values, &all[..nr], vec3::ZERO, Z),
        swirl_max(cc, &s.u.values, &all[nr..], vec3::ZERO, Z),
    ];
    let err =
        s.u.values
            .iter()
            .zip(cc)
            .map(|(v, c)| vec3::norm(vec3::sub(*v, radial(*c))))
            .fold(0.0, f64::max);
    Run {
        w,
        err,
        mass,
        cont,
        gcl,
        non_orth,
        angle: cur.angle,
    }
}

/// W0a, W0b of ADR 1123 on FC.
#[test]
fn w0_swirl_of_closed_form_fields() {
    let sm = pair().mesh_at(0.0123).unwrap();
    let cc = sm.mesh.cell_centres();
    let all: Vec<usize> = (0..cc.len()).collect();
    let ur: Vec<Vec3> = cc.iter().map(|&x| radial(x)).collect();
    let uw: Vec<Vec3> = cc.iter().map(|&x| vec3::cross(Z, x)).collect();
    let rmax = cc.iter().map(|x| x[0].hypot(x[1])).fold(0.0, f64::max);
    let w0a = swirl_max(cc, &ur, &all, vec3::ZERO, Z);
    let w0b = (swirl_max(cc, &uw, &all, vec3::ZERO, Z) - rmax).abs() / rmax;
    let mut fails = Vec::new();
    check(
        &mut fails,
        "W0a",
        w0a <= 1e-12,
        format!("swirl of the radial field {w0a:.2e} (1e-12)"),
    );
    check(
        &mut fails,
        "W0b",
        w0b <= 1e-12,
        format!("rigid rotation against Omega max r {w0b:.2e} (1e-12)"),
    );
    assert!(fails.is_empty(), "{fails:?}");
}

/// W1, W2, W3, M1, M2 and X0 of ADR 1123 on SW and SWN.
#[test]
fn w_swirl_check_sees_the_rotor_mesh_flux() {
    let (ok, dropped) = (sw(false), sw(true));
    for (name, r) in [("SW", &ok), ("SWN", &dropped)] {
        println!(
            "{name}: printed, no limit: W all {:.3e}, rotor {:.3e}, stator {:.3e}; max |u - U_in r_i/r| {:.3e}; mass {:.2e}",
            r.w[0], r.w[1], r.w[2], r.err, r.mass
        );
    }
    let pitch = TAU / 120.0;
    let mut fails = Vec::new();
    check(
        &mut fails,
        "W1",
        ok.w[0] <= 1e-2,
        format!("SW swirl {:.3e} U_in (1e-2)", ok.w[0]),
    );
    check(
        &mut fails,
        "W2",
        dropped.w[0] >= 1e-1,
        format!("SWN swirl {:.3e} U_in (>= 1e-1)", dropped.w[0]),
    );
    let ratio = dropped.w[0] / ok.w[0];
    check(
        &mut fails,
        "W3",
        ratio >= 10.0,
        format!("SWN over SW {ratio:.2} (>= 10)"),
    );
    check(
        &mut fails,
        "M1",
        ok.mass <= 1e-10,
        format!("SW |Q_I - Q_in|/Q_in {:.2e} (1e-10)", ok.mass),
    );
    check(
        &mut fails,
        "M2",
        ok.cont <= 1e-9 && ok.gcl <= 1e-12,
        format!("SW continuity {:.2e} (1e-9), GCL {:.2e} (1e-12)", ok.cont, ok.gcl),
    );
    for (name, r) in [("SW", &ok), ("SWN", &dropped)] {
        check(
            &mut fails,
            "X0",
            r.angle / pitch >= 1.0 && r.non_orth <= 70.0,
            format!(
                "{name}: {:.2} stator pitches (>= 1), non-orthogonality {:.2} deg (70)",
                r.angle / pitch,
                r.non_orth
            ),
        );
    }
    assert!(fails.is_empty(), "{fails:?}");
}
