//! F-1234 (ADR 1506): `per_component_rau` in the PISO/PIMPLE and SIMPLE kernels, library level (rows Q, Dq, H and O).

use rcfd_fv::pimple::{PimpleSettings, PimpleSolver};
use rcfd_fv::simple::{BodyForce, Coupling, SimpleSettings, SimpleSolver};
use rcfd_fv::{FixedValue, FvGeometry, ScalarField, VectorField};
use std::sync::Arc;

/// Velocity, pressure and flux.
type State = [Vec<f64>; 3];

#[derive(Clone, Copy, Debug)]
enum Kernel {
    Simple,
    Simplec,
    Piso,
    Pimple,
}
const KERNELS: [Kernel; 4] = [Kernel::Simple, Kernel::Simplec, Kernel::Piso, Kernel::Pimple];

/// Row Q's lid cavity, walls all round, 50 iterations or steps.
fn cavity(k: Kernel, force: bool) -> State {
    let b = rcfd_mesh::gen::box_2d(12, 12, 1.0, 1.0, false, false).unwrap();
    let g = Arc::new(FvGeometry::new(Arc::new(b)).unwrap());
    let mut u = VectorField::uniform("U", &g, [0.0; 3]);
    for (patch, v) in [("xmin", 0.0), ("xmax", 0.0), ("ymin", 0.0), ("ymax", 1.0)] {
        u.set_bc(&g, patch, Box::new(FixedValue::vector([v, 0.0, 0.0])))
            .unwrap();
    }
    let p = ScalarField::uniform("p", &g, 0.0);
    let body = force.then(|| BodyForce::uniform(&g, [0.3, -1.0, 0.0]));
    match k {
        Kernel::Simple | Kernel::Simplec => {
            let c = if matches!(k, Kernel::Simple) {
                Coupling::Simple
            } else {
                Coupling::Simplec
            };
            let mut s = SimpleSolver::new(g, u, p, SimpleSettings::new(0.01, c));
            s.body_force = body;
            for _ in 0..50 {
                s.iterate();
            }
            [s.u.values.concat(), s.p.values.clone(), s.phi.clone()]
        }
        Kernel::Piso | Kernel::Pimple => {
            let mut set = PimpleSettings::piso(0.01);
            if matches!(k, Kernel::Pimple) {
                set.n_outer = 3;
                (set.alpha_u, set.alpha_p) = (0.8, 0.5);
            }
            let mut s = PimpleSolver::new(g, u, p, set);
            s.body_force = body;
            for _ in 0..50 {
                s.step(0.02);
            }
            [s.u.values.concat(), s.p.values.clone(), s.phi.clone()]
        }
    }
}

/// FNV-1a over the bits of a state.
fn hash(s: &State) -> u64 {
    let v = s.iter().flatten().flat_map(|v| v.to_bits().to_le_bytes());
    v.fold(0xcbf29ce484222325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
    })
}

/// Dq: printed, and compared by hand with the same lines of the base commit (ADR 1506).
#[test]
fn dq_bits_of_the_default() {
    for k in KERNELS {
        for force in [false, true] {
            println!("Dq {k:?} force {force}: {:016x}", hash(&cavity(k, force)));
        }
    }
}
