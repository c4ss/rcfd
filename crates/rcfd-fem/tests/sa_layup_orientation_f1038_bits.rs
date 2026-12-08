//! F-1038 (ADR 0937): check DB1, layup models without a material orientation reference give the bits they gave before
//! F-1038: the warped 3 x 3 Shell4 plate with an unsymmetric layup under pressure, moment and temperature (static,
//! `shell::stresses`, `layup_response`), its first four frequencies, its buckling factors under an in-plane end load, the
//! simply supported cross-ply plate of F-428's PL1 (static, `layup_response`) and F-428's off-axis coupon at 30 degrees.
//! Uses only API that existed at e2943556; the expected digests were printed by this file run on that base with the
//! registration committed, before any library code of F-1038.

use rcfd_core::vec3::Vec3;
use rcfd_fem::buckling::{factors, BucklingOptions};
use rcfd_fem::constraint::Prescribed;
use rcfd_fem::geometric_struct::prestress_from_static;
use rcfd_fem::laminate::layup_response;
use rcfd_fem::loads::NodalForceAt;
use rcfd_fem::material::MaterialAxes;
use rcfd_fem::modal::{modal_analysis, ModalOptions};
use rcfd_fem::shell;
use rcfd_fem::solve::{solve_static, solve_static_with, StaticOptions};
use rcfd_fem::{BlockProperty, Constraint, ElementKind, Load, Material, Ply, SolidMesh, SolidModel};
use std::f64::consts::PI;

/// Digests of e2943556 in the order of the run, from the base run (`f1038-layup-orientation-reference-scratch/db1-base.log`).
const EXPECTED: Option<[(&str, u64); 9]> = Some([
    ("layup plate static", 0xfab2_5d66_9ec3_367c),
    ("layup plate stresses", 0x2cfc_bb96_0a2d_1f37),
    ("layup plate response", 0x11e4_6490_35c3_03bf),
    ("layup plate frequencies", 0xa220_db95_d964_147b),
    ("layup plate buckling", 0x3e86_7cf7_df12_1031),
    ("PL1 plate static", 0xa5e3_a078_e5ac_5f87),
    ("PL1 plate response", 0x76cc_c1a2_2241_7826),
    ("coupon 30 response", 0x8d80_d644_90d1_081f),
    ("count", 0x0000_0000_0000_0008),
]);

