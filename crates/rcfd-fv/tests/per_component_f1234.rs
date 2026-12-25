//! F-1234 (ADR 1506): `per_component_rau` in the PISO/PIMPLE and SIMPLE kernels, library level (rows Q, Dq, H and O).

use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::pimple::{PimpleSettings, PimpleSolver};
use rcfd_fv::simple::{BodyForce, Coupling, SimpleSettings, SimpleSolver};
use rcfd_fv::varden::{DensityMode, IdealGas, Property, TransientSettings, VarDensitySolver, VdSettings};
use rcfd_fv::{FixedValue, FvGeometry, Profile, ScalarField, Symmetry, VectorField};
use rcfd_mesh::gen::{box_mesh, warp, Grading};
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
fn cavity(k: Kernel, force: bool, own: bool) -> State {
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
            let mut set = SimpleSettings::new(0.01, c);
            set.per_component_rau = own;
            let mut s = SimpleSolver::new(g, u, p, set);
            s.body_force = body;
            for _ in 0..50 {
                s.iterate();
            }
            [s.u.values.concat(), s.p.values.clone(), s.phi.clone()]
        }
        Kernel::Piso | Kernel::Pimple => {
            let mut set = PimpleSettings::piso(0.01);
            set.per_component_rau = own;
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
            println!("Dq {k:?} force {force}: {:016x}", hash(&cavity(k, force, false)));
        }
    }
}

/// Largest absolute value, infinite if one is not finite.
fn largest(it: impl IntoIterator<Item = f64>) -> f64 {
    it.into_iter().fold(
        0.0,
        |m: f64, x| if x.is_finite() { m.max(x.abs()) } else { f64::INFINITY },
    )
}

#[test]
fn q_equal_diagonals_give_the_default() {
    for k in KERNELS {
        for force in [false, true] {
            let (a, b) = (cavity(k, force, true), cavity(k, force, false));
            let d =
                [0, 1, 2].map(|i| largest(a[i].iter().zip(&b[i]).map(|(x, y)| x - y)) / largest(b[i].iter().copied()));
            println!(
                "Q {k:?} force {force}: u {:.1e}, p {:.1e}, flux {:.1e}",
                d[0], d[1], d[2]
            );
            assert!(d.iter().all(|d| *d <= 1e-10));
        }
    }
}

/// H: a body force in a closed thin layer between symmetry planes is balanced by the pressure.
#[test]
fn h_a_balanced_body_force_moves_nothing_in_a_thin_layer() {
    for k in [Kernel::Simple, Kernel::Simplec, Kernel::Piso] {
        for own in [true, false] {
            let b = box_mesh([8, 8, 1], [1.0, 1.0, 0.01], [Grading::Uniform; 3]).unwrap();
            let g = Arc::new(FvGeometry::new(Arc::new(b)).unwrap());
            let mut u = VectorField::uniform("U", &g, [0.0; 3]);
            for patch in ["xmin", "xmax", "ymin", "ymax"] {
                u.set_bc(&g, patch, Box::new(FixedValue::vector([0.0; 3]))).unwrap();
            }
            for patch in ["zmin", "zmax"] {
                u.set_bc(&g, patch, Box::new(Symmetry)).unwrap();
            }
            // amendment 2 of ADR 1506: PISO starts from the balance, or the row measures how slowly the start dies out
            let mut p = ScalarField::uniform("p", &g, 0.0);
            if matches!(k, Kernel::Piso) {
                p.values = g.mesh.cell_centres().iter().map(|c| -c[1]).collect();
            }
            let body = Some(BodyForce::uniform(&g, [0.0, -1.0, 0.0]));
            let speed = if matches!(k, Kernel::Piso) {
                let mut set = PimpleSettings::piso(0.01);
                set.per_component_rau = own;
                let mut s = PimpleSolver::new(g, u, p, set);
                s.body_force = body;
                for _ in 0..20 {
                    s.step(0.02);
                }
                largest(s.u.values.iter().flatten().copied())
            } else {
                let c = if matches!(k, Kernel::Simple) {
                    Coupling::Simple
                } else {
                    Coupling::Simplec
                };
                let mut set = SimpleSettings::new(0.01, c);
                set.per_component_rau = own;
                let mut s = SimpleSolver::new(g, u, p, set);
                s.body_force = body;
                // amendment 1 of ADR 1506: without it simplec does not come to rest in any box
                s.wall_pressure_trapezoid = matches!(k, Kernel::Simplec);
                for _ in 0..300 {
                    s.iterate();
                }
                largest(s.u.values.iter().flatten().copied())
            };
            println!("H {k:?} per component {own}: largest speed {speed:.1e} sqrt(gL)");
            assert!(!own || speed <= 1e-8);
        }
    }
}

