//! Helpers shared by the sliding-interface tests.
#![allow(dead_code)]

use rcfd_core::vec3;
use rcfd_core::vec3::Vec3;
use rcfd_fv::bc::FixedValue;
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::pimple::PimpleSettings;
use rcfd_fv::pimple::PimpleSolver;
use rcfd_fv::sliding_periodic::PeriodicSlidingStep;
use rcfd_fv::FvGeometry;
use rcfd_fv::Profile;
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::annulus_3d;
use rcfd_mesh::gen::annulus_3d_sector;
use rcfd_mesh::gen::annulus_sector;
use rcfd_mesh::gen::cylinder_ogrid;
use rcfd_mesh::gen::rectilinear_2d;
use rcfd_mesh::gen::Grading;
use rcfd_mesh::sliding::SlidingInterface;
use rcfd_mesh::sliding_periodic::PeriodicSlidingInterface;
use rcfd_mesh::Mesh;
use std::f64::consts::FRAC_PI_3;
use std::f64::consts::PI;
use std::sync::Arc;

pub const L: f64 = 0.1;

pub const Z: Vec3 = [0.0, 0.0, 1.0];

pub const TIGHT: SolveControl = SolveControl {
    tol_abs: 1e-16,
    tol_rel: 1e-13,
    max_iter: 5000,
};

pub const U_IN: f64 = 1.0;

pub const RI: f64 = 1.0;

pub fn pair_ss() -> PeriodicSlidingInterface {
    let a = annulus_sector(24, 8, 1.0, 1.5, FRAC_PI_3, Grading::Uniform, L).unwrap();
    let b = annulus_sector(20, 8, 1.5, 2.0, FRAC_PI_3, Grading::Uniform, L).unwrap();
    PeriodicSlidingInterface::sector(a, "outer", b, "inner", vec3::ZERO, Z, FRAC_PI_3, 1e-8).unwrap()
}

/// ADR 0216's pair P (the full annulus).
pub fn pair_p() -> SlidingInterface {
    let a = cylinder_ogrid(144, 8, 1.0, 1.5, Grading::Uniform, L).unwrap();
    let b = cylinder_ogrid(120, 8, 1.5, 2.0, Grading::Uniform, L).unwrap();
    SlidingInterface::cylindrical(a, "farfield", b, "cylinder", vec3::ZERO, Z, 1e-8).unwrap()
}

pub fn geom_of(m: &Mesh) -> Arc<FvGeometry> {
    Arc::new(FvGeometry::new(Arc::new(m.clone())).unwrap())
}

pub fn xhat(x: Vec3) -> Vec3 {
    vec3::unit([x[0], x[1], 0.0])
}

pub fn finite_or_inf(x: f64) -> f64 {
    if x.is_nan() {
        f64::INFINITY
    } else {
        x
    }
}

