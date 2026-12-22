//! F-1211 (ADR 1296): the centrifugal pre-stress and the Euler term on the transient integrator,
//! `Integrator::with_prestress`. A point on springs with a tension stiffness `s omega^2` under `omega = 1 + t`, against its
//! equation in the fixed frame, which has neither the Coriolis, the Euler nor the softening term (W1, W2, N2); the equation
//! of motion formed here at each step (A1, A2); the number of factorisations (F1).

use rcfd_fem::transient::{Integrator, LoadTable, TransientOptions};
use rcfd_linalg::CsrMatrix;

const MASS: f64 = 1.0;
const SPRING: f64 = 100.0;
const TENSION: f64 = 1.2;
const END: f64 = 4.0;
const SIZE: f64 = 1e-3;
/// Position and velocity at t = 0 in the fixed frame.
const X0: [f64; 3] = [1e-3, 0.0, 0.5e-3];
const V0: [f64; 3] = [0.0, 6e-3, 2e-3];

type M3 = [[f64; 3]; 3];
const UNIT: M3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
const PLANE: M3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0; 3]];
/// `[a x]` for a = z.
const CROSS: M3 = [[0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0; 3]];

fn csr(m: M3, factor: f64) -> CsrMatrix {
    let entries = (0..9).map(|k| (k / 3, k % 3, factor * m[k / 3][k % 3]));
    CsrMatrix::from_triplets(3, entries.collect())
}

fn times(m: M3, factor: f64, x: &[f64]) -> [f64; 3] {
    [0, 1, 2].map(|i| factor * (0..3).map(|j| m[i][j] * x[j]).sum::<f64>())
}

/// The point with `sigma` times the tension stiffness and `euler` times the Euler matrix, started at the state of the module.
fn point(dt: f64, speed: LoadTable, sigma: f64, euler: f64, coriolis: bool) -> Integrator {
    let c = csr(CROSS, MASS);
    let mut it = Integrator::from_matrices(csr(UNIT, SPRING), csr(UNIT, MASS), &[], &TransientOptions::new(dt))
        .unwrap()
        .with_rotation(coriolis.then_some(&c), Some(&csr(PLANE, MASS)), speed.clone())
        .unwrap()
        .with_prestress(&csr(UNIT, sigma * TENSION), &csr(CROSS, euler * MASS))
        .unwrap();
    // u' = X' - omega a x X at theta = 0.
    let w = speed.value(0.0).unwrap();
    let turn = times(CROSS, w, &X0);
    it.start(0.0, &X0, &[V0[0] - turn[0], V0[1] - turn[1], V0[2] - turn[2]])
        .unwrap();
    it
}

/// omega = 1 + t.
fn ramp() -> LoadTable {
    LoadTable::new(vec![(0.0, 1.0), (END + 1.0, END + 2.0)]).unwrap()
}

/// One component of `m X'' + (k + s (1 + t)^2) X = 0` at `END`, by its Taylor series, then the caller turns it.
fn fixed_frame(mut x: f64, mut v: f64) -> f64 {
    let steps = 80;
    let h = END / steps as f64;
    let (q0, q1, q2) = (SPRING + TENSION, 2.0 * TENSION, TENSION);
    for n in 0..steps {
        let t = n as f64 * h;
        let a = [q0 + q1 * t + q2 * t * t, q1 + 2.0 * q2 * t, q2].map(|q| q / MASS);
        let mut c = vec![x, v];
        for j in 0..30usize {
            let sum: f64 = (0..=j.min(2)).map(|i| a[i] * c[j - i]).sum();
            c.push(-sum / ((j + 2) * (j + 1)) as f64);
        }
        x = c.iter().rev().fold(0.0, |s, ci| s * h + ci);
        v = (1..c.len()).rev().fold(0.0, |s, i| s * h + i as f64 * c[i]);
    }
    x
}

/// The largest component error at `END` over 1e-3.
fn error(dt: f64, sigma: f64, euler: f64) -> f64 {
    let mut it = point(dt, ramp(), sigma, euler, true);
    it.run((END / dt).round() as u64).unwrap();
    let u = it.displacement().unwrap();
    let x = [0, 1, 2].map(|i| fixed_frame(X0[i], V0[i]));
    let (s, c) = (END + 0.5 * END * END).sin_cos();
    let want = [c * x[0] + s * x[1], c * x[1] - s * x[0], x[2]];
    println!("  dt {dt:e}: u {u:?}, fixed frame {want:?}");
    (0..3).fold(0.0f64, |m, i| m.max((u[i] - want[i]).abs())) / SIZE
}

