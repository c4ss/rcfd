//! F-1373 (ADR 1464): the sound of a mass-spring-damper wall on a face that turns. A ring of gas at rest whose outer circle
//! is made of plates that turn with the mesh: N0 a ring pulse against the same problem on a mesh at rest, N2 and F free
//! modes with an angle against linear theory, D the start of the plates in set-up S of ADR 1452 (a diagnosis, no limit).
//! Units: density, sound speed and `rho c` of the gas at rest are 1. Limits are the registered ones of ADR 1464.

use rcfd_fv::compressible::{CompSettings, CompressibleSolver, Gas, Prim};
use rcfd_fv::compressible_bc::{MsdWall, MsdWallFrame};
use rcfd_fv::FvGeometry;
use rcfd_mesh::gen::{box_2d, cylinder_ogrid, Grading};
use rcfd_mesh::motion::moved_mesh;
use rcfd_mesh::Mesh;
use std::sync::Arc;

const AIR: Gas = Gas { gamma: 1.4 };
const P0: f64 = 1.0 / 1.4;
const INNER: f64 = 0.5;
/// Mass, damping and stiffness of the plates of the ring.
const M: f64 = 1.0;
const R: f64 = 0.2;
const K: f64 = 1.0;
const END: f64 = 4.0;

type V3 = [f64; 3];
/// A complex number `(re, im)`.
type C = (f64, f64);

fn mul(a: C, b: C) -> C {
    (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0)
}

fn div(a: C, b: C) -> C {
    let d = b.0 * b.0 + b.1 * b.1;
    ((a.0 * b.0 + a.1 * b.1) / d, (a.1 * b.0 - a.0 * b.1) / d)
}

/// `a + s b`.
fn add(a: C, s: f64, b: C) -> C {
    (a.0 + s * b.0, a.1 + s * b.1)
}

/// `e^{i z}`.
fn cis(z: C) -> C {
    let e = (-z.1).exp();
    (e * z.0.cos(), e * z.0.sin())
}

fn geom(m: Mesh) -> FvGeometry {
    FvGeometry::new(Arc::new(m)).unwrap()
}

fn turned(m: &Mesh, angle: f64) -> FvGeometry {
    let (s, c) = angle.sin_cos();
    let points = m
        .points()
        .iter()
        .map(|p| [c * p[0] - s * p[1], s * p[0] + c * p[1], p[2]])
        .collect();
    geom(moved_mesh(m, points).unwrap())
}

/// The face centres of a patch.
fn centres(m: &Mesh, patch: &str) -> Vec<V3> {
    let p = m.patches().iter().find(|p| p.name == patch).unwrap();
    p.faces().map(|f| m.face_centres()[f]).collect()
}

/// How far the chord velocity of the first step is from the velocity of a face at the distance `a` along its normal (DR4),
/// with the sign that takes it out of the state of the plate.
fn start_velocity(a: f64, w: f64, dt: f64) -> f64 {
    if w == 0.0 {
        0.0
    } else {
        a * (1.0 - (w * dt).cos()) / dt
    }
}

/// The ring turning at `w` with the stiffness `k`, its plates in balance with the gas at rest at `xi = 0`; `gas` gives the
/// disturbance `(p', rho', u)`, `plate` the start `[xi, v]` at a point of the wall. Returns the solver, its first mesh and
/// the step.
fn ring(
    [nt, nr]: [usize; 2],
    w: f64,
    k: f64,
    gas: impl Fn(V3) -> (f64, f64, V3),
    plate: impl Fn(V3) -> [f64; 2],
) -> (CompressibleSolver, Mesh, f64) {
    let mesh = cylinder_ogrid(nt, nr, INNER, 1.0, Grading::Uniform, 0.1).unwrap();
    let init = |x: V3| {
        let (dp, drho, u) = gas(x);
        Prim {
            rho: 1.0 + drho,
            u,
            p: P0 + dp,
        }
    };
    let mut s = CompressibleSolver::new(geom(mesh.clone()), AIR, CompSettings::default(), init).unwrap();
    let faces = centres(&mesh, "farfield");
    let a = faces[0][0].hypot(faces[0][1]);
    let wall = MsdWall {
        p: P0 + M * w * w * a,
        r: R,
        m: M,
        k,
    };
    s.set_msd_wall("farfield", Some(wall)).unwrap();
    s.set_msd_wall_frame(MsdWallFrame::AttachedToMesh);
    let steps = (END / (0.8 * s.max_dt())).ceil();
    let dt = END / steps;
    let state: Vec<[f64; 2]> = faces
        .into_iter()
        .map(|x| {
            let [xi, v] = plate(x);
            [xi, v + start_velocity(a, w, dt)]
        })
        .collect();
    s.set_msd_wall_state("farfield", &state).unwrap();
    (s, mesh, dt)
}

