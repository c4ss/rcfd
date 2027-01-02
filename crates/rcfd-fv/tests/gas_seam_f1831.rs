// ADR 1887: the record of this file, the primary ADR of its tests.
//! F-1831 (ADR 1887), request 2, row J5: a gas on a short piece with joined ends does not know where the piece is cut. The heat
//! varies along the piece, so that everything does; the same heat five cells further on gives the same field five cells further on,
//! and then other cells lie at the seam.

use rcfd_core::vec3;
use rcfd_fv::bc::FixedValue;
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::gradient::Limiter;
use rcfd_fv::seam::Seam;
use rcfd_fv::simple::Coupling;
use rcfd_fv::varden::{CellSources, DensityMode, IdealGas, Property, VarDensitySolver, VdSettings};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_mesh::gen::box_2d;
use std::f64::consts::TAU;
use std::sync::Arc;

const NX: usize = 16;
const NY: usize = 12;
const LX: f64 = 2.0;
const T: f64 = 300.0;
const P: f64 = 1e5;
const GAS: IdealGas = IdealGas { r: 287.0, cp: 1004.5 };

#[derive(Clone, Copy, Debug, Default)]
struct Kind {
    /// How far the cells lean: x moves by this times y.
    lean: f64,
    limited: bool,
    points: bool,
    faces: bool,
}

/// The settled flow with the heat moved on by `cut` columns; the values come back in the order of the heat.
fn piece(mode: DensityMode, kind: Kind, cut: usize) -> [Vec<f64>; 4] {
    let plain = box_2d(NX, NY, LX, 1.0, true, false).unwrap();
    let lean = |p: &[f64; 3]| [p[0] + kind.lean * p[1], p[1], p[2]];
    let mesh = plain.with_points(plain.points().iter().map(lean).collect()).unwrap();
    let mut geom = FvGeometry::new(Arc::new(mesh)).unwrap();
    if kind.points {
        geom = geom.with_point_fit();
    }
    let g = Arc::new(geom);
    let mut u = VectorField::uniform("U", &g, [0.0; 3]);
    let mut t = ScalarField::uniform("T", &g, T);
    for wall in ["ymin", "ymax"] {
        u.set_bc(&g, wall, Box::new(FixedValue::vector([0.0; 3]))).unwrap();
        t.set_bc(&g, wall, Box::new(FixedValue::scalar(T))).unwrap();
    }
    let level = if mode == DensityMode::Compressible { P } else { 0.0 };
    let p = ScalarField::uniform("p", &g, level);
    let k = 20.0;
    let mut s = VdSettings::new(GAS, Property::Constant(0.05), Property::Constant(k), Coupling::Simplec);
    s.mode = mode;
    s.reference_pressure = P;
    s.p_ref = (0, level);
    // about 2 m/s in the middle
    s.body_force = [8.0 * 0.05 * 2.0 / 1.16, 0.0, 0.0];
    (s.convection, s.energy_convection) = (ConvScheme::LinearUpwind, ConvScheme::LinearUpwind);
    s.linear_upwind_limiter = kind.limited.then_some(Limiter::BarthJespersenPoints);
    s.reconstructed_correction = kind.faces;
    s.keep_diagonal = true;
    (s.alpha_u, s.alpha_h) = (0.8, 0.9);
    for c in [&mut s.pressure_solver, &mut s.momentum_solver, &mut s.energy_solver] {
        c.tol_rel = 1e-8;
    }
    // the correction from the face fluxes goes with a source of momentum and not with the force
    let push = if kind.faces { 8.0 * 0.05 * 2.0 } else { 0.0 };
    if kind.faces {
        s.body_force = [0.0; 3];
    }
    let mut sol = VarDensitySolver::new(g.clone(), u, p, t, s).unwrap();
    let cc = g.mesh.cell_centres();
    let column = |c: usize| {
        (
            ((cc[c][0] - kind.lean * cc[c][1]) / LX * NX as f64).floor() as usize,
            cc[c][1],
        )
    };
    let heat = |c: usize| {
        let (i, y) = column(c);
        let x = ((i + NX - cut) % NX) as f64 + 0.5;
        // 100 K where the heat is largest, and uneven over the height
        8.0 * k * 100.0 * (1.0 + (TAU * x / NX as f64).sin()) * (0.5 + y)
    };
    sol.sources = Some(CellSources {
        momentum: vec![[push, 0.0, 0.0]; g.n_cells()],
        energy: (0..g.n_cells()).map(heat).collect(),
    });
    let start = sol.total_mass();
    for _ in 0..4000 {
        sol.iterate();
    }
    let last = sol.history.last().unwrap();
    let seam = Seam::of(&g).unwrap().unwrap();
    let rate = sol.mass_flow("xmax").unwrap().abs();
    let (mass, gap, b) = (
        sol.total_mass() / start - 1.0,
        seam.flux_gap(&sol.phi),
        sol.energy_balance(),
    );
    println!(
        "J5 {mode:?} {kind:?} cut {cut}: last change {:.1e}, mass flow {rate:.4e}; J6: mass {mass:.1e}, pairs {gap:.1e}, heat {:.1e}",
        last.max_du,
        b.rest() / b.sources
    );
    assert!(
        mass.abs() <= 1e-10 && gap <= 1e-12 && (b.rest() / b.sources).abs() <= 1e-6,
        "J6"
    );
    let mut at = vec![0; g.n_cells()];
    for c in 0..g.n_cells() {
        let (i, y) = column(c);
        at[((i + NX - cut) % NX) + NX * (y * NY as f64) as usize] = c;
    }
    let of = |v: &[f64]| at.iter().map(|&c| v[c]).collect::<Vec<f64>>();
    let speed = |k: usize| sol.u.values.iter().map(|u| u[k]).collect::<Vec<f64>>();
    let p = sol.absolute_pressure();
    [of(&speed(0)), of(&speed(1)), of(&p), of(&sol.t.values)]
}

