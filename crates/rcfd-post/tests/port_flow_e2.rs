//! ADR 1222 (candidate E2 of ADR 1220): port-flow metrics of `rcfd_post::port_flow` against their closed forms on
//! manufactured fields. Checks C1, C2, T1, S1, N1 and R1 of ADR 1222; every limit is registered there and is not changed
//! after a run.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::FvGeometry;
use rcfd_mesh::gen::{box_mesh, Grading};
use rcfd_post::integrals::{patch_area, volume_flux};
use rcfd_post::port_flow::*;
use std::sync::Arc;

const TOL: f64 = 1e-12;

fn mesh_m() -> FvGeometry {
    FvGeometry::new(Arc::new(
        box_mesh([6, 5, 4], [0.09, 0.05, 0.04], [Grading::Uniform; 3]).unwrap(),
    ))
    .unwrap()
}

fn rel(x: f64, r: f64) -> f64 {
    (x - r).abs() / r.abs()
}

/// Face fluxes `u . S_f` of a uniform velocity.
fn uniform_phi(g: &FvGeometry, u: Vec3) -> Vec<f64> {
    g.mesh.face_area_vectors().iter().map(|s| vec3::dot(u, *s)).collect()
}

/// Solid-body rotation `Omega a x (x - c) + V a` at the cell centres.
fn solid_body(g: &FvGeometry, c: Vec3, axis: Vec3, omega: f64, v: f64) -> Vec<Vec3> {
    let a = vec3::unit(axis);
    g.mesh
        .cell_centres()
        .iter()
        .map(|&x| vec3::add(vec3::scale(vec3::cross(a, vec3::sub(x, c)), omega), vec3::scale(a, v)))
        .collect()
}

fn rho_var(g: &FvGeometry) -> Vec<f64> {
    g.mesh
        .cell_centres()
        .iter()
        .map(|x| 1.1 + 4.0 * x[0] + 3.0 * x[1] * x[2])
        .collect()
}

const R_G: f64 = 287.0;
const GAMMA: f64 = 1.4;
const T0: f64 = 300.0;
const P0: f64 = 101325.0;
const CD_TRUE: f64 = 0.7;

/// C1's set-up: the isentropic state at `p_t` by the energy equation, uniform flow through `xmax`; returns `(mdot, a_ref)`.
fn c1_setup(g: &FvGeometry, p_t: f64) -> (f64, f64) {
    let cp = GAMMA * R_G / (GAMMA - 1.0);
    let rho0 = P0 / (R_G * T0);
    let rho_t = rho0 * (p_t / P0).powf(1.0 / GAMMA);
    let u_t = (2.0 * cp * T0 * (1.0 - (p_t / P0).powf((GAMMA - 1.0) / GAMMA))).sqrt();
    let mdot = rho_t * volume_flux(g, "xmax", &uniform_phi(g, [u_t, 0.0, 0.0])).unwrap();
    (mdot, patch_area(g, "xmax").unwrap() / CD_TRUE)
}

#[test]
fn c1_compressible_cd_of_uniform_isentropic_flow_equals_the_area_ratio() {
    let g = mesh_m();
    for f in [0.95, 0.6] {
        let p_t = f * P0;
        let (mdot, a_ref) = c1_setup(&g, p_t);
        let cd = discharge_coefficient_compressible(mdot, a_ref, R_G, T0, P0, p_t, GAMMA).unwrap();
        let e = rel(cd, CD_TRUE);
        println!("C1 p_t/p0 = {f}: Cd = {cd:.17e}, relative error {e:.3e} (limit {TOL:e})");
        assert!(e <= TOL, "C1 at p_t/p0 = {f}: {e:e}");
    }
}

#[test]
fn c2_incompressible_cf_and_cd_of_uniform_flow_equal_their_closed_forms() {
    let g = mesh_m();
    let (rho, dp) = (1.2f64, 2500.0f64);
    let v0 = (2.0 * dp / rho).sqrt();
    let q = volume_flux(&g, "xmax", &uniform_phi(&g, [0.55 * v0, 0.0, 0.0])).unwrap();
    let a_v = patch_area(&g, "xmax").unwrap();
    let r = flow_coefficients_incompressible(q, 1.6 * a_v, a_v, dp, rho).unwrap();
    let errs = [rel(r.cd, 0.55), rel(r.cf, 0.55 / 1.6), rel(r.v0, v0)];
    println!(
        "C2: cd {:.17e} cf {:.17e} v0 {:.17e}; relative errors {errs:?}",
        r.cd, r.cf, r.v0
    );
    assert!(errs.iter().all(|e| *e <= TOL), "C2: {errs:?}");
}

const OMEGA_REF: f64 = 157.08;
const CENTRE: Vec3 = [0.04, 0.03, 0.015];

#[test]
fn t1_tumble_ratio_of_solid_body_rotation_equals_the_speed_ratio() {
    let g = mesh_m();
    let rho = rho_var(&g);
    for axis in [[0.0, 1.0, 0.0], [1.0, 2.0, 0.5]] {
        let u = solid_body(&g, CENTRE, axis, 250.0, 3.0);
        let tr = rotation_ratio(&g.mesh, &rho, &u, CENTRE, axis, OMEGA_REF).unwrap();
        let e = rel(tr, 250.0 / OMEGA_REF);
        println!("T1 axis {axis:?}: ratio {tr:.17e}, relative error {e:.3e} (limit {TOL:e})");
        assert!(e <= TOL, "T1 axis {axis:?}: {e:e}");
    }
}

