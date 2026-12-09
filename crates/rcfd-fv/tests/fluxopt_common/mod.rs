//! Helpers shared by the pressure-gradient and flux-boundary tests.
#![allow(dead_code)]

use rcfd_fv::diffusion::BoundaryGradient;
use rcfd_fv::diffusion::GradientOptions;
use rcfd_fv::gradient::Limiter;
use rcfd_fv::FvGeometry;
use rcfd_mesh::gen::box_mesh;
use rcfd_mesh::gen::warp;
use rcfd_mesh::gen::Grading;
use std::sync::Arc;

/// L1 limit, relative to the flux scale `S`.
pub const IDENTITY: f64 = 1e-12;

/// L1-T and L2-T: the smallest miss of the unchanged quantities.
pub const TEETH: f64 = 1e-9;

/// ADR 0016 mesh K at `n`: `x' = x + 0.7 y + 0.3 z`, `y' = y + 0.3 z`.
pub fn mesh_k(n: usize) -> Arc<FvGeometry> {
    let m = warp(&box_mesh([n; 3], [1.0; 3], [Grading::Uniform; 3]).unwrap(), |p| {
        [p[0] + 0.7 * p[1] + 0.3 * p[2], p[1] + 0.3 * p[2], p[2]]
    })
    .unwrap();
    Arc::new(FvGeometry::new(Arc::new(m)).unwrap())
}

/// ADR 0190's option sets O1 to O6 and C2.
pub fn sets() -> Vec<(&'static str, GradientOptions)> {
    let d = GradientOptions::default();
    let venk = |k| Some(Limiter::Venkatakrishnan(k));
    vec![
        (
            "O1",
            GradientOptions {
                face_correction: true,
                ..d
            },
        ),
        (
            "O2",
            GradientOptions {
                boundary: BoundaryGradient::Corrected,
                ..d
            },
        ),
        (
            "O3",
            GradientOptions {
                boundary: BoundaryGradient::Dropped,
                ..d
            },
        ),
        (
            "O4",
            GradientOptions {
                secondary_limiter: Some(Limiter::BarthJespersen),
                ..d
            },
        ),
        (
            "O5",
            GradientOptions {
                secondary_limiter: venk(5.0),
                ..d
            },
        ),
        (
            "O6",
            GradientOptions {
                secondary_limiter: venk(0.5),
                ..d
            },
        ),
        (
            "C2",
            GradientOptions {
                face_correction: true,
                secondary_limiter: venk(5.0),
                boundary: BoundaryGradient::Corrected,
            },
        ),
    ]
}
