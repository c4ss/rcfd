//! F-1490 (ADR 1619): `KOmegaSst::time_fallback`, the implicit Euler step in a cell whose old levels sum below zero in a BDF2 step.
//! L1 the step after a steep fall against a recursion by hand; P3 the order in time on a smooth decay, where no cell takes it.
//! The set-up is the closed box of ADR 0199: F1 = 1, no production, `dk/dt = -0.09 omega k`, `d omega/dt = -0.075 omega^2`.

use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::{FvGeometry, VectorField, ZeroGradient};
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::box_2d;
use rcfd_turb::KOmegaSst;
use std::sync::Arc;

const SWEEPS: usize = 30;
const CELLS: u64 = 16;

/// The box after the steps `dts` from k = 1 and omega = 10.
fn run(fallback: bool, dts: &[f64]) -> KOmegaSst {
    let geom = Arc::new(FvGeometry::new(Arc::new(box_2d(4, 4, 1.0, 1.0, false, false).unwrap())).unwrap());
    let walls = ["xmin", "xmax", "ymin", "ymax"];
    let mut m = KOmegaSst::new(geom.clone(), 0.1, &walls, 1.0, 10.0).unwrap();
    for w in walls {
        m.omega.set_bc(&geom, w, Box::new(ZeroGradient)).unwrap();
        m.k.set_bc(&geom, w, Box::new(ZeroGradient)).unwrap();
    }
    m.solver = SolveControl {
        tol_abs: 1e-300,
        tol_rel: 1e-14,
        max_iter: 1000,
    };
    m.time_fallback = fallback;
    let u = VectorField::uniform("U", &geom, [0.0; 3]);
    let phi = vec![0.0; geom.mesh.n_faces()];
    for &dt in dts {
        m.begin_step(dt, TimeScheme::Bdf2);
        for _ in 0..SWEEPS {
            m.update(&u, &phi);
        }
    }
    m
}

/// One implicit Euler step of k and omega, with the sweeps of the model: each takes omega of the sweep before.
fn euler([k0, w0]: [f64; 2], dt: f64) -> [f64; 2] {
    let mut w = w0;
    let mut k = k0;
    for _ in 0..SWEEPS {
        k = k0 / (1.0 + 0.09 * dt * w);
        w = w0 / (1.0 + 0.075 * dt * w);
    }
    [k, w]
}

fn worst(m: &KOmegaSst, [k, w]: [f64; 2]) -> f64 {
    let off = |v: &[f64], want: f64| v.iter().map(|x| (x / want - 1.0).abs()).fold(0.0, f64::max);
    off(&m.k.values, k).max(off(&m.omega.values, w))
}

#[test]
fn l1_the_step_after_a_steep_fall_is_implicit_euler() {
    // the first step of a run is Euler; it takes both to less than a quarter, so that 2 q1 - q0 / 2 is below zero
    let dt = 20.0;
    let first = euler([1.0, 10.0], dt);
    println!("L1 after the first step: k {:.4}, omega {:.4}", first[0], first[1]);
    assert!(first[0] < 0.25 && first[1] < 2.5, "{first:?}");
    let (off, on) = (run(false, &[dt, dt]), run(true, &[dt, dt]));
    let floor = |v: &[f64], at: f64| v.iter().all(|x| *x == at);
    assert!(
        floor(&off.k.values, 1e-12) && floor(&off.omega.values, 1e-10),
        "L1 without the option both are cut: {:?} {:?}",
        off.k.values,
        off.omega.values
    );
    let e = worst(&on, euler(first, dt));
    println!("L1 largest difference from the recursion {e:.2e}");
    assert!(e <= 1e-10, "L1 {e:e}");
    let all = CELLS * SWEEPS as u64;
    assert_eq!(on.time_fallbacks(), [all, all], "L1 every cell of the second step");
    assert_eq!(off.time_fallbacks(), [0, 0]);
}

#[test]
fn p3_a_smooth_run_keeps_the_order_and_the_bits_of_bdf2() {
    // omega halves; the closed form of ADR 0199
    let end = 1.0 / (0.075 * 10.0);
    let want = [2.0f64.powf(-0.09 / 0.075), 5.0];
    let error = |n: usize| {
        let dts = vec![end / n as f64; n];
        let (off, on) = (run(false, &dts), run(true, &dts));
        let bits =
            |m: &KOmegaSst| -> Vec<u64> { m.k.values.iter().chain(&m.omega.values).map(|x| x.to_bits()).collect() };
        assert_eq!(on.time_fallbacks(), [0, 0], "P3 {n} steps");
        assert_eq!(bits(&off), bits(&on), "P3 {n} steps");
        [(on.k.values[0] - want[0]).abs(), (on.omega.values[0] - want[1]).abs()]
    };
    let e = [40, 80, 160].map(error);
    for (i, name) in ["k", "omega"].iter().enumerate() {
        let order = |a: usize| (e[a][i] / e[a + 1][i]).log2();
        println!(
            "P3 {name}: {:.3e} {:.3e} {:.3e}, order {:.3} {:.3}",
            e[0][i],
            e[1][i],
            e[2][i],
            order(0),
            order(1)
        );
        assert!(order(1) >= 1.8, "P3 {name}: {}", order(1));
    }
}
