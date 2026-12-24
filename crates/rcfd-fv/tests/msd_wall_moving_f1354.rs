//! F-1354 (ADR 1432): the mass-spring-damper wall of the compressible solver on a moving mesh. G the wall on a mesh that
//! moves uniformly with the gas against the fixed mesh, F plates that stay where they are while their faces shake, B the
//! limits in which the ALE step with a wall is another step, R what is refused. Units: density, sound speed and `rho c` of
//! the gas at rest are 1. Limits are the registered ones of ADR 1432.

use rcfd_fv::compressible::{CompBc, CompSettings, CompressibleSolver, Gas, Prim, RkScheme};
use rcfd_fv::compressible_bc::{MsdWall, MsdWallFrame};
use rcfd_fv::sponge::{Sponge, SpongeForm, SpongeFrame, SpongeLayer};
use rcfd_fv::FvGeometry;
use rcfd_mesh::gen::box_2d;
use rcfd_mesh::motion::moved_mesh;
use rcfd_mesh::Mesh;
use std::f64::consts::PI;
use std::sync::Arc;

const AIR: Gas = Gas { gamma: 1.4 };
const P0: f64 = 1.0 / 1.4;
const SCHEMES: [RkScheme; 3] = [RkScheme::Euler, RkScheme::Rk2, RkScheme::Rk3];

type V3 = [f64; 3];

fn add(a: V3, b: V3, s: f64) -> V3 {
    std::array::from_fn(|k| a[k] + s * b[k])
}

fn still(u: V3) -> Prim {
    Prim { rho: 1.0, u, p: P0 }
}

/// The exact isentropic simple wave with the pressure `P0 + dp` running along `+x` in a gas that moves with `v`.
fn wave(dp: f64, v: V3) -> Prim {
    let r = (P0 + dp) / P0;
    Prim {
        rho: r.powf(1.0 / 1.4),
        u: add(v, [5.0 * (r.powf(0.4 / 2.8) - 1.0), 0.0, 0.0], 1.0),
        p: P0 + dp,
    }
}

fn settings(rk: RkScheme) -> CompSettings {
    let d = CompSettings::default();
    CompSettings {
        rk,
        limiter: if rk == RkScheme::Euler { None } else { d.limiter },
        ..d
    }
}

fn geom(m: Mesh) -> FvGeometry {
    FvGeometry::new(Arc::new(m)).unwrap()
}

fn moved(m: &Mesh, f: impl Fn(V3) -> V3) -> FvGeometry {
    geom(moved_mesh(m, m.points().iter().map(|&p| f(p)).collect()).unwrap())
}

/// A layer in front of `xmin` (at x = 0) with the front at `front`.
fn left_layer(front: f64, rate_max: f64) -> SpongeLayer {
    SpongeLayer {
        origin: [front, 0.0, 0.0],
        normal: [-1.0, 0.0, 0.0],
        thickness: front,
        rate_max,
        exponent: 2.0,
    }
}

fn plain(s: &CompressibleSolver, l: &SpongeLayer, u: V3) -> Sponge {
    Sponge {
        reference: still(u),
        rate: l.rates(&s.geom).unwrap(),
        form: SpongeForm::Plain,
    }
}

