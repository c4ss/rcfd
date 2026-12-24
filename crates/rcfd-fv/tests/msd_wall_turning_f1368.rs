//! F-1368 (ADR 1452): the mass-spring-damper wall of the compressible solver on a face that turns, and under oblique waves
//! on a mesh that moves with the gas. A a heavy plate in the guide of a turning face against the bead on a turning rod and
//! against its equation of motion, S a turning vessel at its equilibrium, G2 a round pulse on a moving mesh against the
//! mesh at rest. Units: density, sound speed and `rho c` of the gas at rest are 1. Limits are the registered ones of
//! ADR 1452.

use rcfd_fv::compressible::{CompBc, CompSettings, CompressibleSolver, Gas, Prim, RkScheme};
use rcfd_fv::compressible_bc::{MsdWall, MsdWallFrame};
use rcfd_fv::FvGeometry;
use rcfd_mesh::gen::box_2d;
use rcfd_mesh::motion::moved_mesh;
use rcfd_mesh::Mesh;
use std::sync::Arc;

const AIR: Gas = Gas { gamma: 1.4 };
const P0: f64 = 1.0 / 1.4;

type V3 = [f64; 3];

fn geom(m: Mesh) -> FvGeometry {
    FvGeometry::new(Arc::new(m)).unwrap()
}

fn moved(m: &Mesh, f: impl Fn(V3) -> V3) -> FvGeometry {
    geom(moved_mesh(m, m.points().iter().map(|&p| f(p)).collect()).unwrap())
}

/// The box `lx` by `ly` about the origin.
fn centred(nx: usize, ny: usize, lx: f64, ly: f64) -> Mesh {
    let m = box_2d(nx, ny, lx, ly, false, false).unwrap();
    let points = m
        .points()
        .iter()
        .map(|p| [p[0] - lx / 2.0, p[1] - ly / 2.0, p[2]])
        .collect();
    moved_mesh(&m, points).unwrap()
}

fn turned(p: V3, angle: f64) -> V3 {
    let (s, c) = angle.sin_cos();
    [c * p[0] - s * p[1], s * p[0] + c * p[1], p[2]]
}

/// The gas in solid rotation at the rate `w` about the origin, at rest there with density 1 and pressure `P0`.
fn solid_rotation(w: f64, x: V3) -> Prim {
    let c2 = 1.0 + 0.2 * w * w * (x[0] * x[0] + x[1] * x[1]);
    Prim {
        rho: c2.powf(2.5),
        u: [-w * x[1], w * x[0], 0.0],
        p: P0 * c2.powf(3.5),
    }
}

/// The face centres of a patch of the mesh.
fn centres(m: &Mesh, patch: &str) -> Vec<V3> {
    let p = m.patches().iter().find(|p| p.name == patch).unwrap();
    p.faces().map(|f| m.face_centres()[f]).collect()
}

/// Half the side of the square of set-up A.
const HALF: f64 = 0.05;

/// Set-up A: a mesh that turns by `theta` with heavy plates (`k` and `r` per mass) at `xmin` and `xmax`. `each` gets after
/// every step the time, the sign of the wall, the ordinate of the face at the start and `xi`. Returns nothing else.
fn heavy_plates(
    theta: impl Fn(f64) -> f64,
    rate0: f64,
    [k, r]: [f64; 2],
    dt: f64,
    steps: usize,
    mut each: impl FnMut(usize, f64, usize, f64, f64),
) {
    const M: f64 = 1e12;
    let mesh = centred(6, 6, 2.0 * HALF, 2.0 * HALF);
    let init = |x: V3| solid_rotation(rate0, x);
    let mut s = CompressibleSolver::new(geom(mesh.clone()), AIR, CompSettings::default(), init).unwrap();
    let wall = MsdWall {
        p: P0,
        r: r * M,
        m: M,
        k: k * M,
    };
    for p in ["xmin", "xmax"] {
        s.set_msd_wall(p, Some(wall)).unwrap();
    }
    s.set_msd_wall_frame(MsdWallFrame::AttachedToMesh);
    for i in 1..=steps {
        let t = i as f64 * dt;
        s.step_ale(moved(&mesh, |p| turned(p, theta(t))), dt).unwrap();
        for (p, sign) in [("xmin", -1.0), ("xmax", 1.0)] {
            let xi = s.msd_wall_state(p).unwrap();
            for (j, (q, c)) in xi.iter().zip(centres(&mesh, p)).enumerate() {
                each(i, sign, j, c[1], q[0]);
            }
        }
    }
}

