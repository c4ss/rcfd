// ADR 1383: the record of this file, the primary ADR of its tests.
//! F-1314 (ADR 1383): the restart state of the three two-equation models by themselves. Rows B5 (the bits of the uninterrupted
//! run, steady and transient) and N2 (a state with a missing or short array is refused and changes nothing).

use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::{FixedValue, FvGeometry, VectorField};
use rcfd_mesh::gen::box_2d;
use rcfd_turb::kepsilon::KEpsilonVariant;
use rcfd_turb::komega_wilcox::KOmegaWilcox;
use rcfd_turb::{KEpsilon, KOmegaSst, RestartState};
use std::sync::Arc;

const NU: f64 = 1e-4;

fn geom() -> Arc<FvGeometry> {
    Arc::new(FvGeometry::new(Arc::new(box_2d(8, 10, 1.0, 1.0, true, false).unwrap())).unwrap())
}

/// A sheared flow between two walls that changes with the sweep `n`, and its flux.
fn flow(g: &FvGeometry, n: usize) -> (VectorField, Vec<f64>) {
    let speed = |y: f64| 1.0 + 0.1 * n as f64 + 4.0 * y * (1.0 - y);
    let mut u = VectorField::uniform("U", g, [0.0; 3]);
    for (v, x) in u.values.iter_mut().zip(g.mesh.cell_centres()) {
        *v = [speed(x[1]), 0.0, 0.0];
    }
    for wall in ["ymin", "ymax"] {
        u.set_bc(g, wall, Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    }
    let (areas, centres) = (g.mesh.face_area_vectors(), g.mesh.face_centres());
    let phi = areas.iter().zip(centres).map(|(s, x)| speed(x[1]) * s[0]).collect();
    (u, phi)
}

macro_rules! row_b5 {
    ($test:ident, $model:ty, $new:expr) => {
        #[test]
        fn $test() {
            for scheme in [
                None,
                Some(TimeScheme::ImplicitEuler),
                Some(TimeScheme::Bdf2),
                Some(TimeScheme::Bdf2Bounded),
            ] {
                let g = geom();
                let new: fn(Arc<FvGeometry>) -> $model = $new;
                let mut a = new(g.clone());
                let sweep = |m: &mut $model, n: usize| {
                    let (u, phi) = flow(&g, n);
                    if let Some(s) = scheme {
                        m.begin_step(0.01 * (1.0 + 0.2 * n as f64), s);
                    }
                    m.update(&u, &phi)
                };
                (0..5).for_each(|n| {
                    sweep(&mut a, n);
                });
                let state = a.restart_state();
                let mut b = new(g.clone());
                let fresh = bits(&b.restart_state());
                for (i, (name, v)) in state.iter().enumerate() {
                    let mut bad = state.clone();
                    bad[i].1 = [v.as_slice(), &[0.0]].concat();
                    let e = b.restore_state(&bad).expect_err(name);
                    assert!(e.contains(name.as_str()), "{name}: {e}");
                    bad.remove(i);
                    let e = b.restore_state(&bad).expect_err(name);
                    assert!(e.contains(name.as_str()), "{name}: {e}");
                    assert_eq!(
                        bits(&b.restart_state()),
                        fresh,
                        "{name}: a refusal changed the model"
                    );
                }
                b.restore_state(&state).unwrap();
                assert_eq!(
                    bits(&b.restart_state()),
                    bits(&state),
                    "{scheme:?}: after the restore"
                );
                for n in 5..9 {
                    let (x, y): (f64, f64) = (sweep(&mut a, n), sweep(&mut b, n));
                    assert_eq!(x.to_bits(), y.to_bits(), "{scheme:?}: the change of sweep {n}");
                }
                assert_eq!(
                    bits(&a.restart_state()),
                    bits(&b.restart_state()),
                    "{scheme:?}: B5"
                );
                assert_ne!(
                    bits(&a.restart_state()),
                    bits(&state),
                    "the sweeps after the restore do something"
                );
            }
        }
    };
}

fn bits(s: &RestartState) -> Vec<(String, Vec<u64>)> {
    s.iter()
        .map(|(n, v)| (n.clone(), v.iter().map(|x| x.to_bits()).collect()))
        .collect()
}

const WALLS: [&str; 2] = ["ymin", "ymax"];

row_b5!(b5_k_epsilon, KEpsilon, |g| KEpsilon::new(
    KEpsilonVariant::Standard,
    g,
    NU,
    &WALLS,
    0.01,
    0.01
)
.unwrap());
row_b5!(b5_k_omega_sst, KOmegaSst, |g| KOmegaSst::new(g, NU, &WALLS, 0.01, 10.0)
    .unwrap());
row_b5!(b5_k_omega_wilcox, KOmegaWilcox, |g| {
    let mut m = KOmegaWilcox::new(g, NU, &WALLS, 0.01, 10.0).unwrap();
    m.low_re = true;
    m
});