/// Set-up G; the largest difference over density, velocity, pressure, `xi` and `v`. `lab` keeps the reference of the sponge
/// at rest in the moving run (the control G0).
fn galilean(rk: RkScheme, with_sponge: bool, lab: bool) -> f64 {
    const V: V3 = [0.2, 0.1, 0.0];
    let mesh = box_2d(120, 1, 1.2, 0.01, false, false).unwrap();
    let wall = MsdWall {
        p: P0,
        r: 0.5,
        m: 0.1,
        k: 5.0,
    };
    let start = |v: V3, reference: V3| {
        let init = |x: V3| wave(1e-3 * P0 * (-((x[0] - 0.6) / 0.1).powi(2)).exp(), v);
        let mut s = CompressibleSolver::new(geom(mesh.clone()), AIR, settings(rk), init).unwrap();
        s.set_bc("xmin", CompBc::Fixed(still(v))).unwrap();
        s.set_msd_wall("xmax", Some(wall)).unwrap();
        s.set_msd_wall_frame(MsdWallFrame::AttachedToMesh);
        if with_sponge {
            let sp = plain(&s, &left_layer(0.3, 40.0), reference);
            s.set_sponge_with_walls(sp).unwrap();
            s.set_sponge_frame(SpongeFrame::AttachedToMesh);
        }
        s
    };
    let mut a = start([0.0; 3], [0.0; 3]);
    let mut b = start(V, if lab { [0.0; 3] } else { V });
    while a.time < 1.5 {
        let dt = a.max_dt().min(b.max_dt());
        a.step(dt).unwrap();
        let t = b.time + dt;
        b.step_ale(moved(&mesh, |p| add(p, V, t)), dt).unwrap();
    }
    let mut d = 0.0f64;
    for (p, q) in a.primitives().iter().zip(b.primitives()) {
        d = d.max((p.rho - q.rho).abs()).max((p.p - q.p).abs());
        for k in 0..3 {
            d = d.max((p.u[k] - (q.u[k] - V[k])).abs());
        }
    }
    let (x, y) = (a.msd_wall_state("xmax").unwrap(), b.msd_wall_state("xmax").unwrap());
    assert!(x[0][0].abs() > 1e-6, "G: the wall did not move");
    for (x, y) in x.iter().zip(&y) {
        d = d.max((x[0] - y[0]).abs()).max((x[1] - y[1]).abs());
    }
    d
}

/// G and G0.
#[test]
fn g_uniform_motion_with_the_gas_is_the_fixed_mesh() {
    let mut worst = 0.0f64;
    for rk in SCHEMES {
        for with_sponge in [false, true] {
            let d = galilean(rk, with_sponge, false);
            println!("G {rk:?}, sponge {with_sponge}: largest difference {d:.2e} (<= 1e-12)");
            worst = worst.max(d);
        }
    }
    let d0 = galilean(RkScheme::Rk3, true, true);
    println!("G0 reference of the sponge at rest in the lab: {d0:.2e} (>= 1e-9)");
    assert!(worst <= 1e-12, "G {worst}");
    assert!(d0 >= 1e-9, "G0 {d0}");
}

/// F: heavy plates without spring and damper stay in the lab while the mesh shakes.
#[test]
fn f_a_free_plate_does_not_follow_its_face() {
    let mesh = box_2d(24, 1, 1.2, 0.05, false, false).unwrap();
    let wall = MsdWall {
        p: P0,
        r: 0.0,
        m: 1e12,
        k: 0.0,
    };
    let mut s = CompressibleSolver::new(geom(mesh.clone()), AIR, CompSettings::default(), |_| still([0.0; 3])).unwrap();
    for p in ["xmin", "xmax"] {
        s.set_msd_wall(p, Some(wall)).unwrap();
    }
    s.set_msd_wall_frame(MsdWallFrame::AttachedToMesh);
    let x = |t: f64| 0.05 * (1.0 - (4.0 * t).cos());
    let dt = 5e-3;
    let (mut worst, mut top) = (0.0f64, 0.0f64);
    for i in 1..=200 {
        let t = i as f64 * dt;
        s.step_ale(moved(&mesh, |p| add(p, [1.0, 0.0, 0.0], x(t))), dt).unwrap();
        let lag = x(t) - i as f64 * x(dt);
        for (p, nx) in [("xmin", -1.0), ("xmax", 1.0)] {
            let xi = s.msd_wall_state(p).unwrap()[0][0];
            worst = worst.max((xi + nx * lag).abs());
            top = top.max(xi.abs());
        }
    }
    println!("F: largest displacement {top:.3e}, largest difference {worst:.2e} (<= 1e-12)");
    assert!(top > 0.05 && worst <= 1e-12, "F {top} {worst}");
}