#[test]
fn s1_swirl_ratio_of_solid_body_rotation_equals_the_speed_ratio() {
    let g = mesh_m();
    let rho = rho_var(&g);
    let axis = [0.0, 0.0, 1.0];
    let u = solid_body(&g, CENTRE, axis, -400.0, 3.0);
    let sr = rotation_ratio(&g.mesh, &rho, &u, CENTRE, axis, OMEGA_REF).unwrap();
    let e = rel(sr, -400.0 / OMEGA_REF);
    println!("S1: ratio {sr:.17e}, relative error {e:.3e} (limit {TOL:e})");
    assert!(e <= TOL, "S1: {e:e}");
}

#[test]
fn n1_negative_controls() {
    let g = mesh_m();
    // (i) swirl of a pure tumble field, uniform density, centre at the box centre: zero by symmetry.
    let c = [0.045, 0.025, 0.02];
    let rho = vec![1.2; g.mesh.n_cells()];
    let u = solid_body(&g, c, [0.0, 1.0, 0.0], 250.0, 0.0);
    let s = rotation_ratio(&g.mesh, &rho, &u, c, [0.0, 0.0, 1.0], OMEGA_REF).unwrap();
    println!(
        "N1 (i): swirl of pure tumble {s:.3e} (limit {:.3e})",
        TOL * 250.0 / OMEGA_REF
    );
    assert!(s.abs() <= TOL * 250.0 / OMEGA_REF, "N1 (i): {s:e}");
    // (ii) the wrong gamma moves Cd by at least 1e-3.
    let (mdot, a_ref) = c1_setup(&g, 0.95 * P0);
    let cd = discharge_coefficient_compressible(mdot, a_ref, R_G, T0, P0, 0.95 * P0, 1.3).unwrap();
    println!(
        "N1 (ii): Cd with gamma 1.3 = {cd:.6}, relative difference {:.3e}",
        rel(cd, CD_TRUE)
    );
    assert!(rel(cd, CD_TRUE) >= 1e-3, "N1 (ii): {cd}");
    // (iii) a centre off by 0.01 in z and a translation normal to the axis change the ratio.
    let rho = rho_var(&g);
    let axis = [0.0, 1.0, 0.0];
    let u: Vec<Vec3> = solid_body(&g, CENTRE, axis, 250.0, 0.0)
        .into_iter()
        .map(|v| vec3::add(v, [3.0, 0.0, 0.0]))
        .collect();
    let moved = vec3::add(CENTRE, [0.0, 0.0, 0.01]);
    let tr = rotation_ratio(&g.mesh, &rho, &u, moved, axis, OMEGA_REF).unwrap();
    println!(
        "N1 (iii): ratio {tr:.6}, relative difference {:.3e}",
        rel(tr, 250.0 / OMEGA_REF)
    );
    assert!(rel(tr, 250.0 / OMEGA_REF) >= 1e-3, "N1 (iii): {tr}");
}

#[test]
fn r1_library_refusals() {
    let g = mesh_m();
    let d = |p_t: f64, gamma: f64, a: f64| discharge_coefficient_compressible(0.01, a, R_G, T0, P0, p_t, gamma);
    assert!(d(P0, GAMMA, 1e-3).is_err(), "p_t = p0");
    assert!(d(1.01 * P0, GAMMA, 1e-3).is_err(), "p_t > p0");
    assert!(d(0.9 * P0, 1.0, 1e-3).is_err(), "gamma = 1");
    assert!(d(0.9 * P0, GAMMA, 0.0).is_err(), "a_ref = 0");
    let f = |q: f64, dp: f64, rho: f64| flow_coefficients_incompressible(q, 2e-3, 1e-3, dp, rho);
    assert!(f(1e-3, 0.0, 1.2).is_err(), "dp = 0");
    assert!(f(1e-3, 2500.0, -1.0).is_err(), "rho = -1");
    assert!(f(f64::NAN, 2500.0, 1.2).is_err(), "q = NaN");
    let n = g.mesh.n_cells();
    let rho = vec![1.2; n];
    let u = vec![[0.0; 3]; n];
    let z = [0.0, 0.0, 1.0];
    assert!(
        rotation_ratio(&g.mesh, &rho[..n - 1], &u, CENTRE, z, OMEGA_REF).is_err(),
        "rho short"
    );
    assert!(
        rotation_ratio(&g.mesh, &rho, &u, CENTRE, [0.0; 3], OMEGA_REF).is_err(),
        "zero axis"
    );
    assert!(
        rotation_ratio(&g.mesh, &rho, &u, CENTRE, z, 0.0).is_err(),
        "omega_ref = 0"
    );
    let mut neg = rho.clone();
    neg[3] = -1.0;
    assert!(
        rotation_ratio(&g.mesh, &neg, &u, CENTRE, z, OMEGA_REF).is_err(),
        "negative density"
    );
    // One column of cells whose centres lie on the axis: I = 0.
    let col = box_mesh([1, 1, 4], [0.02, 0.02, 0.08], [Grading::Uniform; 3]).unwrap();
    let r4 = vec![1.2; 4];
    let u4 = vec![[0.0; 3]; 4];
    assert!(
        rotation_ratio(&col, &r4, &u4, [0.01, 0.01, 0.0], z, OMEGA_REF).is_err(),
        "I = 0"
    );
}
