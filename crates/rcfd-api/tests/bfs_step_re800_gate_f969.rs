//! F-969, ADR 1392: the laminar backward-facing step of expansion ratio 2 at Re_D 800 in the gate: the reattachment length on
//! 16, 32 and 64 cells per step height against the published values 11.48 to 12.20 (S1), with its order and GCI (S2), steady
//! to 1e-7 (S3), and equal to the values of ADR 1379 (E1). The set-up is that of `bfs_step_re800_f969.rs`; the pressure solve
//! uses the AMG and each mesh starts from the solution of the coarser one, which keeps the run within the gate's time.

mod validation_common;

use rcfd_fv::convection::{ConvScheme, TvdLimiter};
use rcfd_fv::simple::{Coupling, SimpleSettings, SimpleSolver};
use rcfd_fv::{FixedValue, FvGeometry, Profile, ScalarField, VectorField, ZeroGradient};
use rcfd_mesh::gen::{backward_step, StepSpec};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;
use validation_common::*;

const L_IN: f64 = 2.0;
/// x_r/h of ADR 1379 (K3: DIC, every mesh from rest, steady to 1e-7) on 16, 32 and 64 cells per step height.
const K3: [(usize, f64); 3] = [(16, 11.239254), (32, 11.672040), (64, 11.796514)];
/// Row E1: two runs that both stop at 1e-7 may differ by this much.
const SAME: f64 = 5e-4;

/// The step with `n` cells per step height and `dx = 4 dy`, inlet channel 2 h, outlet at 40 h, mean inlet velocity 1,
/// Re_h 400 (Re_D 800), at rest.
fn solver(n: usize) -> SimpleSolver {
    let mesh = backward_step(StepSpec {
        l_in: L_IN,
        l_out: 40.0,
        h_in: 1.0,
        step: 1.0,
        depth: 0.1,
        n: [n / 2, 10 * n, n, n],
    })
    .unwrap();
    let geom = Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap());
    let mut u = VectorField::uniform("U", &geom, [0.0; 3]);
    let inlet: Vec<[f64; 3]> = geom
        .mesh
        .patch("inlet")
        .unwrap()
        .faces()
        .map(|f| {
            let s = geom.mesh.face_centres()[f][1] - 1.0;
            [6.0 * s * (1.0 - s), 0.0, 0.0]
        })
        .collect();
    u.set_bc(&geom, "inlet", Box::new(FixedValue(Profile::PerFace(inlet))))
        .unwrap();
    u.set_bc(&geom, "walls", Box::new(FixedValue::vector([0.0; 3])))
        .unwrap();
    u.set_bc(&geom, "outlet", Box::new(ZeroGradient)).unwrap();
    let mut p = ScalarField::uniform("p", &geom, 0.0);
    p.set_bc(&geom, "outlet", Box::new(FixedValue::scalar(0.0))).unwrap();
    let mut st = SimpleSettings::new(1.0 / 400.0, Coupling::Simplec);
    st.convection = ConvScheme::Tvd(TvdLimiter::VanLeer);
    st.h_from_solution = true;
    SimpleSolver::new(geom, u, p, st)
}

/// The solver on `n` cells per step height with the AMG pressure solve, started from the solution on `n / 2`: bilinear
/// weights 3/4 and 1/4 in each direction, the surrounding cell's value where a neighbour is missing.
fn solver_from(n: usize, coarse: &SimpleSolver) -> SimpleSolver {
    let fine = solver(n);
    let (hx, hy) = (8.0 / n as f64, 2.0 / n as f64);
    let key = |x: f64, y: f64| ((x / hx).floor() as i64, (y / hy).floor() as i64);
    let cells: HashMap<(i64, i64), usize> = coarse
        .geom
        .mesh
        .cell_centres()
        .iter()
        .enumerate()
        .map(|(c, x)| (key(x[0], x[1]), c))
        .collect();
    let (mut u, mut p) = (fine.u.clone(), fine.p.clone());
    for (c, x) in fine.geom.mesh.cell_centres().iter().enumerate() {
        let (i, j) = key(x[0], x[1]);
        let own = cells[&(i, j)];
        let side = |x: f64, h: f64, i: i64| if x / h - i as f64 > 0.5 { 1 } else { -1 };
        let (di, dj) = (side(x[0], hx, i), side(x[1], hy, j));
        let from = [
            (9.0 / 16.0, (i, j)),
            (3.0 / 16.0, (i + di, j)),
            (3.0 / 16.0, (i, j + dj)),
            (1.0 / 16.0, (i + di, j + dj)),
        ];
        (u.values[c], p.values[c]) = ([0.0; 3], 0.0);
        for (w, k) in from {
            let o = cells.get(&k).copied().unwrap_or(own);
            for (a, b) in u.values[c].iter_mut().zip(coarse.u.values[o]) {
                *a += w * b;
            }
            p.values[c] += w * coarse.p.values[o];
        }
    }
    let settings = fine.settings.clone();
    // a new solver, so that the face flux follows from the velocity carried over
    let mut s = SimpleSolver::new(fine.geom.clone(), u, p, settings);
    s.amg_pressure = true;
    s
}

/// Reattachment length in step heights: the last change from negative to positive u in the first cell row above the floor,
/// linearly interpolated (ADR 0060); NaN when there is none.
fn reattachment(s: &SimpleSolver) -> f64 {
    let cc = s.geom.mesh.cell_centres();
    let floor = cc.iter().map(|c| c[1]).fold(f64::INFINITY, f64::min);
    let mut row: Vec<(f64, f64)> = (0..cc.len())
        .filter(|&c| (cc[c][1] - floor).abs() < 1e-9 && cc[c][0] > L_IN)
        .map(|c| (cc[c][0] - L_IN, s.u.values[c][0]))
        .collect();
    row.sort_by(|a, b| a.0.total_cmp(&b.0));
    row.windows(2)
        .filter(|w| w[0].1 < 0.0 && w[1].1 >= 0.0)
        .map(|w| w[0].0 - w[0].1 / (w[1].1 - w[0].1) * (w[1].0 - w[0].0))
        .next_back()
        .unwrap_or(f64::NAN)
}