/// The deformation of set-up U of ADR 0207 (a copy of `u_motion` of `sponge_f341.rs`).
fn u_motion(p: V3, t: f64) -> V3 {
    let (s1, s2) = ((2.0 * PI * t).sin(), (4.0 * PI * t).sin());
    let bump = 0.01 * s1 * (PI * p[0] / 1.2).sin() * (PI * p[1] / 0.8).sin();
    let q = [p[0] + bump, p[1] + bump];
    let (cx, cy) = (0.6, 0.4);
    let d = [(1.0 + 0.03 * s1) * (q[0] - cx), (1.0 + 0.02 * s2) * (q[1] - cy)];
    let th = 0.05 * s1;
    let (c, s) = (th.cos(), th.sin());
    [
        cx + c * d[0] - s * d[1] + 0.02 * s1,
        cy + s * d[0] + c * d[1] + 0.01 * s2,
        p[2],
    ]
}

fn bits(s: &CompressibleSolver) -> Vec<u64> {
    s.u.iter().flat_map(|c| c.iter().map(|x| x.to_bits())).collect()
}

/// B1: a sponge that does nothing beside a wall, and a wall that is the impedance boundary, on a deforming mesh.
#[test]
fn b1_the_ale_step_with_a_wall_in_its_limits() {
    let mesh = box_2d(12, 8, 1.2, 0.8, false, false).unwrap();
    let start = |rk: RkScheme| {
        let init = |x: V3| {
            let r2 = (x[0] - 0.8).powi(2) + (x[1] - 0.4).powi(2);
            wave(1e-2 * P0 * (-r2 / 0.04).exp(), [0.0; 3])
        };
        let mut s = CompressibleSolver::new(geom(mesh.clone()), AIR, settings(rk), init).unwrap();
        s.set_msd_wall_frame(MsdWallFrame::AttachedToMesh);
        s.set_sponge_frame(SpongeFrame::AttachedToMesh);
        s
    };
    let run = |a: &mut CompressibleSolver, b: &mut CompressibleSolver, what: &str| {
        for step in 0..100 {
            let (da, db) = (a.max_dt_ale(), b.max_dt_ale());
            assert_eq!(da.to_bits(), db.to_bits(), "{what}: step {step}");
            let t = a.time + da;
            a.step_ale(moved(&mesh, |p| u_motion(p, t)), da).unwrap();
            b.step_ale(moved(&mesh, |p| u_motion(p, t)), da).unwrap();
        }
        assert!(bits(a) == bits(b), "{what}: the states differ");
    };
    let wall = MsdWall {
        p: P0,
        r: 0.5,
        m: 0.3,
        k: 50.0,
    };
    let damper = MsdWall {
        p: P0,
        r: 3.0,
        m: 0.0,
        k: 0.0,
    };
    for rk in SCHEMES {
        let (mut a, mut b) = (start(rk), start(rk));
        a.set_msd_wall("xmax", Some(wall)).unwrap();
        b.set_msd_wall("xmax", Some(wall)).unwrap();
        let nothing = plain(&a, &left_layer(0.5, 0.0), [0.0; 3]);
        a.set_sponge_with_walls(nothing).unwrap();
        run(&mut a, &mut b, &format!("B1 {rk:?}, sponge of rate 0"));
        let x = a.msd_wall_state("xmax").unwrap();
        assert_eq!(x, b.msd_wall_state("xmax").unwrap());
        assert!(x[0][0] != 0.0);
        for with_sponge in [false, true] {
            let (mut a, mut b) = (start(rk), start(rk));
            a.set_msd_wall("xmax", Some(damper)).unwrap();
            b.set_bc("xmax", CompBc::Impedance { p: P0, z: 3.0 }).unwrap();
            if with_sponge {
                let sp = plain(&a, &left_layer(0.5, 5.0), [0.0; 3]);
                a.set_sponge_with_walls(sp.clone()).unwrap();
                b.set_sponge(Some(sp)).unwrap();
            }
            run(
                &mut a,
                &mut b,
                &format!("B1 {rk:?}, damper against impedance, sponge {with_sponge}"),
            );
        }
    }
    println!("B1: 3 schemes, 3 pairs, 100 steps, bit-identical");
}

