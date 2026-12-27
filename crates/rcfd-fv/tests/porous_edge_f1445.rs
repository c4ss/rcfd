//! F-1445 (ADR 1588): a porous zone that begins and ends inside a channel, library level. S2 and S3: each of the two parts of the
//! repair alone leaves an error, so both causes are real. A5: the channel turned by 30 degrees.

use rcfd_fv::convection::ConvScheme;
use rcfd_fv::pimple::{PimpleSettings, PimpleSolver};
use rcfd_fv::porous_edge::EdgeRepair;
use rcfd_fv::pressure::{boundary_values_pbc, pressure_bc};
use rcfd_fv::simple::{Coupling, SimpleSettings, SimpleSolver};
use rcfd_fv::{FixedValue, FvGeometry, ScalarField, Symmetry, VectorField, ZeroGradient};
use rcfd_mesh::gen::box_2d;
use rcfd_mesh::transform::rotate_z;
use std::sync::Arc;

const NU: f64 = 1e-3;
const K: f64 = 1000.0;

/// The channel of 1 m by 0.1 m, 40 x 4 cells, turned by `degrees`; uniform flow of speed 1 along it. The sink of `0.3 < x < 0.7`.
struct Setup {
    geom: Arc<FvGeometry>,
    along: [f64; 3],
    u: VectorField,
    p: ScalarField,
    sink: Vec<f64>,
    k: f64,
}

fn setup(degrees: f64, k: f64) -> Setup {
    let mesh = rotate_z(&box_2d(40, 4, 1.0, 0.1, false, false).unwrap(), degrees, [0.0; 3]).unwrap();
    let geom = Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap());
    let (sin, cos) = degrees.to_radians().sin_cos();
    let along = [cos, sin, 0.0];
    let mut u = VectorField::uniform("U", &geom, along);
    u.set_bc(&geom, "xmin", Box::new(FixedValue::vector(along))).unwrap();
    u.set_bc(&geom, "xmax", Box::new(ZeroGradient)).unwrap();
    for side in ["ymin", "ymax"] {
        u.set_bc(&geom, side, Box::new(Symmetry)).unwrap();
    }
    let mut p = ScalarField::uniform("p", &geom, 0.0);
    p.set_bc(&geom, "xmax", Box::new(FixedValue::scalar(0.0))).unwrap();
    let inside = |c: &[f64; 3]| (0.3..0.7).contains(&(c[0] * cos + c[1] * sin));
    let sink = (geom.mesh.cell_centres().iter())
        .map(|c| if inside(c) { k } else { 0.0 })
        .collect();
    Setup {
        geom,
        along,
        u,
        p,
        sink,
        k,
    }
}

/// Largest error of a velocity component, and the relative error of the pressure on the inlet, `K U` times 0.4 m.
fn errors(s: &Setup, u: &VectorField, p: &ScalarField) -> (f64, f64) {
    let off = |v: &[f64; 3]| (0..3).map(|k| (v[k] - s.along[k]).abs()).fold(0.0, f64::max);
    let largest = u
        .values
        .iter()
        .map(off)
        .fold(0.0, |a: f64, b| if b.is_nan() { b } else { a.max(b) });
    let at = boundary_values_pbc(&s.geom, &pressure_bc(&s.geom, u, p), &p.values);
    let drop = s
        .geom
        .mesh
        .patch("xmin")
        .unwrap()
        .faces()
        .map(|f| (at[f - s.geom.n_internal] / (0.4 * s.k) - 1.0).abs());
    (
        largest,
        drop.fold(0.0, |a: f64, b| if b.is_nan() { b } else { a.max(b) }),
    )
}