#[test]
fn w1_w2_n2_the_point_obeys_its_equation_in_the_fixed_frame() {
    let (coarse, fine) = (error(1e-3, 1.0, 1.0), error(5e-4, 1.0, 1.0));
    println!("W1 {fine:.4e} (limit <= 1e-3)");
    println!("W2 ratio {:.5} (3.9 to 4.1)", coarse / fine);
    let controls = [(0.0, 1.0), (1.0, 0.0), (1.0, -1.0)].map(|(sigma, euler)| error(5e-4, sigma, euler));
    println!("N2 without K_sigma, without Euler, Euler reversed: {controls:?} (limit >= 0.05)");
    assert!(fine <= 1e-3, "W1");
    assert!((3.9..=4.1).contains(&(coarse / fine)), "W2");
    assert!(controls.iter().all(|&e| e >= 0.05), "N2");
}

/// The largest residual of the equation of motion at the start and after each of 100 steps, over its largest term.
fn residual(coriolis: bool) -> f64 {
    let mut it = point(5e-4, ramp(), 1.0, 1.0, coriolis);
    let mut worst = 0.0f64;
    for n in 0..=100 {
        if n > 0 {
            it.step().unwrap();
        }
        let w = 1.0 + it.time().unwrap();
        let (u, v, a) = (
            it.displacement().unwrap(),
            it.velocity().unwrap(),
            it.acceleration().unwrap(),
        );
        let terms = [
            times(UNIT, MASS, &a),
            times(CROSS, if coriolis { 2.0 * w * MASS } else { 0.0 }, &v),
            times(UNIT, SPRING + w * w * TENSION, &u),
            times(PLANE, -w * w * MASS, &u),
            times(CROSS, MASS, &u),
        ];
        let size = terms.iter().flatten().fold(0.0f64, |m, x| m.max(x.abs()));
        for i in 0..3 {
            worst = worst.max(terms.iter().map(|t| t[i]).sum::<f64>().abs() / size);
        }
        // The library's own residual has the new terms too.
        let own = it
            .equilibrium_residual()
            .unwrap()
            .iter()
            .fold(0.0f64, |m, x| m.max(x.abs()));
        worst = worst.max(own / size);
    }
    worst
}

#[test]
fn a1_a2_the_equation_of_motion_holds_with_the_skew_term() {
    let (with, without) = (residual(true), residual(false));
    println!("A1 {with:.3e} (limit <= 1e-10)");
    // The effective matrix without Coriolis: its symmetric terms and beta dt^2 alpha E.
    let skew = 0.25 * 5e-4 * 5e-4 * MASS * (CROSS[1][0] - CROSS[0][1]) / 2.0;
    println!("A2 skew part {skew:.3e} (limit > 0); residual without Coriolis {without:.3e} (limit <= 1e-10)");
    assert!(with <= 1e-10, "A1");
    assert!(skew > 0.0 && without <= 1e-10, "A2");
}

#[test]
fn f1_a_factor_is_kept_only_for_the_same_speed_and_acceleration() {
    let count = |dt: f64, table: Vec<(f64, f64)>, steps: u64| {
        let mut it = point(dt, LoadTable::new(table).unwrap(), 1.0, 1.0, true);
        it.run(steps).unwrap();
        it.rotating_factorisations()
    };
    let ramp = count(0.01, vec![(0.0, 1.0), (1.0, 2.0)], 50);
    let constant = count(0.01, vec![(0.0, 3.0), (1.0, 3.0)], 50);
    // The peak at 4.5 steps of 1/8: omega at steps 4 and 5 is equal in its bits, alpha is not.
    let peak = count(0.125, vec![(0.0, 1.0), (0.5625, 1.5625), (1.125, 1.0)], 8);
    println!("F1 ramp {ramp} (50), constant {constant} (1), peak {peak} (8)");
    assert_eq!([ramp, constant, peak], [50, 1, 8], "F1");
}

#[test]
fn the_terms_need_the_speed_table_and_the_size_of_the_problem() {
    let bare =
        || Integrator::from_matrices(csr(UNIT, SPRING), csr(UNIT, MASS), &[], &TransientOptions::new(0.01)).unwrap();
    assert!(bare().with_prestress(&csr(UNIT, 1.0), &csr(CROSS, 1.0)).is_err());
    let small = CsrMatrix::from_triplets(2, vec![(0, 0, 1.0), (1, 1, 1.0)]);
    let it = bare().with_rotation(None, None, ramp()).unwrap();
    assert!(it.with_prestress(&small, &csr(CROSS, 1.0)).is_err());
}