/// Largest distance of each field, the velocities over the largest speed, the pressure over its level, and the temperature over its
/// rise; and the pressure over its own range.
fn apart(a: &[Vec<f64>; 4], b: &[Vec<f64>; 4]) -> [f64; 5] {
    let range = |v: &[f64]| v.iter().fold(f64::MIN, |m, &x| m.max(x)) - v.iter().fold(f64::MAX, |m, &x| m.min(x));
    let speed = (a[0].iter().zip(&a[1]))
        .map(|(u, v)| vec3::norm([*u, *v, 0.0]))
        .fold(0.0, f64::max);
    let far = |k: usize| (a[k].iter().zip(&b[k])).map(|(x, y)| (x - y).abs()).fold(0.0, f64::max);
    [
        far(0) / speed,
        far(1) / speed,
        far(2) / P,
        far(3) / range(&a[3]),
        far(2) / range(&a[2]),
    ]
}

fn cut_twice(kind: Kind) {
    let mut missed = Vec::new();
    for mode in [DensityMode::Compressible, DensityMode::LowMach] {
        let (a, b) = (piece(mode, kind, 0), piece(mode, kind, 5));
        let d = apart(&a, &b);
        println!(
            "J5 {mode:?} {kind:?}: u, v, p, T apart by {} (the last: p over its range)",
            d.map(|x| format!("{x:.1e}")).join(", ")
        );
        assert!(a.iter().flatten().all(|x| x.is_finite()));
        if d[..4].iter().any(|&x| x > 1e-8) {
            missed.push(format!("{mode:?} {kind:?}: {d:?}"));
        }
    }
    assert!(missed.is_empty(), "{missed:?}");
}

#[test]
fn j5_straight_cells() {
    cut_twice(Kind::default());
}

#[test]
fn j5_slanted_cells() {
    cut_twice(Kind {
        lean: 0.5,
        ..Kind::default()
    });
}

#[test]
fn j5_slanted_cells_with_the_limiter() {
    cut_twice(Kind {
        lean: 0.5,
        limited: true,
        ..Kind::default()
    });
}

#[test]
fn j5_slanted_cells_with_the_gradient_over_the_points() {
    cut_twice(Kind {
        lean: 0.5,
        points: true,
        ..Kind::default()
    });
}

#[test]
fn j5_slanted_cells_with_the_velocity_from_the_face_fluxes() {
    cut_twice(Kind {
        lean: 0.5,
        faces: true,
        ..Kind::default()
    });
}
