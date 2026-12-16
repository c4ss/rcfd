//! F-1073 (ADR 1121): the rotating terms of a speed history on the transient integrator, `Integrator::with_rotation`.
//! Check G1 of the registration: a point mass on isotropic springs, Coriolis and spin softening on, constant speed; the
//! forward and backward whirl circles of the trapezoidal rule, phase `2 atan(l dt/2)` per step, exact for the discrete
//! problem.

use rcfd_fem::transient::{Integrator, LoadTable, TransientOptions};
use rcfd_linalg::CsrMatrix;

const MASS: f64 = 1.0;
const STIFFNESS: f64 = 100.0;
const SPEED: f64 = 3.0;
const DT: f64 = 0.01;
const STEPS: u64 = 1000;
const AMPLITUDE: f64 = 1e-3;

/// The whirl of one circle: `sign` +1 forward (`l = w0 - Omega`), -1 backward (`l = w0 + Omega`); the relative error after
/// `STEPS` steps against `A (cos N th, sign sin N th)`.
fn whirl_error(sign: f64) -> f64 {
    let w0 = (STIFFNESS / MASS).sqrt();
    let l = w0 - sign * SPEED;
    let diagonal = |v: f64| CsrMatrix::from_triplets(2, vec![(0, 0, v), (1, 1, v)]);
    // C = m [a x] in the plane normal to a = z; M_perp = m I in that plane.
    let c = CsrMatrix::from_triplets(2, vec![(0, 1, -MASS), (1, 0, MASS)]);
    let t_end = (STEPS as f64 + 1.0) * DT;
    let mut it = Integrator::from_matrices(diagonal(STIFFNESS), diagonal(MASS), &[], &TransientOptions::new(DT))
        .unwrap()
        .with_rotation(
            Some(&c),
            Some(&diagonal(MASS)),
            LoadTable::constant(SPEED, 0.0, t_end).unwrap(),
        )
        .unwrap();
    it.start(0.0, &[AMPLITUDE, 0.0], &[0.0, sign * AMPLITUDE * l]).unwrap();
    it.run(STEPS).unwrap();
    let u = it.displacement().unwrap();
    let phase = STEPS as f64 * 2.0 * (l * DT / 2.0).atan();
    let want = [AMPLITUDE * phase.cos(), sign * AMPLITUDE * phase.sin()];
    ((u[0] - want[0]).powi(2) + (u[1] - want[1]).powi(2)).sqrt() / AMPLITUDE
}

#[test]
fn g1_point_mass_whirl_circles() {
    let forward = whirl_error(1.0);
    let backward = whirl_error(-1.0);
    println!("G1 forward (l = 7): {forward:.3e}; backward (l = 13): {backward:.3e} (limit 1e-9)");
    assert!(forward <= 1e-9, "G1 forward {forward:e} above 1e-9");
    assert!(backward <= 1e-9, "G1 backward {backward:e} above 1e-9");
}
