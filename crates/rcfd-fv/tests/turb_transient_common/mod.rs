//! Helpers shared by the transient turbulence-model tests.
#![allow(dead_code)]

use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::FvGeometry;
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::annulus_3d_sector;
use rcfd_mesh::gen::box_2d;
use rcfd_mesh::gen::box_2d_graded;
use rcfd_mesh::gen::Grading;
use std::f64::consts::PI;
use std::sync::Arc;

pub const BETA_STAR: f64 = 0.09;

pub const BETA1: f64 = 0.075;

pub const K0: f64 = 1.0;

/// Sweeps per step that stand for the converged outer iterations.
pub const M: usize = 30;

pub fn tight() -> SolveControl {
    SolveControl {
        tol_abs: 1e-300,
        tol_rel: 1e-14,
        max_iter: 1000,
    }
}

pub fn spread(v: &[f64]) -> f64 {
    let (lo, hi) = v
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &x| (a.min(x), b.max(x)));
    (hi - lo) / hi.abs()
}

/// BDF2 weights `(c0, c1, c2)` of a step of size `dt` after one of size `dt_old` (Euler without an old step).
pub fn weights(scheme: TimeScheme, dt: f64, dt_old: Option<f64>) -> (f64, f64, f64) {
    match (scheme, dt_old) {
        (TimeScheme::Bdf2, Some(d)) => {
            let r = dt / d;
            ((1.0 + 2.0 * r) / (1.0 + r), 1.0 + r, r * r / (1.0 + r))
        }
        _ => (1.0, 1.0, 0.0),
    }
}

pub fn rel(a: f64, b: f64) -> f64 {
    (a - b).abs() / b.abs()
}

/// The sector angle of SEC.
pub const SEC_ANGLE_DEG: f64 = 40.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mesh {
    Box,
    Sec,
    /// Amendment 2.
    GBox,
}

pub fn geometry(mesh: Mesh) -> Arc<FvGeometry> {
    let m = match mesh {
        Mesh::Box => box_2d(16, 4, 1.0, 1.0, true, false).unwrap(),
        Mesh::Sec => annulus_3d_sector(8, 6, 4, 0.5, 1.0, 0.5, SEC_ANGLE_DEG.to_radians(), Grading::Uniform).unwrap(),
        Mesh::GBox => box_2d_graded(
            16,
            4,
            1.0,
            1.0,
            [Grading::Expansion(4.0), Grading::Uniform],
            true,
            false,
        )
        .unwrap(),
    };
    Arc::new(FvGeometry::new(Arc::new(m)).unwrap())
}

pub fn walls(mesh: Mesh) -> &'static [&'static str] {
    match mesh {
        Mesh::Box | Mesh::GBox => &["ymin", "ymax"],
        Mesh::Sec => &["inner", "outer"],
    }
}

/// The coordinate `s` of a point: `x` (BOX, GBOX) or `theta / angle` (SEC).
pub fn s_of(mesh: Mesh, p: [f64; 3]) -> f64 {
    match mesh {
        Mesh::Box | Mesh::GBox => p[0],
        Mesh::Sec => p[1].atan2(p[0]) / SEC_ANGLE_DEG.to_radians(),
    }
}

/// The pairs `(f, g)`, `f < g`, read from the partner maps of the geometry (independently of `periodic_pairs`).
pub fn seam_faces(geom: &FvGeometry) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    for (pi, p) in geom.mesh.patches().iter().enumerate() {
        if let Some(map) = &geom.periodic_partner[pi] {
            for (local, f) in p.faces().enumerate() {
                if f < map[local] {
                    out.push((f, map[local]));
                }
            }
        }
    }
    out
}

/// The F1 / G1 eddy viscosity `0.1 (1 + 0.5 sin(2 pi s))` of every cell.
pub fn nut_field(geom: &FvGeometry, mesh: Mesh) -> Vec<f64> {
    geom.mesh
        .cell_centres()
        .iter()
        .map(|&c| 0.1 * (1.0 + 0.5 * (2.0 * PI * s_of(mesh, c)).sin()))
        .collect()
}