/// A1 and A1n: the bead on a turning rod.
#[test]
fn a1_bead_on_a_turning_rod() {
    let dt: f64 = 2e-3;
    let v0 = HALF * (dt.cos() - 1.0) / dt;
    let (mut worst, mut without, mut top) = (0.0f64, 0.0f64, 0.0f64);
    heavy_plates(
        |t| t,
        1.0,
        [0.0, 0.0],
        dt,
        500,
        |i, _, _, _, xi| {
            let t = i as f64 * dt;
            let x = HALF * (t.cosh() - 1.0) + v0 * t.sinh();
            worst = worst.max((xi - x).abs());
            without = without.max((xi - (HALF * t * t / 2.0 + v0 * t)).abs());
            top = top.max(x.abs());
        },
    );
    println!(
        "A1: largest displacement {top:.4e}, relative difference {:.3e} (<= 1e-3)",
        worst / top
    );
    println!("A1n: against the form without the term {:.3e} (>= 2e-2)", without / top);
    assert!(worst <= 1e-3 * top, "A1 {worst}");
    assert!(without >= 2e-2 * top, "A1n {without}");
}

/// The largest difference of set-up A2 over the largest displacement of the reference.
fn a2(dt: f64) -> f64 {
    const K: f64 = 25.0;
    const R: f64 = 1.0;
    let theta = |t: f64| 0.4 * (1.0 - (2.0 * t).cos());
    let steps = (3.0 / dt).round() as usize;
    // the reference of every face: `[xi, v]` advanced to the step that is compared
    let mut state: std::collections::BTreeMap<(bool, usize), [f64; 2]> = Default::default();
    let (mut worst, mut top) = (0.0f64, 0.0f64);
    heavy_plates(theta, 0.0, [K, R], dt, steps, |i, sign, j, y, xi| {
        let rate = |t: f64, q: [f64; 2]| {
            let (w, dw) = (0.8 * (2.0 * t).sin(), 1.6 * (2.0 * t).cos());
            [q[1], w * w * (q[0] + HALF) + sign * dw * y - R * q[1] - K * q[0]]
        };
        let q = state.entry((sign > 0.0, j)).or_insert_with(|| {
            // the plate starts with the velocity its face has over the first step (DR4)
            let x0 = [sign * HALF, y, 0.0];
            [0.0, sign * (turned(x0, theta(dt))[0] - x0[0]) / dt]
        });
        let t = (i - 1) as f64 * dt;
        let on = |q: [f64; 2], k: [f64; 2], h: f64| [q[0] + h * k[0], q[1] + h * k[1]];
        let k1 = rate(t, *q);
        let k2 = rate(t + dt / 2.0, on(*q, k1, dt / 2.0));
        let k3 = rate(t + dt / 2.0, on(*q, k2, dt / 2.0));
        let k4 = rate(t + dt, on(*q, k3, dt));
        *q = std::array::from_fn(|c| q[c] + dt / 6.0 * (k1[c] + 2.0 * k2[c] + 2.0 * k3[c] + k4[c]));
        worst = worst.max((xi - q[0]).abs());
        top = top.max(q[0].abs());
    });
    println!(
        "A2 step {dt}: largest displacement {top:.4e}, relative difference {:.3e}",
        worst / top
    );
    worst / top
}

/// A2 and A3: a rate that changes, faces beside the foot of the axis, spring and damper.
#[test]
fn a2_a3_plate_on_an_oscillating_face() {
    let (coarse, fine) = (a2(4e-3), a2(2e-3));
    let order = (coarse / fine).log2();
    println!("A2: {fine:.3e} (<= 1e-3); A3: observed order {order:.3} (2 within 0.5)");
    assert!(fine <= 1e-3, "A2 {fine}");
    assert!((order - 2.0).abs() <= 0.5, "A3 {order}");
}

