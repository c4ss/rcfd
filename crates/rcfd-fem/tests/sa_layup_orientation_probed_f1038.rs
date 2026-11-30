//! F-1038 (ADR 0940): ADR 0937's checks P1, P2, P3 of the permuted facets, with its negative controls NP1, NP2, run again
//! with the displacement and ply-stress limits that ADR 0940 took from a probe of the Shell4 element's own node-order spread
//! on the same models without the orientation code (4 times the largest probe value, rounded up: ADR 0463's rule). The
//! models, loads, supports, shifts and measures are ADR 0937's (`sa_layup_orientation_f1038.rs`, whose P1 to P3 stay
//! ignored records with the limit 1e-12). Each registered run is made once; every value is printed.

use rcfd_core::vec3::Vec3;
use rcfd_fem::constraint::Prescribed;
use rcfd_fem::laminate::layup_response;
use rcfd_fem::loads::NodalForceAt;
use rcfd_fem::material::MaterialAxes;
use rcfd_fem::solve::{solve_static, solve_static_with, StaticOptions};
use rcfd_fem::{BlockProperty, Constraint, ElementKind, Load, Material, Ply, SolidMesh, SolidModel};
use std::f64::consts::PI;

struct Checks(Vec<String>);

impl Checks {
    fn new() -> Checks {
        Checks(Vec::new())
    }
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value.is_finite() && value <= limit;
        println!(
            "{name}: {value:.4e} (limit <= {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value:e} > {limit:e}"));
        }
    }
    fn above(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value.is_finite() && value > limit;
        println!(
            "{name}: {value:.4e} (limit > {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value:e} <= {limit:e}"));
        }
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:#?}", self.0);
    }
}

/// The largest of finite values; NaN if any is not finite.
fn max_finite(v: impl IntoIterator<Item = f64>) -> f64 {
    let mut m = 0.0f64;
    for x in v {
        if !x.is_finite() {
            return f64::NAN;
        }
        m = m.max(x);
    }
    m
}

fn rad(deg: f64) -> f64 {
    deg * PI / 180.0
}

// ------------------------------------------------------------------------------------------------ data (as sa_laminate.rs)

fn ortho_with(alpha: [f64; 2]) -> Material {
    let axes = MaterialAxes::fixed([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]).unwrap();
    Material::orthotropic(
        [10.0e9, 4.0e9, 4.0e9],
        [0.35, 0.35, 0.45],
        [1.6e9, 1.6e9, 1.4e9],
        1400.0,
        [alpha[0], alpha[1], alpha[1]],
        axes,
    )
    .unwrap()
}

fn ortho() -> Material {
    ortho_with([2.0e-5, 6.0e-5])
}

fn steel() -> Material {
    Material::isotropic_elastic(2.0e11, 0.3, 7850.0, 1.2e-5).unwrap()
}