/// B2: `step_ale` on a mesh that does not move against `step`; B3: the wall's limit in `max_dt_moving`.
#[test]
fn b2_b3_a_mesh_at_rest_and_the_step_limit() {
    let mesh = box_2d(120, 1, 1.2, 0.01, false, false).unwrap();
    let start = |k: f64| {
        let init = |x: V3| wave(1e-3 * P0 * (-((x[0] - 0.9) / 0.1).powi(2)).exp(), [0.0; 3]);
        let mut s = CompressibleSolver::new(geom(mesh.clone()), AIR, CompSettings::default(), init).unwrap();
        let wall = MsdWall {
            p: P0,
            r: 0.5,
            m: if k > 100.0 { 0.0 } else { 0.1 },
            k,
        };
        s.set_msd_wall("xmax", Some(wall)).unwrap();
        s.set_msd_wall_frame(MsdWallFrame::AttachedToMesh);
        s
    };
    let (mut a, mut b) = (start(5.0), start(5.0));
    for _ in 0..200 {
        let dt = a.max_dt();
        a.step(dt).unwrap();
        b.step_ale(geom(mesh.clone()), dt).unwrap();
    }
    let mut d = 0.0f64;
    for (p, q) in a.primitives().iter().zip(b.primitives()) {
        d = d
            .max((p.rho - q.rho).abs())
            .max((p.p - q.p).abs())
            .max((p.u[0] - q.u[0]).abs());
    }
    let (x, y) = (
        a.msd_wall_state("xmax").unwrap()[0],
        b.msd_wall_state("xmax").unwrap()[0],
    );
    assert!(x[0].abs() > 1e-6);
    d = d.max((x[0] - y[0]).abs()).max((x[1] - y[1]).abs());
    println!("B2: largest difference {d:.2e} (<= 1e-12)");
    assert!(d <= 1e-12, "B2 {d}");

    let mut s = start(1e4);
    let still = vec![0.0; s.geom.mesh.n_faces()];
    let (dt, lim) = (s.max_dt_moving(&still).unwrap(), s.msd_dt_limit());
    s.set_msd_wall("xmax", None).unwrap();
    let free = s.max_dt_moving(&still).unwrap();
    println!("B3: max_dt_moving {dt:.3e}, limit of the wall {lim:.3e}, CFL step {free:.3e}");
    assert!(dt == lim && lim < free, "B3");
}

/// R: the refusals leave the solver as it was.
#[test]
fn r_refusals() {
    let mesh = box_2d(12, 2, 1.2, 0.2, false, false).unwrap();
    let mut s = CompressibleSolver::new(geom(mesh.clone()), AIR, CompSettings::default(), |_| still([0.0; 3])).unwrap();
    let wall = MsdWall {
        p: P0,
        r: 0.5,
        m: 0.1,
        k: 5.0,
    };
    s.set_msd_wall("xmax", Some(wall)).unwrap();
    assert_eq!(s.msd_wall_frame(), MsdWallFrame::StaticMesh);
    let dt = s.max_dt();
    let next = || moved(&mesh, |p| add(p, [1.0, 0.0, 0.0], 0.1 * dt));
    let before = bits(&s);
    let refused = |s: &mut CompressibleSolver, g: FvGeometry, dt: f64, what: &str, text: &str| {
        let e = s.step_ale(g, dt).expect_err(what).to_string();
        assert!(e.contains(text), "{what}: {e}");
        assert!(
            bits(s) == before && s.steps == 0 && s.time == 0.0 && s.geom.mesh.points() == mesh.points(),
            "{what}: changed"
        );
    };
    refused(&mut s, next(), dt, "default frame", "set_msd_wall_frame");
    s.set_msd_wall_frame(MsdWallFrame::AttachedToMesh);
    let other = geom(box_2d(10, 2, 1.2, 0.2, false, false).unwrap());
    refused(&mut s, other, dt, "another topology", "topology");
    let lim = s.msd_dt_limit();
    refused(&mut s, next(), 1.1 * lim, "above the limit", "stability limit");
    let sp = plain(&s, &left_layer(0.5, 5.0), [0.0; 3]);
    s.set_sponge_with_walls(sp).unwrap();
    refused(&mut s, next(), dt, "sponge in its default frame", "set_sponge_frame");
    let u = s.u.clone();
    assert!(s.replace_mesh(geom(mesh.clone()), u.clone()).is_err());
    s.set_sponge_frame(SpongeFrame::AttachedToMesh);
    s.step_ale(next(), dt).unwrap();
    assert!(s.replace_mesh(geom(mesh.clone()), u).is_err());
    assert_eq!(s.steps, 1);
}