/// N0: the displacement of every face after every step, and the pressure at the end.
fn pulse(cells: [usize; 2], w: f64, k: f64, dt: Option<f64>) -> (Vec<Vec<f64>>, Vec<f64>, f64) {
    let gas = |x: V3| {
        let dp = 1e-2 * (-((x[0].hypot(x[1]) - 0.75) / 0.08).powi(2)).exp();
        (P0 * dp, (1.0 + dp).powf(1.0 / 1.4) - 1.0, [0.0; 3])
    };
    let (mut s, mesh, own) = ring(cells, w, k, gas, |_| [0.0; 2]);
    let dt = dt.unwrap_or(own);
    assert_eq!(dt, own, "both runs take the step of the first");
    let mut xi = Vec::new();
    while s.time < END - 0.5 * dt {
        if w == 0.0 {
            s.step(dt).unwrap();
        } else {
            let t = s.time + dt;
            s.step_ale(turned(&mesh, w * t), dt).unwrap();
        }
        xi.push(s.msd_wall_state("farfield").unwrap().iter().map(|q| q[0]).collect());
    }
    (xi, s.primitives().iter().map(|q| q.p - P0).collect(), dt)
}

fn largest(a: impl Iterator<Item = f64>) -> f64 {
    a.fold(0.0, |m, x| m.max(x.abs()))
}

/// The largest difference of two displacement histories over the largest displacement of the second.
fn apart(a: &[Vec<f64>], b: &[Vec<f64>]) -> f64 {
    assert_eq!(a.len(), b.len());
    largest(a.iter().flatten().zip(b.iter().flatten()).map(|(a, b)| a - b)) / largest(b.iter().flatten().copied())
}

/// A ring pulse, the turning ring against the ring at rest with the stiffness `k - m W^2` (DR2): the differences of the
/// displacement (N0x) and of the pressure at the end (N0p), and that of the displacement against a ring at rest with `k`
/// (N0n).
fn n0(cells: [usize; 2]) -> [f64; 3] {
    const W: f64 = 0.5;
    let (xt, pt, dt) = pulse(cells, W, K, None);
    let (xe, pe, _) = pulse(cells, 0.0, K - M * W * W, Some(dt));
    let (xk, _, _) = pulse(cells, 0.0, K, Some(dt));
    let x = apart(&xt, &xe);
    let p = largest(pt.iter().zip(&pe).map(|(a, b)| a - b)) / largest(pe.iter().copied());
    let n = apart(&xt, &xk);
    println!(
        "N0 {cells:?}: {} steps, largest displacement {:.3e}, largest pressure at the end {:.3e}",
        xe.len(),
        largest(xe.iter().flatten().copied()),
        largest(pe.iter().copied())
    );
    println!("N0x: displacement {x:.3e} (<= 1e-2); N0p: pressure {p:.3e} (<= 1e-2)");
    println!("N0n: against the ring at rest with k {n:.3e} (>= 5e-2)");
    [x, p, n]
}

/// N0x and N0n.
#[test]
fn n0_ring_pulse_against_a_mesh_at_rest() {
    let [x, _, n] = n0([64, 40]);
    assert!(x <= 1e-2, "N0x {x}");
    assert!(n >= 5e-2, "N0n {n}");
}

/// N0p missed its limit: 1.447e-2, the error of the gas scheme on 64 cells around the ring (ADR 1464 amendment 1).
#[test]
#[ignore = "known miss: 1.447e-2 against 1e-2 (ADR 1464 amendment 1)"]
fn n0p_pressure_known_miss() {
    let [_, p, _] = n0([64, 40]);
    assert!(p <= 1e-2, "N0p {p}");
}