/// FNV-1a 64 over the little-endian bytes of the bits of each value.
fn digest(v: &[f64]) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for b in v.iter().flat_map(|x| x.to_bits().to_le_bytes()) {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

fn ortho() -> Material {
    let axes = MaterialAxes::fixed([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]).unwrap();
    Material::orthotropic(
        [10.0e9, 4.0e9, 4.0e9],
        [0.35, 0.35, 0.45],
        [1.6e9, 1.6e9, 1.4e9],
        1400.0,
        [2.0e-5, 6.0e-5, 6.0e-5],
        axes,
    )
    .unwrap()
}

fn steel() -> Material {
    Material::isotropic_elastic(2.0e11, 0.3, 7850.0, 1.2e-5).unwrap()
}

fn plies(angles_deg: &[f64], t: f64) -> Vec<Ply> {
    let tk = t / angles_deg.len() as f64;
    angles_deg
        .iter()
        .map(|&a| Ply::new(ortho(), tk, a * PI / 180.0).unwrap())
        .collect()
}

/// The warped 3 x 3 Shell4 plate of `sa_laminate_default_bits.rs` with a `[30/-45/90]` layup, edge `x = 0` clamped;
/// `loads` adds a shell pressure, a nodal moment on `x = 1` and a nodal temperature field.
fn warped_layup_plate(loads: bool) -> SolidModel {
    let mut nodes = Vec::new();
    for j in 0..=3 {
        for i in 0..=3 {
            nodes.push([i as f64 / 3.0, j as f64 / 3.0, 0.02 * (i * j) as f64]);
        }
    }
    let idx = |i: usize, j: usize| j * 4 + i;
    let mut conn = Vec::new();
    for j in 0..3 {
        for i in 0..3 {
            conn.extend_from_slice(&[idx(i, j), idx(i + 1, j), idx(i + 1, j + 1), idx(i, j + 1)]);
        }
    }
    let n = nodes.len();
    let temps: Vec<f64> = nodes.iter().map(|x| 300.0 + 40.0 * x[0] - 25.0 * x[1] * x[1]).collect();
    let mut mesh = SolidMesh::new(nodes).unwrap();
    mesh.add_block(ElementKind::Shell4, conn).unwrap();
    mesh.set_block_property(0, BlockProperty::layup(plies(&[30.0, -45.0, 90.0], 0.01)).unwrap())
        .unwrap();
    mesh.add_element_set("all", (0..9).collect()).unwrap();
    mesh.add_node_set("all", (0..n).collect()).unwrap();
    mesh.add_node_set("x0", (0..=3).map(|j| idx(0, j)).collect()).unwrap();
    mesh.add_node_set("x1", (0..=3).map(|j| idx(3, j)).collect()).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", steel()).unwrap();
    for c in 0..6 {
        m.add_constraint(Constraint::displacement("x0", c, 0.0)).unwrap();
    }
    if loads {
        m.add_load(Load::shell_pressure("all", 1.0e3)).unwrap();
        m.add_load(Load::nodal_moment("x1", [0.3, -2.0, 0.1])).unwrap();
        m.add_load(Load::temperature(temps, 290.0)).unwrap();
    }
    m
}

fn grid(a: f64, b: f64, nx: usize, ny: usize) -> (Vec<Vec3>, Vec<[usize; 4]>) {
    let idx = |i: usize, j: usize| j * (nx + 1) + i;
    let mut nodes = Vec::new();
    for j in 0..=ny {
        for i in 0..=nx {
            nodes.push([a * i as f64 / nx as f64, b * j as f64 / ny as f64, 0.0]);
        }
    }
    let mut el = Vec::new();
    for j in 0..ny {
        for i in 0..nx {
            el.push([idx(i, j), idx(i + 1, j), idx(i + 1, j + 1), idx(i, j + 1)]);
        }
    }
    (nodes, el)
}

fn shell_model(nodes: Vec<Vec3>, el: &[[usize; 4]], property: BlockProperty) -> SolidModel {
    let n = nodes.len();
    let mut mesh = SolidMesh::new(nodes).unwrap();
    mesh.add_block(ElementKind::Shell4, el.iter().flatten().copied().collect())
        .unwrap();
    mesh.set_block_property(0, property).unwrap();
    mesh.add_element_set("all", (0..el.len()).collect()).unwrap();
    mesh.add_node_set("all", (0..n).collect()).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", steel()).unwrap();
    m
}

fn response_values(m: &SolidModel, u: &[f64]) -> Vec<f64> {
    let mut v = Vec::new();
    for r in layup_response(m, u).unwrap() {
        v.push(r.element as f64);
        v.extend_from_slice(&r.strain);
        v.extend_from_slice(&r.curvature);
        v.push(r.delta_t);
        for p in &r.plies {
            v.extend_from_slice(&p.z);
            for s in 0..2 {
                v.extend_from_slice(&p.strain[s]);
                v.extend_from_slice(&p.stress[s]);
            }
        }
    }
    v
}

fn stress_values(m: &SolidModel, u: &[f64]) -> Vec<f64> {
    let mut v = Vec::new();
    for (e, st) in shell::stresses(m, u).unwrap() {
        v.push(e as f64);
        v.extend_from_slice(&st.membrane);
        v.extend_from_slice(&st.bending);
        v.extend_from_slice(&st.shear);
        v.extend_from_slice(&st.top);
        v.extend_from_slice(&st.bottom);
    }
    v
}

/// The PL1 plate of `sa_laminate.rs` (16 x 16, `[0/90]s`, `t = 0.01`) with its prescribed unknowns and sinusoidal load.
fn pl1() -> (SolidModel, Vec<Prescribed>, Vec<NodalForceAt>) {
    let n = 16;
    let (nodes, el) = grid(1.0, 1.0, n, n);
    let mut pres = Vec::new();
    for (k, x) in nodes.iter().enumerate() {
        for comp in [0, 1, 5] {
            pres.push(Prescribed::new(k, comp, 0.0));
        }
        let onx = x[0] == 0.0 || x[0] == 1.0;
        let ony = x[1] == 0.0 || x[1] == 1.0;
        if onx || ony {
            pres.push(Prescribed::new(k, 2, 0.0));
        }
        if onx {
            pres.push(Prescribed::new(k, 3, 0.0));
        }
        if ony {
            pres.push(Prescribed::new(k, 4, 0.0));
        }
    }
    let g = (0.6f64).sqrt();
    let gp = [(-g, 5.0 / 9.0), (0.0, 8.0 / 9.0), (g, 5.0 / 9.0)];
    let mut fz = vec![0.0; nodes.len()];
    for e in &el {
        let x0 = nodes[e[0]];
        let hx = nodes[e[1]][0] - x0[0];
        let hy = nodes[e[3]][1] - x0[1];
        for &(xi, wx) in &gp {
            for &(eta, wy) in &gp {
                let x = x0[0] + 0.5 * (1.0 + xi) * hx;
                let y = x0[1] + 0.5 * (1.0 + eta) * hy;
                let q = 1000.0 * (PI * x).sin() * (PI * y).sin();
                let nn = [
                    0.25 * (1.0 - xi) * (1.0 - eta),
                    0.25 * (1.0 + xi) * (1.0 - eta),
                    0.25 * (1.0 + xi) * (1.0 + eta),
                    0.25 * (1.0 - xi) * (1.0 + eta),
                ];
                for a in 0..4 {
                    fz[e[a]] += wx * wy * 0.25 * hx * hy * nn[a] * q;
                }
            }
        }
    }
    let forces = fz
        .iter()
        .enumerate()
        .map(|(k, &f)| NodalForceAt::new(k, [0.0, 0.0, f]))
        .collect();
    let m = shell_model(
        nodes,
        &el,
        BlockProperty::layup(plies(&[0.0, 90.0, 90.0, 0.0], 0.01)).unwrap(),
    );
    (m, pres, forces)
}

/// F-428's off-axis coupon at `deg` (one ply, 10 x 2 elements, 1 MPa along x).
fn coupon(deg: f64) -> (SolidModel, Vec<Prescribed>, Vec<NodalForceAt>) {
    let (nx, ny, t) = (10, 2, 0.002);
    let (nodes, el) = grid(0.1, 0.02, nx, ny);
    let mut pres = Vec::new();
    for (k, x) in nodes.iter().enumerate() {
        for comp in [2, 3, 4] {
            pres.push(Prescribed::new(k, comp, 0.0));
        }
        if x[0] == 0.0 {
            pres.push(Prescribed::new(k, 0, 0.0));
        }
    }
    pres.push(Prescribed::new(0, 1, 0.0));
    let f = 1.0e6 * 0.02 * t;
    let forces = (0..=ny)
        .map(|j| {
            let k = j * (nx + 1) + nx;
            let w = if j == 0 || j == ny { 0.25 } else { 0.5 };
            NodalForceAt::new(k, [w * f, 0.0, 0.0])
        })
        .collect();
    let m = shell_model(nodes, &el, BlockProperty::layup(plies(&[deg], t)).unwrap());
    (m, pres, forces)
}

#[test]
fn db1_layup_defaults_keep_their_bits() {
    let mut got: Vec<(&str, u64)> = Vec::new();
    let p = warped_layup_plate(true);
    let s = solve_static(&p, &StaticOptions::default()).unwrap();
    let mut v = s.displacement_values().to_vec();
    v.extend_from_slice(s.reactions().unwrap());
    got.push(("layup plate static", digest(&v)));
    got.push((
        "layup plate stresses",
        digest(&stress_values(&p, s.displacement_values())),
    ));
    got.push((
        "layup plate response",
        digest(&response_values(&p, s.displacement_values())),
    ));
    let free = warped_layup_plate(false);
    let r = modal_analysis(&free, &ModalOptions::new(4)).unwrap();
    got.push(("layup plate frequencies", digest(&r.frequencies)));
    let mut b = warped_layup_plate(false);
    b.add_load(Load::nodal_force("x1", [-1.0e3, 0.0, 0.0])).unwrap();
    let s = solve_static(&b, &StaticOptions::default()).unwrap();
    let pre = prestress_from_static(&b, &s).unwrap();
    let f = factors(&b, &pre, &BucklingOptions::new(2)).unwrap();
    got.push(("layup plate buckling", digest(&f.factors)));
    let (m, pres, forces) = pl1();
    let s = solve_static_with(&m, &pres, &forces, &StaticOptions::default()).unwrap();
    got.push(("PL1 plate static", digest(s.displacement_values())));
    got.push((
        "PL1 plate response",
        digest(&response_values(&m, s.displacement_values())),
    ));
    let (m, pres, forces) = coupon(30.0);
    let s = solve_static_with(&m, &pres, &forces, &StaticOptions::default()).unwrap();
    got.push((
        "coupon 30 response",
        digest(&response_values(&m, s.displacement_values())),
    ));
    got.push(("count", got.len() as u64));
    for (name, d) in &got {
        println!(
            "    (\"{name}\", 0x{:04x}_{:04x}_{:04x}_{:04x}),",
            d >> 48,
            (d >> 32) & 0xffff,
            (d >> 16) & 0xffff,
            d & 0xffff
        );
    }
    match EXPECTED {
        None => panic!("no expected digests yet: print them on the base"),
        Some(expected) => {
            let mut bad = Vec::new();
            for ((name, d), (en, ed)) in got.iter().zip(expected.iter()) {
                let ok = name == en && d == ed;
                println!("DB1 {name}: 0x{d:016x} {}", if ok { "met" } else { "MISSED" });
                if !ok {
                    bad.push(format!("{name}: 0x{d:016x} != 0x{ed:016x}"));
                }
            }
            assert_eq!(got.len(), expected.len(), "count");
            assert!(bad.is_empty(), "changed: {bad:?}");
        }
    }
}
