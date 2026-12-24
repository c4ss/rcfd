//! F-1228 (ADR 1479): why the variable-density solver runs away in a pipe flow on a thin wedge. ADR 1195's rows B2 and B10,
//! with one switch changed at a time.

use rcfd_core::vec3;
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::simple::Coupling;
use rcfd_fv::varden::{DensityMode, IdealGas, Property, TransientSettings, VarDensitySolver, VdSettings};
use rcfd_fv::{FixedValue, FvGeometry, Profile, ScalarField, Symmetry, VectorField};
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::{box_mesh, warp, Grading};
use std::sync::Arc;

const R: f64 = 0.01;
const L: f64 = 0.1;
const NX: usize = 20;
const F_AXIS: f64 = 0.01;
const RHO: f64 = 1000.0;
const U: f64 = 0.01;
const DT: f64 = 0.01;
const STEPS: usize = 200;

/// The mesh, and the axial velocity at a point.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Shape {
    /// ADR 1195's wedge of this many degrees.
    Wedge(f64),
    /// A flat layer as long and as high as the wedge and as thick as its axis cell; planes along the axes.
    Flat(f64),
}

impl Shape {
    fn geometry(self, nr: usize) -> Arc<FvGeometry> {
        let b = box_mesh([NX, nr, 1], [L, 1.0, 1.0], [Grading::Uniform; 3]).unwrap();
        let r = |s: f64| R * (F_AXIS + (1.0 - F_AXIS) * s);
        let m = warp(&b, |p| match self {
            Shape::Wedge(deg) => {
                let (s, c) = ((p[2] - 0.5) * deg.to_radians()).sin_cos();
                [p[0], r(p[1]) * c, r(p[1]) * s]
            }
            Shape::Flat(deg) => [p[0], r(p[1]), (p[2] - 0.5) * deg.to_radians() * r(0.5 / nr as f64)],
        });
        Arc::new(FvGeometry::new(Arc::new(m.unwrap())).unwrap())
    }

    fn speed(self, c: [f64; 3]) -> f64 {
        match self {
            Shape::Wedge(_) => 2.0 * U * (1.0 - (c[1] * c[1] + c[2] * c[2]) / (R * R)),
            Shape::Flat(_) => 1.5 * U * (1.0 - c[1] * c[1] / (R * R)),
        }
    }
}