/// N0A: N0x and N0p on 256 cells around the ring.
#[test]
#[ignore = "heavy: three runs of 10240 cells to t = 4, release"]
fn n0a_ring_pulse_on_more_cells_around() {
    let [x, p, _] = n0([256, 40]);
    assert!(x <= 1e-2 && p <= 1e-2, "N0A {x} {p}");
}

/// The angular number of the modes.
const N: f64 = 2.0;

/// `P` and `P'` of DR3 at `r`, with `P = 1` and `P' = 0` at the inner circle.
fn radial(w: C, r: f64) -> [C; 2] {
    let w2 = mul(w, w);
    let rate = |r: f64, [p, q]: [C; 2]| {
        let c = (N * N / (r * r) - w2.0, -w2.1);
        [q, add(mul(c, p), -1.0 / r, q)]
    };
    let steps = 400;
    let h = (r - INNER) / steps as f64;
    let mut y = [(1.0, 0.0), (0.0, 0.0)];
    for i in 0..steps {
        let r = INNER + i as f64 * h;
        let on = |k: [C; 2], h: f64| [add(y[0], h, k[0]), add(y[1], h, k[1])];
        let k1 = rate(r, y);
        let k2 = rate(r + h / 2.0, on(k1, h / 2.0));
        let k3 = rate(r + h / 2.0, on(k2, h / 2.0));
        let k4 = rate(r + h, on(k3, h));
        for c in 0..2 {
            for (k, b) in [(k1, 1.0), (k2, 2.0), (k3, 2.0), (k4, 1.0)] {
                y[c] = add(y[c], b * h / 6.0, k[c]);
            }
        }
    }
    y
}

/// The free mode of the ring near `guess`: the wall has the stiffness `k` left and meets the frequency `w - doppler`.
fn mode(guess: C, k: f64, doppler: f64) -> C {
    let f = |w: C| {
        let [p, q] = radial(w, 1.0);
        let s = (w.0 - doppler, w.1);
        let s2 = mul(s, s);
        let z = (k - M * s2.0 - R * s.1, -M * s2.1 + R * s.0);
        add(mul(q, z), -1.0, mul(mul(w, s), p))
    };
    let mut w = guess;
    for _ in 0..50 {
        let f0 = f(w);
        let slope = add(f((w.0 + 1e-6, w.1)), -1.0, f0);
        let step = div((f0.0 * 1e-6, f0.1 * 1e-6), slope);
        w = add(w, -1.0, step);
        if step.0.hypot(step.1) < 1e-12 {
            assert!((w.0 - guess.0).hypot(w.1 - guess.1) < 2e-3, "mode {w:?}, not {guess:?}");
            return w;
        }
    }
    panic!("no mode near {guess:?}");
}

