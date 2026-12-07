//! Helpers shared by the adaptive-refinement tests.
#![allow(dead_code)]

use rcfd_core::vec3::Vec3;
use rcfd_fv::adaptive::AdaptiveSettings;
use rcfd_fv::adaptive::CycleRecord;
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::diffusion::laplacian;
use rcfd_fv::diffusion::uniform_gamma;
use rcfd_fv::gradient::least_squares;
use rcfd_fv::simple::Coupling;
use rcfd_fv::simple::SimpleSettings;
use rcfd_fv::simple::SimpleSolver;
use rcfd_fv::FixedValue;
use rcfd_fv::FvGeometry;
use rcfd_fv::Profile;
use rcfd_fv::ScalarField;
use rcfd_linalg::SolveControl;
use rcfd_mesh::adapt::aniso::AnisoMesh;
use rcfd_mesh::adapt::aniso::AxisMark;
use rcfd_mesh::adapt::RefineTransfer;
use rcfd_mesh::Mesh;
use rcfd_mesh::PatchKind;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

pub const AXES: [bool; 3] = [true, true, false];

pub const MAX_ITER: usize = 20000;

pub const TOL: f64 = 1e-7;

pub fn cavity_settings() -> SimpleSettings {
    let mut s = SimpleSettings::new(0.01, Coupling::Simplec);
    s.convection = ConvScheme::LinearUpwind;
    s.non_orth_correctors = 1;
    s.simplec_non_orth_compensation = true;
    s
}

pub fn adaptive_settings(cycles: usize, max_iter: usize) -> AdaptiveSettings {
    AdaptiveSettings {
        cycles,
        refine_fraction: 0.4,
        balance: true,
        transfer: RefineTransfer::Linear,
        scale_by_length: true,
        max_iter,
        tol: TOL,
    }
}

pub fn read_csv(name: &str) -> Vec<Vec<f64>> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../cases/cavity/reference")
        .join(name);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    text.lines()
        .skip(1)
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.split(',').map(|v| v.trim().parse().unwrap()).collect())
        .collect()
}

/// Point sampler: mean over the cells whose closed box contains the point of `U_c + G_c . (x - x_c)`.
pub struct Sampler {
    pub lo: Vec<Vec3>,
    pub hi: Vec<Vec3>,
    pub cc: Vec<Vec3>,
    pub u: Vec<Vec3>,
    pub g: [Vec<Vec3>; 3],
}

pub fn max_diff(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| (x - y).abs()).fold(0.0, f64::max)
}

pub fn lin_u(x: Vec3) -> Vec3 {
    [1.0 + 2.0 * x[0] - 3.0 * x[1], 0.5 - x[0] + 4.0 * x[1], 0.0]
}

pub fn rel(a: f64, b: f64) -> f64 {
    (a - b).abs() / b.abs().max(1e-300)
}

pub const R_LAYER: f64 = 80.0;

/// The exact solution `u*(y)` of Couette flow with suction (ADR 0247 D7), `U = V = H = 1`.
pub fn u_star(y: f64) -> f64 {
    ((R_LAYER * (y - 1.0)).exp() - (-R_LAYER).exp()) / (1.0 - (-R_LAYER).exp())
}

pub fn layer_error(s: &SimpleSolver) -> f64 {
    let cc = s.geom.mesh.cell_centres();
    s.u.values
        .iter()
        .zip(cc)
        .map(|(u, c)| (u[0] - u_star(c[1])).abs().max((u[1] - 1.0).abs()))
        .fold(0.0, f64::max)
}