/// The set-up and the solver after 3000 iterations.
fn steady_run(coupling: Coupling, degrees: f64, k: f64, edges: EdgeRepair) -> (Setup, SimpleSolver) {
    let s = setup(degrees, k);
    let mut set = SimpleSettings::new(NU, coupling);
    set.convection = ConvScheme::Upwind;
    set.component_diagonal = true;
    set.resistance_at_edges = edges;
    if coupling == Coupling::Simple {
        (set.alpha_u, set.alpha_p) = (0.7, 0.3);
    }
    let mut run = SimpleSolver::new(s.geom.clone(), s.u.clone(), s.p.clone(), set);
    run.simplec_boundary_compensation = true;
    run.sink = Some(s.sink.clone());
    for _ in 0..3000 {
        run.iterate();
    }
    (s, run)
}

fn steady(coupling: Coupling, degrees: f64, edges: EdgeRepair) -> (f64, f64) {
    let (s, run) = steady_run(coupling, degrees, K, edges);
    errors(&s, &run.u, &run.p)
}

fn piso(degrees: f64, edges: EdgeRepair) -> (f64, f64) {
    let s = setup(degrees, K);
    let mut set = PimpleSettings::piso(NU);
    set.convection = ConvScheme::Upwind;
    (set.component_diagonal, set.implicit_symmetry) = (true, true);
    set.resistance_at_edges = edges;
    let mut run = PimpleSolver::new(s.geom.clone(), s.u.clone(), s.p.clone(), set);
    run.sink = Some(s.sink.clone());
    for _ in 0..300 {
        run.step(0.01);
    }
    errors(&s, &run.u, &run.p)
}

#[test]
fn s1_s2_s3_each_of_the_two_causes_alone_leaves_an_error() {
    let of = |edges| {
        let (e, d) = steady(Coupling::Simple, 0.0, edges);
        println!("S simple {edges:?}: velocity {e:.3e}, pressure drop {d:.3e}");
        e
    };
    let [off, face, flux, both] = [
        EdgeRepair::Off,
        EdgeRepair::FacePressure,
        EdgeRepair::Flux,
        EdgeRepair::Both,
    ]
    .map(of);
    assert!(off >= 0.1, "S1 {off:e}");
    assert!(face >= 1e-2, "S2 {face:e}");
    assert!(flux >= 1e-2, "S3 {flux:e}");
    assert!(both <= 1e-6, "both {both:e}");
}

/// Record, no limit: the pressure step between the two cells at the entry over that of the plug flow, `K U h / 2`, and their
/// velocities, for two resistances.
#[test]
fn record_how_the_two_causes_balance() {
    let all = [
        EdgeRepair::Off,
        EdgeRepair::FacePressure,
        EdgeRepair::Flux,
        EdgeRepair::Both,
    ];
    for k in [100.0, K] {
        for edges in all {
            let (s, run) = steady_run(Coupling::Simple, 0.0, k, edges);
            let near = |x: f64| {
                (s.geom.mesh.cell_centres().iter())
                    .position(|c| (c[0] - x).abs() < 1e-6)
                    .unwrap()
            };
            let [a, b] = [0.2875, 0.3125].map(near);
            let step = (run.p.values[a] - run.p.values[b]) / (0.5 * k * 0.025);
            println!(
                "record P {:.1} {edges:?}: step {step:.3} of the exact one, velocities {:.3} and {:.3}, largest error {:.3e}",
                0.025 * k,
                run.u.values[a][0],
                run.u.values[b][0],
                errors(&s, &run.u, &run.p).0
            );
        }
    }
}

#[test]
fn a5_a_turned_channel() {
    let all = [
        ("simple", steady(Coupling::Simple, 30.0, EdgeRepair::Both)),
        ("simplec", steady(Coupling::Simplec, 30.0, EdgeRepair::Both)),
        ("piso", piso(30.0, EdgeRepair::Both)),
    ];
    for (a, (e, d)) in all {
        println!("A5 {a}: velocity {e:.2e}, drop {d:.2e}");
    }
    assert!(all.iter().all(|(_, (e, d))| *e <= 1e-6 && *d <= 1e-6), "{all:?}");
}