/// O, printed: ADR 1479's flat layer of 2 degrees, plain and turned about its axis.
#[test]
fn o_a_thin_layer_oblique_to_the_axes() {
    const R: f64 = 0.01;
    const U: f64 = 0.01;
    for turn in [0.0_f64, 45.0] {
        for own in [false, true] {
            let b = box_mesh([20, 8, 1], [0.1, 1.0, 1.0], [Grading::Uniform; 3]).unwrap();
            let r = |s: f64| R * (0.01 + 0.99 * s);
            let (sn, cs) = turn.to_radians().sin_cos();
            let m = warp(&b, |p| {
                let (y, z) = (r(p[1]), (p[2] - 0.5) * 2.0_f64.to_radians() * r(0.5 / 8.0));
                [p[0], cs * y - sn * z, sn * y + cs * z]
            });
            let g = Arc::new(FvGeometry::new(Arc::new(m.unwrap())).unwrap());
            let speed = |c: [f64; 3]| 1.5 * U * (1.0 - ((cs * c[1] + sn * c[2]) / R).powi(2));
            let mut u = VectorField::from_fn("U", &g, |c| [speed(c), 0.0, 0.0]);
            let inlet: Vec<_> = g
                .mesh
                .patch("xmin")
                .unwrap()
                .faces()
                .map(|f| [speed(g.mesh.face_centres()[f]), 0.0, 0.0])
                .collect();
            u.set_bc(&g, "xmin", Box::new(FixedValue(Profile::PerFace(inlet))))
                .unwrap();
            u.set_bc(&g, "ymax", Box::new(FixedValue::vector([0.0; 3]))).unwrap();
            for side in ["ymin", "zmin", "zmax"] {
                u.set_bc(&g, side, Box::new(Symmetry)).unwrap();
            }
            let mut p = ScalarField::uniform("p", &g, 0.0);
            p.set_bc(&g, "xmax", Box::new(FixedValue::scalar(0.0))).unwrap();
            let gas = IdealGas {
                r: 101_325.0 / 3e5,
                cp: 1000.0,
            };
            let mut s = VdSettings::new(
                gas,
                Property::Constant(1.0),
                Property::Constant(1e-3),
                Coupling::Simplec,
            );
            s.mode = DensityMode::LowMach;
            s.transient = Some(TransientSettings::new(TimeScheme::ImplicitEuler));
            s.per_component_rau = own;
            let t = ScalarField::uniform("T", &g, 300.0);
            let mut s = VarDensitySolver::new(g, u, p, t, s).unwrap();
            let (mut bad, mut fastest) = (None, 0.0_f64);
            for n in 1..=200 {
                let ok = s.advance(0.01).is_ok();
                let v = largest(s.u.values.iter().flatten().copied());
                fastest = fastest.max(v);
                if !ok || !v.is_finite() {
                    bad = Some(n);
                    break;
                }
            }
            // the largest speed over the cell length bounds this layer's Courant number closely
            println!("O turned {turn}, per component {own}: first non-finite step {bad:?}, fastest {fastest:.2e} m/s, Courant about {:.2e}", fastest * 0.01 / 0.005);
        }
    }
}