fn plies_of(material: &Material, angles: &[f64], t: f64) -> Vec<Ply> {
    let tk = t / angles.len() as f64;
    angles
        .iter()
        .map(|&a| Ply::new(material.clone(), tk, rad(a)).unwrap())
        .collect()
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

/// Every facet's nodes shifted cyclically: facet `e` starts at its node `shift(e)` (the normal is kept).
fn shifted(el: &[[usize; 4]], shift: impl Fn(usize) -> usize) -> Vec<[usize; 4]> {
    el.iter()
        .enumerate()
        .map(|(e, c)| {
            let s = shift(e) % 4;
            [c[s], c[(s + 1) % 4], c[(s + 2) % 4], c[(s + 3) % 4]]
        })
        .collect()
}

/// A Shell4 model of the nodes and elements with a block property, a block material and an optional reference.
fn shell_model(nodes: Vec<Vec3>, el: &[[usize; 4]], property: BlockProperty, r: Option<Vec3>) -> SolidModel {
    let n = nodes.len();
    let mut mesh = SolidMesh::new(nodes).unwrap();
    mesh.add_block(ElementKind::Shell4, el.iter().flatten().copied().collect())
        .unwrap();
    mesh.set_block_property(0, property).unwrap();
    if let Some(r) = r {
        mesh.set_shell_orientation(0, r).unwrap();
    }
    mesh.add_element_set("all", (0..el.len()).collect()).unwrap();
    mesh.add_node_set("all", (0..n).collect()).unwrap();
    mesh.add_node_set("origin", vec![0]).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", steel()).unwrap();
    m
}

/// The ply stresses of `layup_response`, element by element, ply by ply, bottom and top, three components each.
fn ply_stresses(m: &SolidModel, u: &[f64]) -> Vec<f64> {
    let mut v = Vec::new();
    for r in layup_response(m, u).unwrap() {
        for p in &r.plies {
            for s in 0..2 {
                v.extend_from_slice(&p.stress[s]);
            }
        }
    }
    v
}

/// `max abs(a - b) / max abs(b)`.
fn rel_diff(a: &[f64], b: &[f64]) -> f64 {
    if a.len() != b.len() {
        return f64::NAN;
    }
    let scale = max_finite(b.iter().map(|x| x.abs()));
    max_finite(a.iter().zip(b).map(|(x, y)| (x - y).abs())) / scale
}

// ------------------------------------------------------------------------------------------------ the PL1 plate

/// The prescribed unknowns and the sinusoidal load of F-428's PL1 plate (16 x 16 on the unit square).
fn pl1_set_up(nodes: &[Vec3], el: &[[usize; 4]]) -> (Vec<Prescribed>, Vec<NodalForceAt>) {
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
    for e in el {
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
    (pres, forces)
}

/// The displacement and ply stresses of the PL1 plate with the plies at `angles`, facets shifted by `shift`, reference `r`.
fn plate_run(angles: &[f64], shift: &dyn Fn(usize) -> usize, r: Option<Vec3>) -> (Vec<f64>, Vec<f64>) {
    let (nodes, el) = grid(1.0, 1.0, 16, 16);
    let (pres, forces) = pl1_set_up(&nodes, &el);
    let prop = BlockProperty::layup(plies_of(&ortho(), angles, 0.01)).unwrap();
    let m = shell_model(nodes, &shifted(&el, shift), prop, r);
    let s = solve_static_with(&m, &pres, &forces, &StaticOptions::default()).unwrap();
    let u = s.displacement_values().to_vec();
    let st = ply_stresses(&m, &u);
    (u, st)
}

type Shift = (&'static str, fn(usize) -> usize);

const SHIFTS: [Shift; 4] = [
    ("shift 1", |_| 1),
    ("shift 2", |_| 2),
    ("shift 3", |_| 3),
    ("shift e mod 4", |e| e % 4),
];

/// The rows of the four shifts against the unshifted mesh, both with the reference `r`, at the probed limits.
fn permuted_rows(c: &mut Checks, id: &str, angles: &[f64], r: Vec3, limit_u: f64, limit_s: f64) {
    let (u0, s0) = plate_run(angles, &|_| 0, Some(r));
    for (name, f) in SHIFTS {
        let (u, s) = plate_run(angles, &f, Some(r));
        c.at_most(&format!("{id} {name}: displacement"), rel_diff(&u, &u0), limit_u);
        c.at_most(&format!("{id} {name}: ply stresses"), rel_diff(&s, &s0), limit_s);
    }
}

#[test]
fn pp1_layup_plate_with_permuted_facets_probed_limit() {
    let mut c = Checks::new();
    let angles = [0.0, 90.0, 90.0, 0.0];
    permuted_rows(&mut c, "PP1", &angles, [1.0, 0.0, 0.0], 3e-11, 3e-11);
    // NP1: without the reference the shifted mesh is another laminate.
    let (u0, s0) = plate_run(&angles, &|_| 0, Some([1.0, 0.0, 0.0]));
    let (u1, s1) = plate_run(&angles, &|_| 1, None);
    println!("NP1 displacement difference (recorded) {:.4e}", rel_diff(&u1, &u0));
    c.above(
        "NP1 shift 1 without the reference: ply stresses",
        rel_diff(&s1, &s0),
        1e-2,
    );
    c.finish();
}

#[test]
fn pp2_angle_ply_plate_with_permuted_facets_probed_limit() {
    let mut c = Checks::new();
    let angles = [45.0, -45.0, 0.0, 90.0];
    let r = [rad(30.0).cos(), rad(30.0).sin(), 0.2];
    permuted_rows(&mut c, "PP2", &angles, r, 2e-11, 2e-11);
    let (u0, s0) = plate_run(&angles, &|_| 0, Some(r));
    let (u1, s1) = plate_run(&angles, &|_| 1, None);
    println!("NP2 ply stress difference (recorded) {:.4e}", rel_diff(&s1, &s0));
    c.above(
        "NP2 shift 1 without the reference: displacement",
        rel_diff(&u1, &u0),
        1e-4,
    );
    c.finish();
}

/// F-428's heated `[0/90]` strip with the facets shifted and the reference `r`: displacement and ply stresses.
fn strip_run(shift: &dyn Fn(usize) -> usize, r: Option<Vec3>) -> (Vec<f64>, Vec<f64>) {
    let mat = ortho();
    let (nodes, el) = grid(0.1, 0.02, 20, 4);
    let n = nodes.len();
    let prop = BlockProperty::layup(plies_of(&mat, &[0.0, 90.0], 0.002)).unwrap();
    let mut m = shell_model(nodes, &shifted(&el, shift), prop, r);
    for comp in 0..6 {
        m.add_constraint(Constraint::displacement("origin", comp, 0.0)).unwrap();
    }
    m.add_load(Load::temperature(vec![293.15 + 10.0; n], 293.15)).unwrap();
    let s = solve_static(&m, &StaticOptions::default()).unwrap();
    let u = s.displacement_values().to_vec();
    let st = ply_stresses(&m, &u);
    (u, st)
}

#[test]
fn pp3_heated_strip_with_permuted_facets_probed_limit() {
    let mut c = Checks::new();
    let r = [1.0, 0.0, 0.0];
    let (u0, s0) = strip_run(&|_| 0, Some(r));
    for (name, f) in SHIFTS {
        let (u, s) = strip_run(&f, Some(r));
        c.at_most(&format!("PP3 {name}: displacement"), rel_diff(&u, &u0), 4e-9);
        c.at_most(&format!("PP3 {name}: ply stresses"), rel_diff(&s, &s0), 7e-10);
    }
    c.finish();
}