/// B2's and B10's solver; `exact_sides` puts the exact velocity on the side planes in place of `Symmetry`.
fn solver(shape: Shape, nr: usize, exact_sides: bool, tweak: &dyn Fn(&mut VdSettings)) -> VarDensitySolver {
    let g = shape.geometry(nr);
    let exact = |patch: &str| {
        let fc = g.mesh.face_centres();
        let faces = g.mesh.patch(patch).unwrap().faces();
        Box::new(FixedValue(Profile::PerFace(
            faces.map(|f| [shape.speed(fc[f]), 0.0, 0.0]).collect(),
        )))
    };
    let mut u = VectorField::from_fn("U", &g, |c| [shape.speed(c), 0.0, 0.0]);
    u.set_bc(&g, "xmin", exact("xmin")).unwrap();
    u.set_bc(&g, "ymax", Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    u.set_bc(&g, "ymin", Box::new(Symmetry)).unwrap();
    for side in ["zmin", "zmax"] {
        if exact_sides {
            u.set_bc(&g, side, exact(side)).unwrap();
        } else {
            u.set_bc(&g, side, Box::new(Symmetry)).unwrap();
        }
    }
    let mut p = ScalarField::uniform("p", &g, 0.0);
    p.set_bc(&g, "xmax", Box::new(FixedValue::scalar(0.0))).unwrap();
    let t = ScalarField::uniform("T", &g, 300.0);
    let gas = IdealGas {
        r: 101_325.0 / (RHO * 300.0),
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
    tweak(&mut s);
    VarDensitySolver::new(g, u, p, t, s).unwrap()
}

/// Largest absolute value, infinite if one is not finite.
fn largest(it: impl IntoIterator<Item = f64>) -> f64 {
    it.into_iter().fold(
        0.0,
        |m: f64, x| if x.is_finite() { m.max(x.abs()) } else { f64::INFINITY },
    )
}

/// ADR 1195's Courant number: the volume flux out of a cell, times `dt`, over its volume.
fn courant(s: &VarDensitySolver, dt: f64) -> f64 {
    let (g, m) = (&s.geom, &s.geom.mesh);
    let mut out = vec![0.0; g.n_cells()];
    for f in 0..m.n_faces() {
        let q = s.phi[f] / s.rho[m.owner()[f]];
        if q >= 0.0 || q.is_nan() {
            out[m.owner()[f]] += q;
        } else if f < g.n_internal {
            out[m.neighbour()[f]] -= q;
        }
    }
    dt * largest(out.iter().zip(m.cell_volumes()).map(|(o, v)| o / v))
}

struct Outcome {
    /// First step that is not finite.
    bad: Option<usize>,
    courant: f64,
    /// Largest net flux through the boundary over the inflow.
    imbalance: f64,
    /// `E(8)` of ADR 1192.
    error: f64,
}

impl Outcome {
    /// The W limit of ADR 1195.
    fn w(&self) -> bool {
        self.bad.is_none() && self.courant <= 1.0
    }
}

fn run(row: &str, shape: Shape, mut s: VarDensitySolver, dt: f64) -> Outcome {
    let m = s.geom.mesh.clone();
    let inflow = |s: &VarDensitySolver| m.patch("xmin").unwrap().faces().map(|f| s.phi[f]).sum::<f64>().abs();
    let mut o = Outcome {
        bad: None,
        courant: 0.0,
        imbalance: 0.0,
        error: 0.0,
    };
    let mut inner = 0;
    for k in 1..=STEPS {
        inner = inner.max(s.advance(dt).unwrap().inner);
        o.courant = o.courant.max(courant(&s, dt));
        let net: f64 = (s.geom.n_internal..m.n_faces()).map(|f| s.phi[f]).sum();
        o.imbalance = largest([o.imbalance, net / inflow(&s)]);
        if !largest(s.u.values.iter().flatten().chain(&s.p.values).copied()).is_finite() {
            o.bad = Some(k);
            break;
        }
    }
    let cc = m.cell_centres();
    let middle = (0..s.geom.n_cells()).filter(|&c| cc[c][0] >= 0.03 && cc[c][0] <= 0.07);
    o.error = largest(middle.map(|c| (s.u.values[c][0] - shape.speed(cc[c])) / (2.0 * U)));
    println!(
        "{row} {shape:?}: first non-finite step {:?}, largest Courant number {:.3e}, W {}; E {:.3e}, imbalance {:.1e}, inner iterations up to {inner}",
        o.bad,
        o.courant,
        if o.w() { "met" } else { "MISSED" },
        o.error,
        o.imbalance
    );
    o
}

const BOTH: [Shape; 2] = [Shape::Wedge(2.0), Shape::Wedge(10.0)];

/// One row of part A at both angles.
fn row(name: &str, tweak: &dyn Fn(&mut VdSettings)) -> [Outcome; 2] {
    BOTH.map(|w| run(name, w, solver(w, 8, false, tweak), DT))
}

#[test]
fn a0_the_base_runs_away_at_step_6() {
    let o = row("A0 base", &|_| {});
    assert_eq!(o.map(|o| o.bad), [Some(6), Some(6)]);
}

#[test]
fn a1_sides_without_the_large_diagonal_stay_finite() {
    let o = BOTH.map(|w| run("A1 exact sides", w, solver(w, 8, true, &|_| {}), DT));
    assert!(o.iter().all(Outcome::w));
}

#[test]
fn a2_a_step_below_the_diffusion_time_of_the_layer_stays_finite() {
    let o = [(BOTH[0], 2e-7), (BOTH[1], 5e-6)].map(|(w, dt)| run("A2 small step", w, solver(w, 8, false, &|_| {}), dt));
    assert!(o.iter().all(Outcome::w));
}

/// A3 to A9: recorded, read by the rule of ADR 1479.
#[test]
fn a3_to_a9_one_switch_at_a_time() {
    row("A3 component_diag_correction", &|s| s.component_diag_correction = true);
    row("A4 simple", &|s| {
        (s.coupling, s.alpha_u, s.alpha_p) = (Coupling::Simple, 0.7, 0.3)
    });
    row("A5 alpha_u 1", &|s| s.alpha_u = 1.0);
    row("A6 upwind", &|s| {
        (s.convection, s.energy_convection) = (ConvScheme::Upwind, ConvScheme::Upwind);
        s.density_scheme = rcfd_fv::varden::DensityScheme::Upwind;
    });
    row("A7 tight linear solves", &|s| {
        let c = SolveControl {
            tol_abs: 1e-300,
            tol_rel: 1e-12,
            max_iter: 5000,
        };
        (s.momentum_solver, s.pressure_solver, s.energy_solver) = (c, c, c);
    });
    for n in [5, 100] {
        row(&format!("A8 max_inner {n}"), &|s| {
            s.transient.as_mut().unwrap().max_inner = n
        });
    }
    for w in [Shape::Flat(2.0), Shape::Flat(10.0)] {
        run("A9 flat layer", w, solver(w, 8, false, &|_| {}), DT);
    }
}

#[test]
fn z_t_g_the_first_steps_of_the_base() {
    for w in BOTH {
        let mut s = solver(w, 8, false, &|_| {});
        let m = s.geom.mesh.clone();
        for k in 1..=5 {
            s.advance(DT).unwrap();
            let sum = |p: &str| m.patch(p).unwrap().faces().map(|f| s.phi[f].abs()).sum::<f64>();
            let planes = (sum("ymin") + sum("zmin") + sum("zmax")) / sum("xmin");
            let dt = largest(s.t.values.iter().map(|t| t / 300.0 - 1.0));
            let dr = largest(s.rho.iter().map(|r| r / RHO - 1.0));
            let fastest = largest(s.u.values.iter().map(|v| vec3::norm(*v)));
            println!("Z T {w:?} step {k}: planes {planes:.1e}, temperature {dt:.1e}, density {dr:.1e}, fastest {fastest:.3e} m/s");
            assert!(planes <= 1e-14 && dt <= 1e-6 && dr <= 1e-6);
        }
        let mut s = solver(w, 8, false, &|_| {});
        s.advance(DT).unwrap();
        let g: Vec<String> = s.history.iter().map(|i| format!("{:.1e}", i.max_du)).collect();
        println!("G {w:?} step 1, change of u per inner iteration: {}", g.join(" "));
    }
}
