//! F-1047 (ADR 1286): BDF2 on the sliding mesh (`rcfd_fv::pimple::sliding_bdf2`). Checks U1 to U5 (uniform flow, the
//! three-level mesh flux, the projected oldest flux), O1 to O3 (the order in time of a laminar rotor), V1 (the first step is
//! the Euler step), W1 (the walls of the rotor) and the library part of R1 (refusals). Limits as registered in ADR 1286
//! before this code ran; each test prints its numbers and `met` or `MISSED` before its assertion.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::FixedValue;
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::motion_mesh::{step_explicit, Prescribed, SlidingJoin, SlidingPair};
use rcfd_fv::pimple::sliding_bdf2::SlidingHistory;
use rcfd_fv::pimple::{PimpleSettings, PimpleSolver};
use rcfd_fv::sliding::{rotor_wall_conditions, sliding_step, PartCoupling};
use rcfd_fv::sliding_periodic::{periodic_rotor_wall_conditions, periodic_sliding_step};
use rcfd_fv::{FvGeometry, Profile, ScalarField, VectorField};
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::{annulus_3d, annulus_3d_sector, annulus_sector, cylinder_ogrid, Grading};
use rcfd_mesh::sliding::{SlidingInterface, SlidingMesh};
use rcfd_mesh::sliding_periodic::{PeriodicSlidingInterface, PeriodicSlidingMesh};
use rcfd_mesh::Mesh;
use std::f64::consts::{FRAC_PI_3, TAU};
use std::sync::Arc;

const Z: Vec3 = [0.0, 0.0, 1.0];
const TIGHT: SolveControl = SolveControl {
    tol_abs: 1e-16,
    tol_rel: 1e-13,
    max_iter: 5000,
};
/// The pattern of the nodes of the two sides repeats every `Q`.
const Q: f64 = TAU / 720.0;
const EULER: TimeScheme = TimeScheme::ImplicitEuler;
const BDF2: TimeScheme = TimeScheme::Bdf2;

fn settings(nu: f64, scheme: TimeScheme) -> PimpleSettings {
    let mut st = PimpleSettings::pimple(nu, 3);
    st.convection = ConvScheme::Central;
    st.non_orth_correctors = 2;
    st.momentum_solver = TIGHT;
    st.pressure_solver = TIGHT;
    st.alpha_u = 1.0;
    st.alpha_p = 1.0;
    st.time_scheme = scheme;
    st
}

fn annulus() -> SlidingInterface {
    let a = cylinder_ogrid(144, 8, 1.0, 1.5, Grading::Uniform, 0.1).unwrap();
    let b = cylinder_ogrid(120, 8, 1.5, 2.0, Grading::Uniform, 0.1).unwrap();
    SlidingInterface::cylindrical(a, "farfield", b, "cylinder", vec3::ZERO, Z, 1e-8).unwrap()
}

fn annulus3() -> SlidingInterface {
    let a = annulus_3d(48, 4, 2, 1.0, 1.5, 0.4, 0.0, Grading::Uniform).unwrap();
    let b = annulus_3d(40, 4, 3, 1.5, 2.0, 0.4, 0.0, Grading::Uniform).unwrap();
    SlidingInterface::cylindrical(a, "outer", b, "inner", vec3::ZERO, Z, 1e-8).unwrap()
}

fn sector() -> PeriodicSlidingInterface {
    let a = annulus_sector(24, 8, 1.0, 1.5, FRAC_PI_3, Grading::Uniform, 0.1).unwrap();
    let b = annulus_sector(20, 8, 1.5, 2.0, FRAC_PI_3, Grading::Uniform, 0.1).unwrap();
    PeriodicSlidingInterface::sector(a, "outer", b, "inner", vec3::ZERO, Z, FRAC_PI_3, 1e-8).unwrap()
}

fn sector3() -> PeriodicSlidingInterface {
    let a = annulus_3d_sector(12, 4, 2, 1.0, 1.5, 0.4, FRAC_PI_3, Grading::Uniform).unwrap();
    let b = annulus_3d_sector(10, 4, 3, 1.5, 2.0, 0.4, FRAC_PI_3, Grading::Uniform).unwrap();
    PeriodicSlidingInterface::sector(a, "outer", b, "inner", vec3::ZERO, Z, FRAC_PI_3, 1e-8).unwrap()
}