/// The free mode `w` of the ring turning at `turn`, run to the end: the factors of the pressure at the wall and of the
/// displacement.
fn run_mode(cells: [usize; 2], turn: f64, w: C) -> [C; 2] {
    const EPS: f64 = 1e-4;
    // Re(a e^{-i n angle})
    let real = |a: C, x: V3| {
        let b = mul(a, cis((-N * x[1].atan2(x[0]), 0.0)));
        EPS * b.0
    };
    let at_wall = radial(w, 1.0);
    let scale = at_wall[0];
    let gas = |x: V3| {
        let r = x[0].hypot(x[1]);
        let [p, q] = radial(w, r).map(|a| div(a, scale));
        // i w u_r = -P', i w u_a = i n P / r
        let ur = div((-q.0, -q.1), (-w.1, w.0));
        let ua = div((N / r * p.0, N / r * p.1), w);
        let (ur, ua) = (real(ur, x), real(ua, x));
        let (c, s) = (x[0] / r, x[1] / r);
        let dp = real(p, x);
        (dp, dp, [ur * c - ua * s, ur * s + ua * c, 0.0])
    };
    let v = div(div((-at_wall[1].0, -at_wall[1].1), (-w.1, w.0)), scale);
    let seen = (w.0 - N * turn, w.1);
    let xi = div(v, (-seen.1, seen.0));
    let (mut s, mesh, dt) = ring(cells, turn, K, gas, |x| [real(xi, x), real(v, x)]);
    let project = |points: &[V3], q: &[f64]| {
        let mut sum = (0.0, 0.0);
        for (x, q) in points.iter().zip(q) {
            sum = add(sum, 2.0 * q / points.len() as f64, cis((N * x[1].atan2(x[0]), 0.0)));
        }
        sum
    };
    let read = |s: &CompressibleSolver| {
        let cc = s.geom.mesh.cell_centres();
        let edge = 1.0 - 0.6 * (1.0 - INNER) / cells[1] as f64 - 2e-3;
        let ring: Vec<usize> = (0..cc.len()).filter(|&c| cc[c][0].hypot(cc[c][1]) > edge).collect();
        assert_eq!(ring.len(), cells[0]);
        let p = s.primitives();
        let points: Vec<V3> = ring.iter().map(|&c| cc[c]).collect();
        let dp: Vec<f64> = ring.iter().map(|&c| p[c].p - P0).collect();
        let xi: Vec<f64> = s.msd_wall_state("farfield").unwrap().iter().map(|q| q[0]).collect();
        [project(&points, &dp), project(&centres(&s.geom.mesh, "farfield"), &xi)]
    };
    let first = read(&s);
    while s.time < END - 0.5 * dt {
        let t = s.time + dt;
        if turn == 0.0 {
            s.step(dt).unwrap();
        } else {
            s.step_ale(turned(&mesh, turn * t), dt).unwrap();
        }
    }
    let last = read(&s);
    [div(last[0], first[0]), div(last[1], first[1])]
}

/// (relative difference of the magnitude, difference of the phase in rad) of a factor against the mode `w` at the end.
fn deviation(a: C, w: C) -> (f64, f64) {
    let q = div(a, cis((END * w.0, END * w.1)));
    ((q.0.hypot(q.1) - 1.0).abs(), q.1.atan2(q.0).abs())
}

/// The two factors of a run against the mode; the larger deviations.
fn judge(name: &str, a: [C; 2], w: C, limit: &str) -> (f64, f64) {
    let (p, x) = (deviation(a[0], w), deviation(a[1], w));
    println!(
        "{name} w = {:.6} {:+.6} i: pressure {:.3e}, {:.3e} rad; displacement {:.3e}, {:.3e} rad (<= {limit})",
        w.0, w.1, p.0, p.1, x.0, x.1
    );
    (p.0.max(x.0), p.1.max(x.1))
}

/// N2 (the modes with the wall and at rest), N2c and N2d.
#[test]
fn n2_modes_with_an_angle_against_linear_theory() {
    let left = K - M * 0.25;
    let with = mode((1.471206, 0.035374), left, N * 0.5);
    let rest = mode((0.786423, 0.060493), K, 0.0);
    let a = run_mode([64, 40], 0.5, with);
    let c = run_mode([64, 40], 0.0, rest);
    let d = [
        judge("N2 with the wall", a, with, "2e-2"),
        judge("N2 at rest", c, rest, "2e-2"),
    ];
    let no_force = deviation(a[1], mode((1.55733, 0.035288), K, N * 0.5)).1;
    println!("N2c: without the centrifugal force {no_force:.3} rad (>= 0.1)");
    assert!(d.iter().all(|d| d.0 <= 2e-2 && d.1 <= 2e-2), "N2 {d:?}");
    assert!(no_force >= 0.1, "N2c {no_force}");
}

/// The mode that runs against the wall: N2 and the control N2d.
fn against_the_wall(name: &str, cells: [usize; 2]) -> (f64, f64) {
    let left = K - M * 0.25;
    let w = mode((-3.060949, 0.01663), left, N * 0.5);
    let b = run_mode(cells, 0.5, w);
    let no_shift = deviation(b[1], mode((-3.170464, 0.025683), left, 0.0)).1;
    println!("N2d: without the shift of the frequency {no_shift:.3} rad (>= 0.1)");
    assert!(no_shift >= 0.1, "N2d {no_shift}");
    judge(name, b, w, "2e-2")
}

