//! F-1185 (ADR 1473), row G1: gradients, limiter, divergence, corrected flux, convection and diffusion on 2, 3, 4 and 16
//! threads have the bits of one thread, on which the loops over the faces of before run.

use rcfd_core::vec3::Vec3;
use rcfd_fv::bc::FaceCoeffs;
use rcfd_fv::convection::{convection, face_flux, ConvScheme};
use rcfd_fv::diffusion::laplacian;
use rcfd_fv::gradient::{green_gauss, least_squares, least_squares_partner, limiter, Limiter};
use rcfd_fv::pressure::{corrected_flux, divergence, face_interpolate, PressureBc};
use rcfd_fv::{FvGeometry, FvMatrix};
use rcfd_mesh::gen::{annulus_3d_sector, box_mesh, warp, Grading};
use rcfd_mesh::Mesh;
use std::sync::Arc;

fn on_threads<R: Send>(n: usize, f: impl FnOnce() -> R + Send) -> R {
    rayon::ThreadPoolBuilder::new()
        .num_threads(n)
        .build()
        .unwrap()
        .install(f)
}

fn skewed() -> Mesh {
    let m = box_mesh([36, 34, 32], [1.0; 3], [Grading::Uniform; 3]).unwrap();
    let bend = |p: Vec3| {
        let s = 0.06 * (3.0 * p[0]).sin() * (2.5 * p[1]).cos();
        [p[0] + s * p[2], p[1] + 0.3 * p[0] + s, p[2] - s * p[1]]
    };
    warp(&m, bend).unwrap()
}

fn sector() -> Mesh {
    annulus_3d_sector(40, 36, 30, 0.3, 1.0, 0.5, 0.7, Grading::Uniform).unwrap()
}

/// Every result as named lists of numbers.
fn results(g: &FvGeometry) -> Vec<(&'static str, Vec<f64>)> {
    let m = &g.mesh;
    let field = |x: Vec3| (3.0 * x[0]).sin() * (2.0 * x[1]).cos() + x[2] * x[2] / 3.0;
    let cells: Vec<f64> = m.cell_centres().iter().map(|&x| field(x)).collect();
    let faces: Vec<f64> = m.face_centres().iter().map(|&x| field(x)).collect();
    let bvals = &faces[g.n_internal..];
    let nb = bvals.len();
    let coeffs: Vec<FaceCoeffs> = (0..nb)
        .map(|i| {
            if i % 2 == 0 {
                // a value given
                let c = -1.0 / g.dn[i];
                FaceCoeffs {
                    a: 0.0,
                    b: bvals[i],
                    c,
                    d: -c * bvals[i],
                }
            } else {
                FaceCoeffs {
                    a: 1.0,
                    b: 0.0,
                    c: 0.0,
                    d: 0.0,
                }
            }
        })
        .collect();
    let u: Vec<Vec3> = m.cell_centres().iter().map(|x| [x[1], -x[0], field(*x)]).collect();
    let ub: Vec<Vec3> = (0..nb).map(|i| [bvals[i], 0.5 * bvals[i], -bvals[i]]).collect();
    let phi = face_flux(g, &u, &ub);
    let gamma = face_interpolate(g, &cells.iter().map(|c| 1.5 + c).collect::<Vec<_>>());
    let flat = |v: Vec<Vec3>| v.into_iter().flatten().collect::<Vec<f64>>();
    let system = |m: FvMatrix| [m.a.diag, m.a.lower, m.a.upper, m.b].concat();
    let grad = least_squares(g, &cells, bvals);
    let partner: Vec<(usize, Vec3, f64)> = (0..nb)
        .step_by(7)
        .map(|i| (i, g.delta[g.n_internal + i].map(|d| 1.1 * d), bvals[i] + 0.5))
        .collect();
    let bc = PressureBc {
        coeffs: coeffs.clone(),
        fixed_u: (0..nb).map(|i| i % 3 == 0).collect(),
        coupled: vec![None; nb],
    };
    let mut relaxed = convection(g, &phi, &cells, &coeffs, ConvScheme::LinearUpwind, Some(&grad));
    relaxed.add(&laplacian(g, &gamma, &coeffs, Some(&grad)));
    relaxed.relax(0.7, &cells);
    vec![
        ("Green-Gauss", flat(green_gauss(g, &cells, bvals, 0))),
        (
            "Green-Gauss, skewness corrected",
            flat(green_gauss(g, &cells, bvals, 1)),
        ),
        (
            "least squares with partners",
            flat(least_squares_partner(g, &cells, bvals, &partner)),
        ),
        (
            "limiter",
            limiter(g, &cells, bvals, &grad, Limiter::Venkatakrishnan(5.0)),
        ),
        ("divergence", divergence(g, &phi)),
        (
            "corrected flux",
            corrected_flux(g, &gamma, &bc, &phi, &cells, &ub, false),
        ),
        (
            "corrected flux, not orthogonal",
            corrected_flux(g, &gamma, &bc, &phi, &cells, &ub, true),
        ),
        (
            "convection, upwind",
            system(convection(g, &phi, &cells, &coeffs, ConvScheme::Upwind, None)),
        ),
        ("diffusion", system(laplacian(g, &gamma, &coeffs, None))),
        ("residual", relaxed.residual(&cells)),
        ("convection and diffusion, relaxed", system(relaxed)),
        ("least squares", flat(grad)),
        ("face flux", phi),
        ("face values", gamma),
    ]
}

#[test]
fn g1_the_assembly_has_the_bits_of_one_thread() {
    for (name, mesh) in [("skewed", skewed()), ("sector", sector())] {
        assert!(
            mesh.n_cells() > rcfd_linalg::vecops::SERIAL_LEN,
            "{name}: too few cells for the threads"
        );
        let g = FvGeometry::new(Arc::new(mesh)).unwrap();
        let one = on_threads(1, || results(&g));
        for t in [2, 3, 4, 16] {
            for ((what, x), (_, y)) in on_threads(t, || results(&g)).iter().zip(&one) {
                assert!(x.len() == y.len() && y.iter().all(|v| v.is_finite()));
                let n = x.iter().zip(y).filter(|(x, y)| x.to_bits() != y.to_bits()).count();
                assert_eq!(n, 0, "{what}, {name}, {t} threads: values with other bits");
            }
        }
    }
}