fn geom_of(m: &Mesh) -> Arc<FvGeometry> {
    Arc::new(FvGeometry::new(Arc::new(m.clone())).unwrap())
}

fn per_face(g: &FvGeometry, patch: &str, v: impl Fn(Vec3) -> Vec3) -> Box<FixedValue> {
    let cf = g.mesh.face_centres();
    let faces = g.mesh.patch(patch).unwrap().faces();
    Box::new(FixedValue(Profile::PerFace(faces.map(|f| v(cf[f])).collect())))
}

/// NaN counts as infinite.
fn worst(m: &mut f64, x: f64) {
    *m = if x.is_nan() { f64::INFINITY } else { m.max(x) };
}

fn met(id: &str, ok: bool, what: String) -> bool {
    println!("{id}: {what} -> {}", if ok { "met" } else { "MISSED" });
    ok
}

// ---------------------------------------------------------------- U: uniform flow

enum Pair {
    Annulus(SlidingInterface, SlidingMesh),
    Sector(PeriodicSlidingInterface, PeriodicSlidingMesh),
}

/// `max_c abs(sum_f sigma x)`.
fn cell_sums(m: &Mesh, x: &[f64]) -> Vec<f64> {
    let mut s = vec![0.0; m.n_cells()];
    for (f, x) in x.iter().enumerate() {
        s[m.owner()[f]] += x;
        if f < m.n_internal_faces() {
            s[m.neighbour()[f]] -= x;
        }
    }
    s
}

/// The faces that turn with the rotor, with their mesh flux.
fn rotor_faces(m: &[f64], on: impl Fn(usize) -> bool) -> Vec<(usize, f64)> {
    m.iter().copied().enumerate().filter(|x| on(x.0)).collect()
}