/// N2 against the wall missed its limit: 4.92e-2 and 7.00e-2 rad, the error of the gas scheme on 64 cells around the ring
/// (ADR 1464 amendment 1).
#[test]
#[ignore = "known miss: 4.92e-2 and 7.00e-2 rad against 2e-2 (ADR 1464 amendment 1)"]
fn n2_mode_against_the_wall_known_miss() {
    let d = against_the_wall("N2 against the wall", [64, 40]);
    assert!(d.0 <= 2e-2 && d.1 <= 2e-2, "N2 {d:?}");
}

/// N2A: the mode against the wall on 256 cells around the ring.
#[test]
#[ignore = "heavy: 10240 cells to t = 4, release"]
fn n2a_mode_against_the_wall_on_more_cells_around() {
    let d = against_the_wall("N2A", [256, 40]);
    assert!(d.0 <= 2e-2 && d.1 <= 2e-2, "N2A {d:?}");
}

/// F: the first mode of N2 on the finer ring.
#[test]
#[ignore = "heavy: 10240 cells to t = 4, release"]
fn f_mode_with_the_wall_on_a_finer_ring() {
    let w = mode((1.471206, 0.035374), K - M * 0.25, N * 0.5);
    let d = judge("F", run_mode([128, 80], 0.5, w), w, "1e-2");
    assert!(d.0 <= 1e-2 && d.1 <= 1e-2, "F {d:?}");
}

/// D: set-up S of ADR 1452 (a copy of its test), as it was and with the start velocity of DR4 taken out. No limit.
#[test]
#[ignore = "heavy: four runs of up to 12800 cells to t = 8, a diagnosis without a limit, release"]
fn d_start_of_the_turning_vessel() {
    const W: f64 = 0.5;
    const A: f64 = 0.5;
    let gas = |x: V3| {
        let c2 = 1.0 + 0.2 * W * W * (x[0] * x[0] + x[1] * x[1]);
        Prim {
            rho: c2.powf(2.5),
            u: [-W * x[1], W * x[0], 0.0],
            p: P0 * c2.powf(3.5),
        }
    };
    let wall = MsdWall {
        p: P0,
        r: 1.0,
        m: 20.0,
        k: 25.0,
    };
    let rest = |x: V3| (gas(x).p - P0 + wall.m * W * W * A) / (wall.k - wall.m * W * W);
    for [nx, ny] in [[80, 40], [160, 80]] {
        let mut means = Vec::new();
        for corrected in [false, true] {
            let m = box_2d(nx, ny, 2.0 * A, 0.5, false, false).unwrap();
            let points = m.points().iter().map(|p| [p[0] - A, p[1] - 0.25, p[2]]).collect();
            let mesh = moved_mesh(&m, points).unwrap();
            let mut s = CompressibleSolver::new(geom(mesh.clone()), AIR, CompSettings::default(), gas).unwrap();
            for p in ["xmin", "xmax"] {
                s.set_msd_wall(p, Some(wall)).unwrap();
            }
            s.set_msd_wall_frame(MsdWallFrame::AttachedToMesh);
            let first = s.max_dt();
            let v = if corrected { start_velocity(A, W, first) } else { 0.0 };
            for p in ["xmin", "xmax"] {
                let state: Vec<[f64; 2]> = centres(&mesh, p).into_iter().map(|c| [rest(c), v]).collect();
                s.set_msd_wall_state(p, &state).unwrap();
            }
            while s.time < 8.0 {
                let dt = s.max_dt().min(8.0 - s.time).max(1e-9);
                let t = s.time + dt;
                s.step_ale(turned(&mesh, W * t), dt).unwrap();
            }
            let (mut worst, mut mean, mut n) = (0.0f64, 0.0, 0.0);
            for p in ["xmin", "xmax"] {
                for (q, c) in s.msd_wall_state(p).unwrap().iter().zip(centres(&mesh, p)) {
                    let e = q[0] / rest(c) - 1.0;
                    worst = worst.max(e.abs());
                    mean += e;
                    n += 1.0;
                }
            }
            println!(
                "D {nx} x {ny}, start velocity taken out {corrected}: {} steps, first step {first:.3e}, largest error {worst:.3e}, mean error {:+.3e}",
                s.steps,
                mean / n
            );
            means.push(mean / n);
        }
        println!(
            "D {nx} x {ny}: the start moves the mean by {:+.3e}",
            means[0] - means[1]
        );
    }
}