pub type Fails = Vec<(&'static str, String)>;

/// P3 of ADR 0216.
pub fn pair_p3() -> SlidingInterface {
    let a = annulus_3d(48, 4, 2, 1.0, 1.5, 0.4, 0.0, Grading::Uniform).unwrap();
    let b = annulus_3d(40, 4, 3, 1.5, 2.0, 0.4, 0.0, Grading::Uniform).unwrap();
    SlidingInterface::cylindrical(a, "outer", b, "inner", vec3::ZERO, Z, 1e-8).unwrap()
}

/// LP of ADR 0638 (equal axial layers).
pub fn pair_lp() -> SlidingInterface {
    let a = annulus_3d(48, 4, 2, 1.0, 1.5, 0.4, 0.0, Grading::Uniform).unwrap();
    let b = annulus_3d(40, 4, 2, 1.5, 2.0, 0.4, 0.0, Grading::Uniform).unwrap();
    SlidingInterface::cylindrical(a, "outer", b, "inner", vec3::ZERO, Z, 1e-8).unwrap()
}

pub fn require(fails: &Fails, ids: &[&str]) {
    let bad: Vec<_> = fails.iter().filter(|x| ids.contains(&x.0)).collect();
    assert!(bad.is_empty(), "{bad:?}");
}

pub fn per_face(g: &FvGeometry, patch: &str, f: impl Fn(Vec3) -> Vec3) -> FixedValue {
    let cf = g.mesh.face_centres();
    FixedValue(Profile::PerFace(
        g.mesh.patch(patch).unwrap().faces().map(|k| f(cf[k])).collect(),
    ))
}

/// CS: the rotor pitch of S3 over 8 (a coincidence every 8th step), 200 steps.
pub const CS_DT: f64 = PI / 288.0;

pub const CS_STEPS: usize = 200;

/// CP: the coincidence spacing of PP over 8, 650 steps.
pub const CP_DT: f64 = 1.0 / 640.0;

pub const CP_STEPS: usize = 650;

/// PS6 of ADR 0629.
pub fn settings(nu: f64) -> PimpleSettings {
    let mut s = PimpleSettings::piso(nu);
    s.convection = ConvScheme::Central;
    s.non_orth_correctors = 6;
    s.momentum_solver = TIGHT;
    s.pressure_solver = TIGHT;
    s
}

pub fn uniform(n: usize, a: f64, b: f64) -> Vec<f64> {
    (0..=n).map(|i| a + (b - a) * i as f64 / n as f64).collect()
}

pub fn periodic_x(mut m: Mesh) -> Mesh {
    m.set_periodic("xmin", "xmax").unwrap();
    m.set_periodic("xmax", "xmin").unwrap();
    m
}

pub fn pair_pp() -> PeriodicSlidingInterface {
    let a = periodic_x(rectilinear_2d(&uniform(20, 0.0, 1.0), &uniform(8, 0.5, 1.0), L).unwrap());
    let b = periodic_x(rectilinear_2d(&uniform(16, 0.0, 1.0), &uniform(8, 0.0, 0.5), L).unwrap());
    PeriodicSlidingInterface::planar(a, "ymin", b, "ymax", [1.0, 0.0, 0.0], 1e-8).unwrap()
}

pub fn pair_s3() -> PeriodicSlidingInterface {
    let a = annulus_3d_sector(12, 4, 2, 1.0, 1.5, 0.4, FRAC_PI_3, Grading::Uniform).unwrap();
    let b = annulus_3d_sector(10, 4, 3, 1.5, 2.0, 0.4, FRAC_PI_3, Grading::Uniform).unwrap();
    PeriodicSlidingInterface::sector(a, "outer", b, "inner", vec3::ZERO, Z, FRAC_PI_3, 1e-8).unwrap()
}

pub fn root(p: &mut [usize], mut i: usize) -> usize {
    while p[i] != i {
        p[i] = p[p[i]];
        i = p[i];
    }
    i
}

/// The largest velocity difference of a sector solver against the annulus over the matched cells, and the volume-weighted
/// rms.
pub fn difference(sector: &PimpleSolver, annulus: &PimpleSolver, idx: &[usize]) -> (f64, f64) {
    let vol = sector.geom.mesh.cell_volumes();
    let (mut mx, mut s2, mut sv): (f64, f64, f64) = (0.0, 0.0, 0.0);
    for (c, &j) in idx.iter().enumerate() {
        let d = vec3::norm(vec3::sub(sector.u.values[c], annulus.u.values[j])) / U_IN;
        mx = mx.max(finite_or_inf(d));
        s2 += vol[c] * d * d;
        sv += vol[c];
    }
    (mx, (s2 / sv).sqrt())
}

pub type BcHook<'b> = &'b mut dyn FnMut(&mut PimpleSolver, &PeriodicSlidingStep);

pub fn no_bc() -> impl FnMut(&mut PimpleSolver, &PeriodicSlidingStep) {
    |_: &mut PimpleSolver, _: &PeriodicSlidingStep| {}
}
