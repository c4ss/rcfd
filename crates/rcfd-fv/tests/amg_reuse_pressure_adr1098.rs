//! F-1131 (ADR 1098) F1 and N1: AMG pressure solves that take their hierarchy from the per-thread cache equal the same solves
//! made alone in a new thread (an empty cache), bit for bit, in the order A, A, B, A; and the references of A and B differ.

use rcfd_fv::bc::FixedValue;
use rcfd_fv::convection::face_flux;
use rcfd_fv::pressure::{pressure_bc, solve_pressure, PressureBc, PressureControls};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_linalg::{LinearOptions, SolveControl};
use rcfd_mesh::gen::{box_mesh, Grading};
use std::sync::Arc;

struct Setup {
    geom: Arc<FvGeometry>,
    pbc: PressureBc,
    phi: Vec<f64>,
    gamma_a: Vec<f64>,
    gamma_b: Vec<f64>,
}

fn setup() -> Setup {
    let mesh = box_mesh([8; 3], [1.0; 3], [Grading::Uniform; 3]).unwrap();
    let geom = Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap());
    let mut u = VectorField::uniform("U", &geom, [0.0; 3]);
    for p in geom.mesh.patches() {
        u.set_bc(&geom, &p.name, Box::new(FixedValue::vector([0.0; 3])))
            .unwrap();
    }
    let p = ScalarField::uniform("p", &geom, 0.0);
    let pbc = pressure_bc(&geom, &u, &p);
    // a smooth cell velocity whose flux has a non-zero divergence
    let cells: Vec<[f64; 3]> = geom
        .mesh
        .cell_centres()
        .iter()
        .map(|x| [(3.0 * x[1]).sin(), (2.0 * x[2]).cos() * x[0], x[0] * x[1]])
        .collect();
    let nb = geom.mesh.n_faces() - geom.n_internal;
    let phi = face_flux(&geom, &cells, &vec![[0.0; 3]; nb]);
    let nf = geom.mesh.n_faces();
    let gamma_a = vec![1.0; nf];
    let gamma_b = (0..nf).map(|f| 1.0 + 0.5 * (0.7 * f as f64).sin()).collect();
    Setup {
        geom,
        pbc,
        phi,
        gamma_a,
        gamma_b,
    }
}

fn controls() -> PressureControls {
    PressureControls {
        p_ref: (0, 0.0),
        non_orth_correctors: 0,
        solver: SolveControl {
            tol_abs: 1e-300,
            tol_rel: 1e-8,
            max_iter: 500,
        },
        amg: true,
        linear: LinearOptions::default(),
    }
}

/// One AMG pressure solve from the zero pressure: the solution's bits and the iterations.
fn solve(s: &Setup, b: bool) -> (Vec<u64>, usize) {
    let gamma = if b { &s.gamma_b } else { &s.gamma_a };
    let mut p = vec![0.0; s.geom.mesh.n_cells()];
    let (_, it) = solve_pressure(&s.geom, gamma, &s.pbc, &s.phi, &mut p, &controls());
    (p.iter().map(|v| v.to_bits()).collect(), it)
}

/// The solve made alone in a new thread, whose cache is empty.
fn fresh(b: bool) -> (Vec<u64>, usize) {
    std::thread::spawn(move || solve(&setup(), b)).join().unwrap()
}

#[test]
fn f1_cached_pressure_solves_equal_fresh_ones() {
    let (ref_a, ref_b) = (fresh(false), fresh(true));
    // N1: the two references differ, so a hierarchy of the wrong matrix would be seen
    let n1 = ref_a.0.iter().zip(&ref_b.0).filter(|(x, y)| x != y).count();
    println!("N1 differing values of A and B: {n1} of {}", ref_a.0.len());
    assert!(n1 > 0, "N1");
    let s = setup();
    let mut differing = 0;
    for (k, b) in [false, false, true, false].into_iter().enumerate() {
        let got = solve(&s, b);
        let want = if b { &ref_b } else { &ref_a };
        let d = got.0.iter().zip(&want.0).filter(|(x, y)| x != y).count() + usize::from(got.1 != want.1);
        println!(
            "F1 solve {k} ({}) iterations {} differing {d}",
            if b { "B" } else { "A" },
            got.1
        );
        differing += d;
    }
    assert_eq!(differing, 0, "F1");
}