pub type Names = [(&'static str, PatchKind); 4];

pub fn patches(names: Names) -> [(String, PatchKind); 6] {
    let [a, b, c, d] = names;
    let p = |n: (&str, PatchKind)| (n.0.to_string(), n.1);
    [
        p(a),
        p(b),
        p(c),
        p(d),
        ("frontAndBack".into(), PatchKind::Empty),
        ("frontAndBack".into(), PatchKind::Empty),
    ]
}

pub fn dir_slab(coords: [Vec<f64>; 2], max_level: [u8; 2], names: Names) -> AnisoMesh {
    let [x, y] = coords;
    AnisoMesh::new(
        [x, y, vec![0.0, 0.1]],
        AXES,
        [max_level[0], max_level[1], 0],
        patches(names),
    )
    .unwrap()
}

pub fn cavity_names() -> Names {
    [
        ("walls", PatchKind::Wall),
        ("walls", PatchKind::Wall),
        ("walls", PatchKind::Wall),
        ("lid", PatchKind::Wall),
    ]
}

pub fn side_names() -> Names {
    [
        ("xmin", PatchKind::Wall),
        ("xmax", PatchKind::Wall),
        ("ymin", PatchKind::Wall),
        ("ymax", PatchKind::Wall),
    ]
}

pub fn layer_names() -> Names {
    [
        ("inlet", PatchKind::Inlet),
        ("outlet", PatchKind::Outlet),
        ("bottom", PatchKind::Inlet),
        ("top", PatchKind::Wall),
    ]
}

pub fn refine_one(amr: &AnisoMesh, cell: usize, axes: [bool; 3]) -> AnisoMesh {
    let mut marks = vec![AxisMark::KEEP; amr.n_cells()];
    marks[cell] = AxisMark::refine(axes);
    amr.adapt(&marks, false).unwrap().0
}

pub fn axis_histogram(amr: &AnisoMesh, a: usize) -> BTreeMap<u8, usize> {
    let mut h = BTreeMap::new();
    for l in amr.leaves() {
        *h.entry(l.levels[a]).or_insert(0) += 1;
    }
    h
}

pub fn level_sums(amr: &AnisoMesh) -> [usize; 2] {
    let mut s = [0; 2];
    for l in amr.leaves() {
        s[0] += l.levels[0] as usize;
        s[1] += l.levels[1] as usize;
    }
    s
}

pub fn strictly_increasing(cycles: &[CycleRecord]) -> bool {
    cycles.windows(2).all(|w| w[1].cells > w[0].cells)
}

pub const W: f64 = 0.06;

pub fn exact(p: Vec3) -> f64 {
    ((p[0] - 0.5) / W).tanh() + 0.3 * p[1]
}

/// `-lap(exact)` (gamma = 1).
pub fn source(p: Vec3) -> f64 {
    let t = ((p[0] - 0.5) / W).tanh();
    2.0 * t * (1.0 - t * t) / (W * W)
}

/// Returns (cell values, L2 error, converged).
pub fn solve(mesh: &Mesh) -> (Vec<f64>, f64, bool) {
    let geom = Arc::new(FvGeometry::new(Arc::new(mesh.clone())).unwrap());
    let cc = geom.mesh.cell_centres().to_vec();
    let vol = geom.mesh.cell_volumes().to_vec();
    let mut phi = ScalarField::from_fn("phi", &geom, exact);
    for p in geom.mesh.patches() {
        if p.kind == PatchKind::Empty {
            continue;
        }
        let vals = p
            .faces()
            .map(|f| [exact(geom.mesh.face_centres()[f]), 0.0, 0.0])
            .collect();
        phi.set_bc(&geom, &p.name, FixedValue(Profile::PerFace(vals))).unwrap();
    }
    phi.values.iter_mut().for_each(|v| *v = 0.0);
    let gam = uniform_gamma(&geom, 1.0);
    let ctl = SolveControl {
        tol_abs: 1e-300,
        tol_rel: 1e-13,
        max_iter: 4000,
    };
    let mut converged = false;
    for _ in 0..200 {
        let cells = phi.values.clone();
        let bc = phi.boundary_coeffs(&geom);
        let bvals = phi.boundary_values(&geom);
        let grad = least_squares(&geom, &cells, &bvals);
        let mut m = laplacian(&geom, &gam, &bc, Some(&grad));
        for c in 0..cells.len() {
            m.b[c] += source(cc[c]) * vol[c];
        }
        let mut x = cells.clone();
        m.solve(&mut x, &ctl);
        let change = x.iter().zip(&cells).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
        phi.values = x;
        if change <= 1e-12 {
            converged = true;
            break;
        }
    }
    let (mut e2, mut tot) = (0.0, 0.0);
    for c in 0..cc.len() {
        e2 += (phi.values[c] - exact(cc[c])).powi(2) * vol[c];
        tot += vol[c];
    }
    (phi.values, (e2 / tot).sqrt(), converged)
}