/// Iterate until `max(res_u, res_p) < tol` or `cap`; true when it got there.
fn converge(name: &str, s: &mut SimpleSolver, tol: f64, cap: usize) -> bool {
    let t0 = Instant::now();
    let (mut it, mut res) = (0, f64::INFINITY);
    while it < cap && res >= tol {
        let i = s.iterate();
        it += 1;
        res = i.res_u.max(i.res_p);
        if !(i.res_u.is_finite() && i.res_p.is_finite()) {
            res = f64::NAN;
            break;
        }
    }
    println!(
        "RUN {name}: {} cells, {it} iterations, residual {res:.2e}, x_r/h {:.6}, {:.0} s",
        s.geom.n_cells(),
        reattachment(s),
        t0.elapsed().as_secs_f64()
    );
    res < tol
}

/// Row E1 for one mesh: whether `x` is the recorded value of ADR 1379.
fn same_as_k3(n: usize, x: f64) -> bool {
    let k3 = K3.iter().find(|r| r.0 == n).unwrap().1;
    (x - k3).abs() <= SAME
}

/// The solution on N = 8, only a start.
fn start() -> SimpleSolver {
    let mut s = solver(8);
    converge("N 8 (start)", &mut s, 1e-7, 8000);
    s
}

#[test]
fn s1_to_s3_step_at_re_d_800_reattaches_within_the_published_values() {
    let mut c = Checks::default();
    let mut s = solver(16);
    s.amg_pressure = true;
    let mut x_r = Vec::new();
    for (n, k3) in K3 {
        if n > 16 {
            s = solver_from(n, &s);
        }
        let steady = converge(&format!("N {n}"), &mut s, 1e-7, 8000);
        let x = reattachment(&s);
        c.is_true(&format!("S3 N {n} steady"), steady, &format!("x_r/h {x:.6}"));
        c.is_true(
            &format!("E1 N {n} against {k3} of ADR 1379"),
            same_as_k3(n, x),
            &format!("difference {:+.2e}, limit {SAME:.0e}", x - k3),
        );
        x_r.push(x);
    }
    let band: Vec<f64> = read_rows(&reference_dir().join("bfs_er2_re800_xr_literature.csv"))
        .iter()
        .map(|r| r[1].parse().unwrap())
        .collect();
    let lo = band.iter().copied().fold(f64::INFINITY, f64::min);
    let hi = band.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    assert_eq!((band.len(), lo, hi), (10, 11.48, 12.20));
    c.is_true(
        &format!("S1 x_r/h at N 64 in {lo} to {hi}"),
        (lo..=hi).contains(&x_r[2]),
        &format!("{:.4}", x_r[2]),
    );
    let p = observed_order(x_r[0], x_r[1], x_r[2], 2.0);
    c.at_least("S2 observed order", p, 0.9);
    c.at_most("S2 GCI", gci_fine(x_r[1], x_r[2], p, 2.0), 0.03);
    c.finish();
}

#[test]
fn f2_the_coarse_step_by_the_same_path_gives_the_recorded_value() {
    let mut s = solver_from(16, &start());
    let steady = converge("N 16", &mut s, 1e-7, 8000);
    let x = reattachment(&s);
    let mut c = Checks::default();
    c.is_true("F2 steady", steady, &format!("x_r/h {x:.6}"));
    c.is_true("F2 the value of ADR 1379", same_as_k3(16, x), &format!("{x:.6}"));
    // the negative control of E1: ADR 1379's value for an inlet channel of 20 h is another flow
    c.is_true(
        "control: 11.779267 is refused at N 64",
        !same_as_k3(64, 11.779267),
        "refused",
    );
    c.finish();
}

#[test]
#[ignore = "heavy record (ADR 1392, E2): two runs at a tight end"]
fn e2_the_pressure_solver_and_the_start_do_not_move_the_solution() {
    let mut rest = solver(16);
    let mut carried = solver_from(16, &start());
    converge("N 16, DIC, from rest", &mut rest, 1e-12, 20000);
    converge("N 16, AMG, from N 8", &mut carried, 1e-12, 20000);
    let centred = |s: &SimpleSolver| {
        let mean = s.p.values.iter().sum::<f64>() / s.p.values.len() as f64;
        s.p.values.iter().map(|p| p - mean).collect::<Vec<f64>>()
    };
    let comp = |s: &SimpleSolver, k: usize| s.u.values.iter().map(|v| v[k]).collect::<Vec<f64>>();
    let relative = |a: Vec<f64>, b: Vec<f64>| {
        let d = a.iter().zip(&b).map(|(x, y)| (x - y).abs()).fold(0.0, f64::max);
        d / b.iter().map(|y| y.abs()).fold(0.0, f64::max)
    };
    let m = [
        relative(comp(&carried, 0), comp(&rest, 0)),
        relative(comp(&carried, 1), comp(&rest, 1)),
        relative(centred(&carried), centred(&rest)),
    ];
    println!("E2 ux {:.2e}, uy {:.2e}, p {:.2e} (limit 1e-8)", m[0], m[1], m[2]);
    assert!(m.iter().all(|v| *v <= 1e-8), "E2: {m:?}");
}
