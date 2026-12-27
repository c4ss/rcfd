//! ADR 1693 G7, F-1555: a hash of every field of six short runs of the variable-density solver without species. The registration
//! compares the printed lines of the commit before the change with those after it, in one hosted run; so this file uses only what
//! both commits have, and holds no recorded value.

use rcfd_core::fluids::{CubicEos, CubicKind, R_UNIVERSAL};
use rcfd_fv::bc::FixedValue;
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::realgas::RealGas;
use rcfd_fv::simple::Coupling;
use rcfd_fv::varden::{DensityMode, IdealGas, Property, TransientSettings, VarDensitySolver, VdSettings};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_mesh::gen::box_2d;
use std::sync::Arc;

/// FNV-1a over the bits of `v`.
fn hash(h: &mut u64, v: impl IntoIterator<Item = f64>) {
    for b in v.into_iter().flat_map(|x| x.to_bits().to_le_bytes()) {
        *h = (*h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
    }
}

/// A cavity with a hot wall and a moving lid, under gravity.
fn run(mode: DensityMode, real: bool, scheme: Option<TimeScheme>) -> u64 {
    let mesh = box_2d(10, 10, 0.05, 0.05, false, false).unwrap();
    let g = Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap());
    let mut u = VectorField::uniform("U", &g, [0.0; 3]);
    for (p, v) in [("xmin", 0.0), ("xmax", 0.0), ("ymin", 0.0), ("ymax", 0.5)] {
        u.set_bc(&g, p, Box::new(FixedValue::vector([v, 0.0, 0.0]))).unwrap();
    }
    let p0 = 101_325.0;
    let p = ScalarField::uniform("p", &g, if mode == DensityMode::Compressible { p0 } else { 0.0 });
    let mut t = ScalarField::uniform("T", &g, 350.0);
    t.set_bc(&g, "xmin", Box::new(FixedValue::scalar(400.0))).unwrap();
    // carbon dioxide
    let w = 0.0440095;
    let gas = IdealGas {
        r: R_UNIVERSAL / w,
        cp: 850.0,
    };
    let (mu, k) = (Property::Constant(2e-5), Property::Constant(0.03));
    let mut s = VdSettings::new(gas, mu, k, Coupling::Simplec);
    s.mode = mode;
    s.reference_pressure = p0;
    s.gravity = [0.0, -9.81, 0.0];
    if real {
        let eos = CubicEos::new(CubicKind::PengRobinson, 304.13, 7.3773e6, 0.22394, w).unwrap();
        s.real = Some(RealGas { eos, cp0: gas.cp });
    }
    s.transient = scheme.map(|scheme| TransientSettings {
        scheme,
        max_inner: 20,
        tol: 1e-9,
    });
    let mut sol = VarDensitySolver::new(g, u, p, t, s).unwrap();
    for _ in 0..10 {
        if scheme.is_some() {
            sol.advance(0.01).unwrap();
        } else {
            sol.iterate();
        }
    }
    let mut h = 0xcbf2_9ce4_8422_2325;
    hash(&mut h, sol.u.values.iter().flatten().copied());
    for f in [&sol.p.values, &sol.t.values, &sol.rho, &sol.phi, &sol.mach()] {
        hash(&mut h, f.iter().copied());
    }
    assert!(sol.t.values.iter().chain(&sol.p.values).all(|x| x.is_finite()));
    h
}

#[test]
#[ignore = "prints hashes for the comparison of two commits (ADR 1693 G7); it holds nothing alone"]
fn g7_hashes_of_runs_without_species() {
    use DensityMode::{Compressible, LowMach};
    use TimeScheme::{Bdf2, ImplicitEuler};
    for (name, mode, real, scheme) in [
        ("compressible steady", Compressible, false, None),
        ("compressible euler", Compressible, false, Some(ImplicitEuler)),
        ("compressible bdf2", Compressible, false, Some(Bdf2)),
        ("low mach euler", LowMach, false, Some(ImplicitEuler)),
        ("low mach steady", LowMach, false, None),
        ("real gas bdf2", Compressible, true, Some(Bdf2)),
    ] {
        println!("G7 {name}: {:016x}", run(mode, real, scheme));
    }
}