/// S, Sp and Sn: a turning vessel.
#[test]
#[ignore = "heavy: 12800 cells, 7640 steps, 4.5 min, release"]
fn s_turning_vessel_at_its_equilibrium() {
    const W: f64 = 0.5;
    const A: f64 = 0.5;
    let wall = MsdWall {
        p: P0,
        r: 1.0,
        m: 20.0,
        k: 25.0,
    };
    let mesh = centred(160, 80, 2.0 * A, 0.5);
    let init = |x: V3| solid_rotation(W, x);
    let mut s = CompressibleSolver::new(geom(mesh.clone()), AIR, CompSettings::default(), init).unwrap();
    let push = |x: V3| solid_rotation(W, x).p - P0 + wall.m * W * W * A;
    for p in ["xmin", "xmax"] {
        s.set_msd_wall(p, Some(wall)).unwrap();
        let state: Vec<[f64; 2]> = centres(&mesh, p)
            .into_iter()
            .map(|c| [push(c) / (wall.k - wall.m * W * W), 0.0])
            .collect();
        s.set_msd_wall_state(p, &state).unwrap();
    }
    s.set_msd_wall_frame(MsdWallFrame::AttachedToMesh);
    while s.time < 8.0 {
        let dt = s.max_dt().min(8.0 - s.time).max(1e-9);
        let t = s.time + dt;
        s.step_ale(moved(&mesh, |p| turned(p, W * t)), dt).unwrap();
    }
    let (mut worst, mut without) = (0.0f64, f64::INFINITY);
    for p in ["xmin", "xmax"] {
        for (q, c) in s.msd_wall_state(p).unwrap().iter().zip(centres(&mesh, p)) {
            let x = push(c) / (wall.k - wall.m * W * W);
            worst = worst.max((q[0] / x - 1.0).abs());
            without = without.min((q[0] / (push(c) / wall.k) - 1.0).abs());
        }
    }
    let cc = s.geom.mesh.cell_centres();
    let dp = s
        .primitives()
        .iter()
        .zip(cc)
        .map(|(q, &x)| (q.p - solid_rotation(W, x).p).abs() / P0)
        .sum::<f64>()
        / cc.len() as f64;
    println!("S: {} steps, displacement {worst:.3e} (<= 1e-3)", s.steps);
    println!("Sp: mean pressure {dp:.3e} (<= 1e-3); Sn: without the term {without:.3e} (>= 2e-2)");
    assert!(worst <= 1e-3, "S {worst}");
    assert!(dp <= 1e-3, "Sp {dp}");
    assert!(without >= 2e-2, "Sn {without}");
}

/// G2: a round pulse meets the wall at every angle; mesh and gas in uniform motion against both at rest.
#[test]
fn g2_round_pulse_on_a_mesh_that_moves_with_the_gas() {
    const V: V3 = [0.2, 0.1, 0.0];
    let mesh = box_2d(60, 40, 1.2, 0.8, false, false).unwrap();
    let mut worst = 0.0f64;
    for rk in [RkScheme::Euler, RkScheme::Rk2, RkScheme::Rk3] {
        let d = CompSettings::default();
        let settings = CompSettings {
            rk,
            limiter: if rk == RkScheme::Euler { None } else { d.limiter },
            ..d
        };
        let start = |v: V3| {
            let init = |x: V3| {
                let r2 = (x[0] - 0.8).powi(2) + (x[1] - 0.3).powi(2);
                let p = 1.0 + 1e-3 * (-r2 / 0.01).exp();
                Prim {
                    rho: p.powf(1.0 / 1.4),
                    u: v,
                    p: P0 * p,
                }
            };
            let mut s = CompressibleSolver::new(geom(mesh.clone()), AIR, settings.clone(), init).unwrap();
            let ambient = Prim { rho: 1.0, u: v, p: P0 };
            s.set_bc("xmin", CompBc::Fixed(ambient)).unwrap();
            let wall = MsdWall {
                p: P0,
                r: 0.5,
                m: 0.1,
                k: 5.0,
            };
            s.set_msd_wall("xmax", Some(wall)).unwrap();
            s.set_msd_wall_frame(MsdWallFrame::AttachedToMesh);
            s
        };
        let (mut a, mut b) = (start([0.0; 3]), start(V));
        while a.time < 1.0 {
            let dt = a.max_dt().min(b.max_dt());
            a.step(dt).unwrap();
            let t = b.time + dt;
            b.step_ale(moved(&mesh, |p| std::array::from_fn(|k| p[k] + V[k] * t)), dt)
                .unwrap();
        }
        let mut d = 0.0f64;
        for (p, q) in a.primitives().iter().zip(b.primitives()) {
            d = d.max((p.rho - q.rho).abs()).max((p.p - q.p).abs());
            for k in 0..3 {
                d = d.max((p.u[k] - (q.u[k] - V[k])).abs());
            }
        }
        let (x, y) = (a.msd_wall_state("xmax").unwrap(), b.msd_wall_state("xmax").unwrap());
        assert!(x.iter().any(|x| x[0].abs() > 1e-6), "G2: the wall did not move");
        for (x, y) in x.iter().zip(&y) {
            d = d.max((x[0] - y[0]).abs()).max((x[1] - y[1]).abs());
        }
        println!("G2 {rk:?}: largest difference {d:.2e} (<= 1e-12)");
        worst = worst.max(d);
    }
    assert!(worst <= 1e-12, "G2 {worst}");
}