fn uniform_flow(name: &str, mut pair: Pair, u0: Vec3) -> bool {
    let g = match &pair {
        Pair::Annulus(_, cur) => geom_of(&cur.mesh),
        Pair::Sector(_, cur) => geom_of(&cur.mesh),
    };
    let mut u = VectorField::uniform("U", &g, u0);
    for p in g.mesh.patches() {
        // a wrap patch may have no face
        if p.kind != rcfd_mesh::PatchKind::Cyclic && !g.empty[p.start] {
            u.set_bc(&g, &p.name, Box::new(FixedValue::vector(u0))).unwrap();
        }
    }
    let p = ScalarField::uniform("p", &g, 0.0);
    let mut s = PimpleSolver::new(g, u, p, settings(0.01, BDF2));
    let mut history = SlidingHistory::new();
    let (mut angle, mut images, mut three) = (0.0, 0, 0);
    let (mut eu, mut ep, mut gcl, mut div, mut em) = (0.0, 0.0, 0.0, 0.0, 0.0);
    let mut s0 = 0.0;
    let mut before: Option<(f64, Vec<f64>)> = None;
    for n in 0..24 {
        let dt = 0.022 * [1.0, 0.5, 1.5][n % 3];
        let turn = dt * [2.0, 3.0, 2.5, 1.5][n % 4];
        angle += turn;
        let v0 = s.geom.mesh.cell_volumes().to_vec();
        let (geom, m1, m3, older) = match &mut pair {
            Pair::Annulus(iface, cur) => {
                let new = iface.mesh_at(angle).unwrap();
                let mut st = sliding_step(&s.geom, cur, &new, &s.phi, &s.u.values, dt).unwrap();
                let m1 = rotor_faces(&st.mesh_flux, |f| new.is_rotor_face(f));
                let rule = PartCoupling::LargestTarget;
                let older = history.annulus(&s, cur, &new, &mut st, rule, dt).unwrap();
                let data = (st.geom.clone(), m1, st.mesh_flux.clone(), older.clone());
                s.step_sliding_bdf2(dt, st, older, Vec::new()).unwrap();
                *cur = new;
                data
            }
            Pair::Sector(iface, cur) => {
                let new = iface.mesh_turned(angle).unwrap();
                let mut st = periodic_sliding_step(&s.geom, cur, &new, &s.phi, &s.u.values, dt).unwrap();
                let m1 = rotor_faces(&st.mesh_flux, |f| new.is_rotor_face(f));
                images += st.images;
                let older = history.sector(&s, cur, &new, &mut st, PartCoupling::Off, dt).unwrap();
                let data = (st.geom.clone(), m1, st.mesh_flux.clone(), older.clone());
                s.step_sliding_periodic_bdf2(dt, st, older, Vec::new()).unwrap();
                *cur = new;
                data
            }
        };
        history.accept();
        let s1 = turn.sin() / dt;
        if let (Some(o), Some((dt_old, v00))) = (&older, &before) {
            three += 1;
            let r = dt / dt_old;
            let (c0, c1, c2) = ((1.0 + 2.0 * r) / (1.0 + r), 1.0 + r, r * r / (1.0 + r));
            let top = m1.iter().fold(0.0f64, |a, x| a.max(x.1.abs()));
            for (f, m) in &m1 {
                worst(&mut em, (m3[*f] - m * (c0 * s1 - c2 / r * s0) / s1).abs() / top);
            }
            let v1 = geom.mesh.cell_volumes();
            let mean = v1.iter().sum::<f64>() / v1.len() as f64;
            for (c, x) in cell_sums(&geom.mesh, &m3).iter().enumerate() {
                worst(
                    &mut gcl,
                    (x * dt - (c0 * v1[c] - c1 * v0[c] + c2 * v00[c])).abs() / mean,
                );
            }
            let areas = geom.mesh.face_area_vectors().iter().map(|s| vec3::norm(*s));
            let top = areas.fold(0.0, f64::max);
            for x in cell_sums(&geom.mesh, &o.phi) {
                worst(&mut div, x.abs() / top);
            }
        }
        s0 = s1;
        before = Some((dt, v0));
        let mean = s.p.values.iter().sum::<f64>() / s.p.values.len() as f64;
        s.p.values.iter().for_each(|p| worst(&mut ep, (p - mean).abs()));
        for v in &s.u.values {
            worst(&mut eu, vec3::norm(vec3::sub(*v, u0)));
        }
    }
    assert_eq!(three, 23, "{name}: three-level steps");
    if matches!(pair, Pair::Sector(..)) {
        assert_eq!(images, 1, "{name}: one re-imaging");
    }
    let mut ok = met("U1", eu <= 1e-10, format!("{name}: velocity {eu:.2e} (1e-10)"));
    ok &= met("U2", ep <= 1e-10, format!("{name}: pressure {ep:.2e} (1e-10)"));
    ok &= met("U3", gcl <= 1e-12, format!("{name}: three-level GCL {gcl:.2e} (1e-12)"));
    ok &= met("U4", div <= 1e-10, format!("{name}: oldest flux {div:.2e} (1e-10)"));
    ok & met(
        "U5",
        em <= 1e-12,
        format!("{name}: mesh flux of the rotor {em:.2e} (1e-12)"),
    )
}

#[test]
fn u_uniform_flow_stays_uniform() {
    let (a, b, c) = (annulus(), annulus3(), sector3());
    let (ma, mb, mc) = (
        a.mesh_at(0.0).unwrap(),
        b.mesh_at(0.0).unwrap(),
        c.mesh_turned(0.0).unwrap(),
    );
    let mut ok = uniform_flow("annulus", Pair::Annulus(a, ma), [1.0, 0.5, 0.0]);
    ok &= uniform_flow("3-D annulus", Pair::Annulus(b, mb), [1.0, 0.5, 0.3]);
    ok &= uniform_flow("3-D sector", Pair::Sector(c, mc), Z);
    assert!(ok);
}

// ---------------------------------------------------------------- O: the order case

const OMEGA: f64 = 2.0;

/// The steady flow between the cylinders and the field of the stream function `0.03 q^2 sin(3 theta)`.
fn start(x: Vec3) -> Vec3 {
    let (r, t) = (x[0].hypot(x[1]), x[1].atan2(x[0]));
    let q = (r * r - 1.0) * (4.0 - r * r);
    let ur = 0.09 * q * q / r * (3.0 * t).cos();
    let ut = OMEGA * (4.0 / (3.0 * r) - r / 3.0) - 0.12 * q * r * (5.0 - 2.0 * r * r) * (3.0 * t).sin();
    [ur * t.cos() - ut * t.sin(), ur * t.sin() + ut * t.cos(), 0.0]
}

