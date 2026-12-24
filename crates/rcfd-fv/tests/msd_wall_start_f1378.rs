//! F-1378 (ADR 1469): the start velocity of the mass-spring-damper wall (`set_msd_start_velocity`). A the heavy plate on a
//! turning rod of ADR 1452 with and without it, B a start velocity that changes nothing, R the refusals. The helpers are
//! copies of `msd_wall_turning_f1368.rs`. Limits are the registered ones of ADR 1469.

use rcfd_fv::compressible::{CompSettings, CompressibleSolver, Gas, Prim, RkScheme};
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

/// Half the side of the square.
const HALF: f64 = 0.05;

/// The square of 6 x 6 cells whose gas turns at the rate 1, with walls at `xmin` and `xmax`.
fn square(wall: MsdWall, rk: RkScheme) -> (CompressibleSolver, Mesh) {
    let mesh = centred(6, 6, 2.0 * HALF, 2.0 * HALF);
    let d = CompSettings::default();
    let settings = CompSettings {
        rk,
        limiter: if rk == RkScheme::Euler { None } else { d.limiter },
        ..d
    };
    let init = |x: V3| solid_rotation(1.0, x);
    let mut s = CompressibleSolver::new(geom(mesh.clone()), AIR, settings, init).unwrap();
    for p in ["xmin", "xmax"] {
        s.set_msd_wall(p, Some(wall)).unwrap();
    }
    s.set_msd_wall_frame(MsdWallFrame::AttachedToMesh);
    (s, mesh)
}

/// The centres of the boundary faces.
fn boundary(g: &FvGeometry) -> Vec<V3> {
    g.mesh.face_centres()[g.n_internal..].to_vec()
}

/// Row A: the largest difference from the bead on a turning rod over its largest displacement.
fn rod(dt: f64, start: bool) -> f64 {
    let wall = MsdWall {
        p: P0,
        r: 0.0,
        m: 1e12,
        k: 0.0,
    };
    let (mut s, mesh) = square(wall, RkScheme::Rk3);
    if start {
        let w: Vec<V3> = boundary(&s.geom).iter().map(|x| [-x[1], x[0], 0.0]).collect();
        s.set_msd_start_velocity(&w).unwrap();
    }
    let (mut worst, mut top) = (0.0f64, 0.0f64);
    for i in 1..=(1.0 / dt).round() as usize {
        let t = i as f64 * dt;
        s.step_ale(moved(&mesh, |p| turned(p, t)), dt).unwrap();
        let x = HALF * (t.cosh() - 1.0);
        for p in ["xmin", "xmax"] {
            for q in s.msd_wall_state(p).unwrap() {
                worst = worst.max((q[0] - x).abs());
            }
        }
        top = top.max(x);
    }
    worst / top
}

/// A, A2 and An.
#[test]
fn a_bead_on_a_turning_rod_from_its_start_velocity() {
    let order = |start: bool| {
        let (coarse, fine) = (rod(4e-3, start), rod(2e-3, start));
        (fine, (coarse / fine).log2())
    };
    let (e, with) = order(true);
    let (e0, without) = order(false);
    println!("A: {e:.3e} (<= 1e-3); A2: observed order {with:.3} (2 within 0.5)");
    println!("An: without the start velocity {e0:.3e}, observed order {without:.3} (1 within 0.5)");
    assert!(e <= 1e-3, "A {e}");
    assert!((with - 2.0).abs() <= 0.5, "A2 {with}");
    assert!((without - 1.0).abs() <= 0.5, "An {without}");
}

const LIGHT: MsdWall = MsdWall {
    p: P0,
    r: 0.5,
    m: 0.3,
    k: 5.0,
};

/// B: the mean velocity of the first step is the start without a start velocity.
#[test]
fn b_the_mean_velocity_of_the_first_step_changes_nothing() {
    let mut worst = 0.0f64;
    for rk in [RkScheme::Euler, RkScheme::Rk2, RkScheme::Rk3] {
        let ((mut a, mesh), (mut b, _)) = (square(LIGHT, rk), square(LIGHT, rk));
        let dt = 0.8 * a.max_dt();
        let (x0, x1) = (boundary(&a.geom), boundary(&moved(&mesh, |p| turned(p, dt))));
        let w: Vec<V3> = x0
            .iter()
            .zip(&x1)
            .map(|(a, b)| std::array::from_fn(|k| (b[k] - a[k]) / dt))
            .collect();
        b.set_msd_start_velocity(&w).unwrap();
        for i in 1..=50 {
            let t = i as f64 * dt;
            a.step_ale(moved(&mesh, |p| turned(p, t)), dt).unwrap();
            b.step_ale(moved(&mesh, |p| turned(p, t)), dt).unwrap();
        }
        for (p, q) in a.primitives().iter().zip(b.primitives()) {
            worst = worst.max((p.rho - q.rho).abs()).max((p.p - q.p).abs());
        }
        let (x, y) = (a.msd_wall_state("xmax").unwrap(), b.msd_wall_state("xmax").unwrap());
        assert!(x[0][0].abs() > 1e-6);
        for (x, y) in x.iter().zip(&y) {
            worst = worst.max((x[0] - y[0]).abs()).max((x[1] - y[1]).abs());
        }
    }
    println!("B: largest difference {worst:.2e} (<= 1e-12)");
    assert!(worst <= 1e-12, "B {worst}");
}

/// R: the refusals leave the solver as it was.
#[test]
fn r_refusals() {
    let (mut s, mesh) = square(LIGHT, RkScheme::Rk3);
    let n = boundary(&s.geom).len();
    let refused = |s: &mut CompressibleSolver, w: &[V3], what: &str| {
        let before = (s.msd_wall_state("xmax").unwrap(), s.msd_start_open());
        let e = s.set_msd_start_velocity(w).expect_err(what).to_string();
        assert!(e.contains("set_msd_start_velocity"), "{what}: {e}");
        assert_eq!(
            before,
            (s.msd_wall_state("xmax").unwrap(), s.msd_start_open()),
            "{what}"
        );
    };
    assert!(s.msd_start_open());
    refused(&mut s, &vec![[0.0; 3]; n - 1], "another number of faces");
    refused(&mut s, &vec![[f64::NAN; 3]; n], "not finite");
    let dt = 0.5 * s.max_dt();
    let mut given = square(LIGHT, RkScheme::Rk3).0;
    given.set_msd_start_velocity(&vec![[0.0; 3]; n]).unwrap();
    refused(&mut given, &vec![[0.0; 3]; n], "given twice");
    s.step_ale(moved(&mesh, |p| turned(p, dt)), dt).unwrap();
    refused(&mut s, &vec![[0.0; 3]; n], "after a moving step");
    for p in ["xmin", "xmax"] {
        s.set_msd_wall(p, None).unwrap();
    }
    assert!(!s.msd_start_open());
    assert!(s.set_msd_start_velocity(&vec![[0.0; 3]; n]).is_err(), "without a wall");
}