/// The rotor's walls `wall` turn from the angle `psi` at `OMEGA`.
fn rotor(pair: SlidingPair, wall: &str, outer: &str, scheme: TimeScheme) -> (PimpleSolver, SlidingJoin) {
    let mut join = SlidingJoin::new(pair, vec![wall.to_string()], false, 1.0, 0.01);
    join.set_bdf2(scheme == BDF2).unwrap();
    let g = geom_of(join.mesh());
    let mut u = VectorField::from_fn("U", &g, start);
    u.set_bc(&g, wall, per_face(&g, wall, |x| vec3::scale(vec3::cross(Z, x), OMEGA)))
        .unwrap();
    u.set_bc(&g, outer, Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    let p = ScalarField::uniform("p", &g, 0.0);
    (PimpleSolver::new(g, u, p, settings(0.01, scheme)), join)
}

fn source(psi: f64) -> Prescribed {
    Prescribed::new(
        vec3::ZERO,
        Z,
        Box::new(move |t| psi + OMEGA * t),
        Box::new(|_| vec3::ZERO),
    )
}

/// The velocity after 128 `Q` in steps of `m Q`.
fn order_run(m: f64, scheme: TimeScheme) -> Vec<Vec3> {
    let iface = annulus();
    let cur = iface.mesh_at(0.25 * Q).unwrap();
    let (mut s, mut join) = rotor(SlidingPair::Annulus { iface, cur }, "cylinder", "farfield", scheme);
    let mut src = source(0.25 * Q);
    for _ in 0..(128.0 / m) as usize {
        step_explicit(&mut src, &mut join, &mut s, m * Q / OMEGA).unwrap();
    }
    s.u.values
}

/// Root mean square and largest difference.
fn distance(a: &[Vec3], b: &[Vec3]) -> (f64, f64) {
    let d: Vec<f64> = a.iter().zip(b).map(|(a, b)| vec3::norm(vec3::sub(*a, *b))).collect();
    let mut top = 0.0;
    d.iter().for_each(|x| worst(&mut top, *x));
    ((d.iter().map(|x| x * x).sum::<f64>() / d.len() as f64).sqrt(), top)
}

#[test]
fn o_order_in_time_of_a_laminar_rotor() {
    let e = [BDF2, EULER].map(|scheme| {
        let reference = order_run(0.5, scheme);
        let e = [4.0, 2.0].map(|m| distance(&order_run(m, scheme), &reference));
        println!(
            "{scheme:?}: rms {:.4e}, {:.4e}, ratio {:.3}; largest {:.4e}, {:.4e}, ratio {:.3}",
            e[0].0,
            e[1].0,
            e[0].0 / e[1].0,
            e[0].1,
            e[1].1,
            e[0].1 / e[1].1
        );
        e
    });
    let (b, i) = (e[0][0].0 / e[0][1].0, e[1][0].0 / e[1][1].0);
    let mut ok = met("O1", b >= 3.5, format!("BDF2 ratio {b:.3} (at least 3.5)"));
    println!("O2: Euler ratio {i:.3} (recorded)");
    let part = e[0][0].0 / e[1][0].0;
    ok &= met(
        "O3",
        part < 1.0,
        format!("BDF2 error over Euler's at 4q: {part:.3} (below 1)"),
    );
    assert!(ok);
}

// ---------------------------------------------------------------- V1: the first step

#[test]
fn v1_the_first_step_is_the_euler_step() {
    let bits = |s: &PimpleSolver| -> Vec<u64> {
        let u = s.u.values.iter().flatten();
        u.chain(&s.p.values).chain(&s.phi).map(|x| x.to_bits()).collect()
    };
    for on_sector in [false, true] {
        let after = |steps: usize| {
            [BDF2, EULER].map(|scheme| {
                let (pair, wall, outer) = if on_sector {
                    let iface = sector();
                    let cur = iface.mesh_turned(0.25 * Q).unwrap();
                    let coupled = false;
                    (SlidingPair::Sector { iface, cur, coupled }, "inner", "outer")
                } else {
                    let iface = annulus();
                    let cur = iface.mesh_at(0.25 * Q).unwrap();
                    (SlidingPair::Annulus { iface, cur }, "cylinder", "farfield")
                };
                let (mut s, mut join) = rotor(pair, wall, outer, scheme);
                let mut src = source(0.25 * Q);
                for _ in 0..steps {
                    step_explicit(&mut src, &mut join, &mut s, 0.01).unwrap();
                }
                bits(&s)
            })
        };
        let [b, e] = after(1);
        assert!(met("V1", b == e, format!("sector {on_sector}: bits of step 1")));
        let [b, e] = after(2);
        assert_ne!(b, e, "sector {on_sector}: step 2 is not an Euler step");
    }
}

/// The same after Euler steps, when the solver already holds an older velocity (added after the run, ADR 1286 addendum).
#[test]
fn v1_the_first_step_after_euler_steps_is_the_euler_step() {
    let after = |steps: usize| {
        [BDF2, EULER].map(|scheme| {
            let iface = annulus();
            let cur = iface.mesh_at(0.25 * Q).unwrap();
            let pair = SlidingPair::Annulus { iface, cur };
            let (mut s, mut join) = rotor(pair, "cylinder", "farfield", EULER);
            let mut src = source(0.25 * Q);
            for n in 0..3 + steps {
                if n == 3 {
                    join.set_bdf2(scheme == BDF2).unwrap();
                    s.settings.time_scheme = scheme;
                }
                step_explicit(&mut src, &mut join, &mut s, 0.01).unwrap();
            }
            s.u.values
        })
    };
    let [b, e] = after(1);
    assert!(b == e, "the first step after the switch");
    let [b, e] = after(2);
    assert!(b != e, "the second step after the switch");
}

// ---------------------------------------------------------------- W1: the walls of the rotor

#[test]
fn w1_wall_gradient_of_a_turning_cylinder() {
    let dt = 0.01;
    let a = OMEGA * dt;
    let mut ok = true;
    for on_sector in [false, true] {
        let start_angle = if on_sector { FRAC_PI_3 - 3.5 * a } else { 0.25 * Q };
        let wall = if on_sector { "inner" } else { "cylinder" };
        let walls = [wall.to_string()];
        let mut pair = if on_sector {
            let i = sector();
            let m = i.mesh_turned(start_angle).unwrap();
            Pair::Sector(i, m)
        } else {
            let i = annulus();
            let m = i.mesh_at(start_angle).unwrap();
            Pair::Annulus(i, m)
        };
        let g = match &pair {
            Pair::Annulus(_, m) => geom_of(&m.mesh),
            Pair::Sector(_, m) => geom_of(&m.mesh),
        };
        let mut u = VectorField::from_fn("U", &g, start);
        let rigid = |x| vec3::scale(vec3::cross(Z, x), OMEGA);
        u.set_bc(&g, wall, per_face(&g, wall, rigid)).unwrap();
        let outer = if on_sector { "outer" } else { "farfield" };
        u.set_bc(&g, outer, Box::new(FixedValue::vector([0.0; 3]))).unwrap();
        let p = ScalarField::uniform("p", &g, 0.0);
        let mut s = PimpleSolver::new(g, u, p, settings(0.01, BDF2));
        let mut history = SlidingHistory::new();
        let (mut e, mut images, mut seen) = (0.0, 0, 0);
        for n in 1..=6 {
            let angle = start_angle + n as f64 * a;
            let g = s.geom.clone();
            let mut check = |geom: &FvGeometry, dpdn: &[f64]| {
                seen += 1;
                let (sf, cf) = (geom.mesh.face_area_vectors(), geom.mesh.face_centres());
                for f in geom.mesh.patch(wall).unwrap().faces() {
                    let r = [cf[f][0], cf[f][1], 0.0];
                    let side = vec3::dot(vec3::unit(sf[f]), vec3::unit(r)).signum();
                    let exact = side * OMEGA * vec3::norm(r) * (2.0 * a.sin() - 0.5 * (2.0 * a).sin()) / dt;
                    worst(&mut e, (dpdn[f - geom.n_internal] / exact - 1.0).abs());
                }
            };
            match &mut pair {
                Pair::Annulus(iface, cur) => {
                    let new = iface.mesh_at(angle).unwrap();
                    let mut st = sliding_step(&s.geom, cur, &new, &s.phi, &s.u.values, dt).unwrap();
                    let rule = PartCoupling::LargestTarget;
                    let older = history.annulus(&s, cur, &new, &mut st, rule, dt).unwrap();
                    let mut dpdn = rotor_wall_conditions(&mut s.u, &st, &g, &new, &walls, OMEGA, dt).unwrap();
                    if let Some(o) = &older {
                        o.wall_gradients(&s.u, &st.geom, &walls, &mut dpdn).unwrap();
                        check(&st.geom, &dpdn);
                    }
                    s.step_sliding_bdf2(dt, st, older, dpdn).unwrap();
                    *cur = new;
                }
                Pair::Sector(iface, cur) => {
                    let new = iface.mesh_turned(angle).unwrap();
                    let mut st = periodic_sliding_step(&s.geom, cur, &new, &s.phi, &s.u.values, dt).unwrap();
                    images += st.images;
                    let older = history.sector(&s, cur, &new, &mut st, PartCoupling::Off, dt).unwrap();
                    let mut dpdn = periodic_rotor_wall_conditions(&mut s.u, &st, &g, &new, &walls, OMEGA, dt).unwrap();
                    if let Some(o) = &older {
                        o.wall_gradients(&s.u, &st.geom, &walls, &mut dpdn).unwrap();
                        check(&st.geom, &dpdn);
                    }
                    s.step_sliding_periodic_bdf2(dt, st, older, dpdn).unwrap();
                    *cur = new;
                }
            }
            history.accept();
        }
        assert_eq!((seen, images), (5, i64::from(on_sector)));
        ok &= met("W1", e <= 1e-9, format!("sector {on_sector}: dp/dn {e:.2e} (1e-9)"));
    }
    assert!(ok);
}

// ---------------------------------------------------------------- R1: refusals of the library

#[test]
fn r1_refusals_leave_the_solver_unchanged() {
    let iface = annulus();
    let cur = iface.mesh_at(0.25 * Q).unwrap();
    let new = iface.mesh_at(1.25 * Q).unwrap();
    let join = |iface, cur| SlidingJoin::new(SlidingPair::Annulus { iface, cur }, Vec::new(), true, 1.0, 0.01);
    let shaft = join(annulus(), cur.clone())
        .with_shaft_walls(vec!["farfield".into()])
        .set_bdf2(true);
    let turning = join(annulus(), cur.clone())
        .with_turning_walls(vec![("farfield".into(), vec3::ZERO, Z, 1.0)])
        .set_bdf2(true);
    let inlet = join(annulus(), cur.clone())
        .with_radial_inlet(Some(("cylinder".into(), 1.0)))
        .set_bdf2(true);
    assert!(shaft.is_err() && turning.is_err() && inlet.is_err());
    let pair = SlidingPair::Annulus {
        iface,
        cur: cur.clone(),
    };
    let (mut s, _) = rotor(pair, "cylinder", "farfield", BDF2);
    let before = (s.u.values.clone(), s.phi.clone(), s.time);
    let st = sliding_step(&s.geom, &cur, &new, &s.phi, &s.u.values, 0.01).unwrap();
    let plain = s.step_sliding(0.01, st.clone(), Vec::new());
    s.settings.time_scheme = TimeScheme::Bdf2Bounded;
    let bounded = s.step_sliding_bdf2(0.01, st.clone(), None, Vec::new());
    s.settings.time_scheme = EULER;
    let euler = s.step_sliding_bdf2(0.01, st.clone(), None, Vec::new());
    s.settings.time_scheme = BDF2;
    s.settings.fractional = Some(rcfd_fv::pimple::fractional::FractionalSettings {
        incremental: true,
        kim_moin: true,
    });
    let fractional = s.step_sliding_bdf2(0.01, st, None, Vec::new());
    for r in [plain, bounded, euler, fractional] {
        println!("R1: {:?}", r.as_ref().err());
        assert!(r.is_err());
    }
    assert!(before == (s.u.values.clone(), s.phi.clone(), s.time));
}
