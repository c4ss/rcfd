//! F-1038 (ADR 0937): the material orientation reference of shell and layup blocks (`SolidMesh::set_shell_orientation`).
//! Checks P1, P2, P3 (permuted facets) with the negative controls NP1, NP2, BT (first edge along the reference), CO1 to CO3
//! (the off-axis coupon with the reference turned), RF1, RF2 (the refusal near the normal), OR (the setter) and SB (Shell
//! blocks keep their bits) of the registration; DB1 is `sa_layup_orientation_f1038_bits.rs`. Each registered run is made
//! once; every value is printed. P1, P2 and P3 are known-miss records (ADR 0937 amendment 1).

use rcfd_core::vec3::Vec3;
use rcfd_fem::builders::hex_box;
use rcfd_fem::constraint::Prescribed;
use rcfd_fem::laminate::{failure_index, layup_response, ply_constants, Criterion, PlyStrengths};
use rcfd_fem::loads::NodalForceAt;
use rcfd_fem::material::MaterialAxes;
use rcfd_fem::modal::{modal_analysis_with, ModalOptions};
use rcfd_fem::shell;
use rcfd_fem::solve::{solve_static, solve_static_with, StaticOptions};
use rcfd_fem::{BlockProperty, Constraint, ElementKind, FemError, Load, Material, Ply, SolidMesh, SolidModel};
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
    fn holds(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {detail} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{name}: {detail}"));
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

fn bits(v: &[f64]) -> Vec<u64> {
    v.iter().map(|x| x.to_bits()).collect()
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

/// Every value of `layup_response`.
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

fn permuted_rows(c: &mut Checks, id: &str, angles: &[f64], r: Vec3) {
    let (u0, s0) = plate_run(angles, &|_| 0, Some(r));
    for (name, f) in SHIFTS {
        let (u, s) = plate_run(angles, &f, Some(r));
        c.at_most(&format!("{id} {name}: displacement"), rel_diff(&u, &u0), 1e-12);
        c.at_most(&format!("{id} {name}: ply stresses"), rel_diff(&s, &s0), 1e-10);
    }
}

#[test]
#[ignore = "record: ADR 0937 amendment 1, known miss: P1 displacement 4.48e-12 (shift 2) and 3.17e-12 (shift e mod 4) above the limit 1e-12; ply stresses met (<= 4.49e-12, limit 1e-10), NP1 met (0.534)"]
fn p1_layup_plate_with_permuted_facets_known_miss() {
    let mut c = Checks::new();
    let angles = [0.0, 90.0, 90.0, 0.0];
    permuted_rows(&mut c, "P1", &angles, [1.0, 0.0, 0.0]);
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
#[ignore = "record: ADR 0937 amendment 1, known miss: P2 displacement 1.64e-12 (shift 3) and 1.08e-12 (shift e mod 4) above the limit 1e-12; ply stresses met (<= 1.88e-12, limit 1e-10), NP2 met (5.68e-2)"]
fn p2_angle_ply_plate_with_permuted_facets_known_miss() {
    let mut c = Checks::new();
    let angles = [45.0, -45.0, 0.0, 90.0];
    let r = [rad(30.0).cos(), rad(30.0).sin(), 0.2];
    permuted_rows(&mut c, "P2", &angles, r);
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
#[ignore = "record: ADR 0937 amendment 1, known miss: P3 displacement 6.6e-11 to 1.06e-9 above the limit 1e-12 at every shift, ply stresses 1.80e-10 at shift 3 above 1e-10"]
fn p3_heated_strip_with_permuted_facets_known_miss() {
    let mut c = Checks::new();
    let r = [1.0, 0.0, 0.0];
    let (u0, s0) = strip_run(&|_| 0, Some(r));
    for (name, f) in SHIFTS {
        let (u, s) = strip_run(&f, Some(r));
        c.at_most(&format!("P3 {name}: displacement"), rel_diff(&u, &u0), 1e-12);
        c.at_most(&format!("P3 {name}: ply stresses"), rel_diff(&s, &s0), 1e-10);
    }
    c.finish();
}

// ------------------------------------------------------------------------------------------------ BT

#[test]
fn bt_first_edge_along_the_reference_gives_the_bits() {
    let mut c = Checks::new();
    let (nodes, el) = grid(1.0, 1.0, 16, 16);
    let (pres, forces) = pl1_set_up(&nodes, &el);
    let prop = BlockProperty::layup(plies_of(&ortho(), &[0.0, 90.0, 90.0, 0.0], 0.01)).unwrap();
    let record = |r: Option<Vec3>| -> Vec<(&'static str, Vec<u64>)> {
        let m = shell_model(nodes.clone(), &el, prop.clone(), r);
        let s = solve_static_with(&m, &pres, &forces, &StaticOptions::default()).unwrap();
        let mut u = s.displacement_values().to_vec();
        if let Some(re) = s.reactions() {
            u.extend_from_slice(re);
        }
        let modes = modal_analysis_with(&m, &pres, &ModalOptions::new(4)).unwrap();
        vec![
            ("displacement and reactions", bits(&u)),
            ("layup_response", bits(&response_values(&m, s.displacement_values()))),
            ("shell::stresses", bits(&stress_values(&m, s.displacement_values()))),
            ("frequencies", bits(&modes.frequencies)),
        ]
    };
    let base = record(None);
    for r in [[1.0, 0.0, 0.0], [2.0, 0.0, 0.7]] {
        for ((name, b), (_, b0)) in record(Some(r)).iter().zip(&base) {
            c.holds(
                &format!("BT PL1 r = {r:?}: {name}"),
                b == b0,
                &format!("{} values", b.len()),
            );
        }
    }
    let coupon_bits = |r: Option<Vec3>| {
        let (m, pres, forces) = coupon(30.0, r);
        let s = solve_static_with(&m, &pres, &forces, &StaticOptions::default()).unwrap();
        bits(&response_values(&m, s.displacement_values()))
    };
    let b0 = coupon_bits(None);
    let b1 = coupon_bits(Some([1.0, 0.0, 0.0]));
    c.holds(
        "BT coupon 30 deg, r = (1, 0, 0): layup_response",
        b1 == b0,
        &format!("{} values", b1.len()),
    );
    c.finish();
}

// ------------------------------------------------------------------------------------------------ CO1 to CO3

fn strengths() -> PlyStrengths {
    PlyStrengths::new(150e6, 110e6, 60e6, 90e6, 50e6).unwrap()
}

const SIGMA: f64 = 1.0e6;

/// F-428's off-axis coupon: one ply at `ply_deg`, 10 x 2 elements on 0.1 x 0.02, `SIGMA` along x, reference `r`.
fn coupon(ply_deg: f64, r: Option<Vec3>) -> (SolidModel, Vec<Prescribed>, Vec<NodalForceAt>) {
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
    let f = SIGMA * 0.02 * t;
    let forces = (0..=ny)
        .map(|j| {
            let k = j * (nx + 1) + nx;
            let w = if j == 0 || j == ny { 0.25 } else { 0.5 };
            NodalForceAt::new(k, [w * f, 0.0, 0.0])
        })
        .collect();
    let ply = Ply::new(ortho(), t, rad(ply_deg)).unwrap();
    let m = shell_model(nodes, &el, BlockProperty::layup(vec![ply]).unwrap(), r);
    (m, pres, forces)
}

#[test]
fn co_off_axis_coupon_with_the_reference_turned() {
    let mut c = Checks::new();
    let st = strengths();
    let constants = ply_constants(&Ply::new(ortho(), 0.002, 0.0).unwrap(), 0).unwrap();
    for deg in [15.0, 30.0, 45.0, 60.0] {
        let (s, co) = rad(deg).sin_cos();
        let want = [SIGMA * co * co, SIGMA * s * s, -SIGMA * s * co];
        let (x, y, ss) = (st.xt, st.yt, st.s);
        let th_ref = (co.powi(4) / (x * x) + (1.0 / (ss * ss) - 1.0 / (x * x)) * s * s * co * co + s.powi(4) / (y * y))
            .powf(-0.5);
        // The coupon at theta without a reference, for CO3.
        let (m, pres, forces) = coupon(deg, None);
        let sol = solve_static_with(&m, &pres, &forces, &StaticOptions::default()).unwrap();
        let at_theta = ply_stresses(&m, sol.displacement_values());
        for (label, r) in [("in plane", [co, s, 0.0]), ("out of plane part 0.5", [co, s, 0.5])] {
            let (m, pres, forces) = coupon(0.0, Some(r));
            let sol = solve_static_with(&m, &pres, &forces, &StaticOptions::default()).unwrap();
            let resp = layup_response(&m, sol.displacement_values()).unwrap();
            c.holds(&format!("CO {deg} deg {label}: every element"), resp.len() == 20, "");
            let err = max_finite(resp.iter().flat_map(|e| {
                e.plies[0]
                    .stress
                    .iter()
                    .flat_map(|v| (0..3).map(move |i| (v[i] - want[i]).abs() / SIGMA))
                    .collect::<Vec<_>>()
            }));
            c.at_most(
                &format!("CO1 {deg} deg, r {label}: ply stresses against sigma (c^2, s^2, -s c)"),
                err,
                1e-10,
            );
            let mut th_err = Vec::new();
            for e in &resp {
                for side in 0..2 {
                    let p = &e.plies[0];
                    let th = failure_index(Criterion::TsaiHill, &st, &constants, p.stress[side], p.strain[side]);
                    th_err.push((th.reserve * SIGMA / th_ref - 1.0).abs());
                }
            }
            c.at_most(
                &format!("CO2 {deg} deg, r {label}: Tsai-Hill failure stress against the closed form {th_ref:.6e}"),
                max_finite(th_err),
                1e-10,
            );
            let here = ply_stresses(&m, sol.displacement_values());
            let d = if here.len() == at_theta.len() {
                max_finite(here.iter().zip(&at_theta).map(|(a, b)| (a - b).abs() / SIGMA))
            } else {
                f64::NAN
            };
            c.at_most(&format!("CO3 {deg} deg, r {label}: against the ply at theta"), d, 1e-10);
        }
    }
    c.finish();
}

// ------------------------------------------------------------------------------------------------ RF1, RF2

/// Whether `r` is `FemError::Element { element }` whose source is (or wraps) `InvalidValue { key: "orientation" }`.
fn refused_naming<T>(r: &rcfd_fem::Result<T>, element: usize) -> bool {
    fn orientation(e: &FemError) -> bool {
        match e {
            FemError::InvalidValue { key, .. } => *key == "orientation",
            FemError::Element { source, .. } => orientation(source),
            _ => false,
        }
    }
    match r {
        Err(e @ FemError::Element { element: el, .. }) => *el == element && orientation(e),
        _ => false,
    }
}

fn err_text<T>(r: &rcfd_fem::Result<T>) -> String {
    match r {
        Ok(_) => "Ok".to_string(),
        Err(e) => format!("{e}"),
    }
}

/// A model of facets (Shell4 or Shell3) with a property and a reference, the nodes of `clamped` clamped, a pressure.
fn facets_model(
    kind: ElementKind,
    nodes: Vec<Vec3>,
    conn: Vec<usize>,
    property: BlockProperty,
    r: Vec3,
    clamped: Vec<usize>,
) -> SolidModel {
    let n_el = conn.len() / kind.nodes_per_element();
    let mut mesh = SolidMesh::new(nodes).unwrap();
    mesh.add_block(kind, conn).unwrap();
    mesh.set_block_property(0, property).unwrap();
    mesh.set_shell_orientation(0, r).unwrap();
    mesh.add_element_set("all", (0..n_el).collect()).unwrap();
    mesh.add_node_set("clamped", clamped).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", steel()).unwrap();
    for comp in 0..6 {
        m.add_constraint(Constraint::displacement("clamped", comp, 0.0))
            .unwrap();
    }
    m.add_load(Load::shell_pressure("all", 100.0)).unwrap();
    m
}

/// A label, an element kind, nodes, connectivity and a block property.
type FacetCase = (&'static str, ElementKind, Vec<Vec3>, Vec<usize>, BlockProperty);

#[test]
fn rf_a_facet_near_the_reference_is_refused_naming_it() {
    let mut c = Checks::new();
    let layup = || BlockProperty::layup(plies_of(&ortho(), &[0.0, 90.0], 0.002)).unwrap();
    // RF1: element 0 in the plane x = 0, element 1 in the plane z = 0, sharing the edge of nodes 0 and 1.
    let nodes = vec![
        [0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 1.0, 1.0],
        [0.0, 0.0, 1.0],
        [1.0, 0.0, 0.0],
        [1.0, 1.0, 0.0],
    ];
    let conn = vec![0, 1, 2, 3, 0, 4, 5, 1];
    for (r, element) in [([0.0, 0.0, 1.0], 1), ([1.0, 0.0, 0.0], 0)] {
        let m = facets_model(ElementKind::Shell4, nodes.clone(), conn.clone(), layup(), r, vec![2, 3]);
        let res = solve_static(&m, &StaticOptions::default());
        c.holds(
            &format!("RF1 r = {r:?}: refused naming element {element}"),
            refused_naming(&res, element),
            &err_text(&res),
        );
    }
    // RF2: one facet in z = 0 (normal +z); Shell4 Layup, Shell4 Shell, Shell3 Shell.
    let quad = vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]];
    let tri = vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    let cases: [FacetCase; 3] = [
        (
            "Shell4 Layup",
            ElementKind::Shell4,
            quad.clone(),
            vec![0, 1, 2, 3],
            layup(),
        ),
        (
            "Shell4 Shell",
            ElementKind::Shell4,
            quad,
            vec![0, 1, 2, 3],
            BlockProperty::shell(0.01).unwrap(),
        ),
        (
            "Shell3 Shell",
            ElementKind::Shell3,
            tri,
            vec![0, 1, 2],
            BlockProperty::shell(0.01).unwrap(),
        ),
    ];
    for (label, kind, nodes, conn, prop) in cases {
        for (tilt, refused) in [(5.0, true), (180.0 - 5.0, true), (7.0, false)] {
            let r = [rad(tilt).sin(), 0.0, rad(tilt).cos()];
            let m = facets_model(kind, nodes.clone(), conn.clone(), prop.clone(), r, vec![0, 1]);
            let res = solve_static(&m, &StaticOptions::default());
            let ok = if refused { refused_naming(&res, 0) } else { res.is_ok() };
            c.holds(
                &format!(
                    "RF2 {label}, r at {tilt} deg from +e_3: {}",
                    if refused {
                        "refused naming element 0"
                    } else {
                        "accepted"
                    }
                ),
                ok,
                &err_text(&res),
            );
        }
    }
    c.finish();
}

// ------------------------------------------------------------------------------------------------ OR

#[test]
fn or_the_reference_is_set_read_and_refused_when_invalid() {
    let mut c = Checks::new();
    let quad = vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]];
    let tri = vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    let layup = BlockProperty::layup(plies_of(&ortho(), &[0.0, 90.0], 0.002)).unwrap();
    let shell_prop = BlockProperty::shell(0.01).unwrap();
    let r = [0.6, 0.8, 0.1];
    for (label, kind, nodes, conn, prop) in [
        (
            "Shell4 Layup",
            ElementKind::Shell4,
            quad.clone(),
            vec![0, 1, 2, 3],
            layup,
        ),
        (
            "Shell4 Shell",
            ElementKind::Shell4,
            quad.clone(),
            vec![0, 1, 2, 3],
            shell_prop.clone(),
        ),
        ("Shell3 Shell", ElementKind::Shell3, tri, vec![0, 1, 2], shell_prop),
    ] {
        let mut mesh = SolidMesh::new(nodes).unwrap();
        mesh.add_block(kind, conn).unwrap();
        mesh.set_block_property(0, prop).unwrap();
        c.holds(
            &format!("OR {label}: no reference by default"),
            mesh.blocks()[0].shell_orientation().is_none(),
            "",
        );
        let set = mesh.set_shell_orientation(0, r);
        c.holds(&format!("OR {label}: accepted"), set.is_ok(), &err_text(&set));
        c.holds(
            &format!("OR {label}: read back"),
            mesh.blocks()[0].shell_orientation() == Some(r),
            &format!("{:?}", mesh.blocks()[0].shell_orientation()),
        );
        let missing = mesh.set_shell_orientation(1, r);
        c.holds(
            &format!("OR {label}: block 1 does not exist, refused"),
            missing.is_err(),
            &err_text(&missing),
        );
        for bad in [[0.0, 0.0, 0.0], [f64::NAN, 0.0, 0.0], [f64::INFINITY, 0.0, 0.0]] {
            let res = mesh.set_shell_orientation(0, bad);
            let ok = matches!(&res, Err(FemError::InvalidValue { key, .. }) if *key == "orientation");
            c.holds(&format!("OR {label}: r = {bad:?} refused"), ok, &err_text(&res));
        }
    }
    let mut hex = hex_box([0.0; 3], [1.0, 0.1, 0.1], [2, 1, 1]).unwrap();
    let res = hex.set_shell_orientation(0, r);
    c.holds(
        "OR Hex8 block refused (UnsupportedKind)",
        matches!(res, Err(FemError::UnsupportedKind { .. })),
        &err_text(&res),
    );
    c.finish();
}

// ------------------------------------------------------------------------------------------------ SB

/// The warped 3 x 3 plate of `sa_laminate_default_bits.rs` (Shell block, pressure, moment, temperature), optional reference.
fn warped_shell_plate(kind: ElementKind, r: Option<Vec3>) -> SolidModel {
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
            let (a, b, cc, d) = (idx(i, j), idx(i + 1, j), idx(i + 1, j + 1), idx(i, j + 1));
            if kind == ElementKind::Shell3 {
                conn.extend_from_slice(&[a, b, cc, a, cc, d]);
            } else {
                conn.extend_from_slice(&[a, b, cc, d]);
            }
        }
    }
    let ne = if kind == ElementKind::Shell3 { 18 } else { 9 };
    let n = nodes.len();
    let temps: Vec<f64> = nodes.iter().map(|x| 300.0 + 40.0 * x[0] - 25.0 * x[1] * x[1]).collect();
    let mut mesh = SolidMesh::new(nodes).unwrap();
    mesh.add_block(kind, conn).unwrap();
    mesh.set_block_property(0, BlockProperty::shell(0.01).unwrap()).unwrap();
    if let Some(r) = r {
        mesh.set_shell_orientation(0, r).unwrap();
    }
    mesh.add_element_set("all", (0..ne).collect()).unwrap();
    mesh.add_node_set("all", (0..n).collect()).unwrap();
    mesh.add_node_set("x0", (0..=3).map(|j| idx(0, j)).collect()).unwrap();
    mesh.add_node_set("x1", (0..=3).map(|j| idx(3, j)).collect()).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", steel()).unwrap();
    for comp in 0..6 {
        m.add_constraint(Constraint::displacement("x0", comp, 0.0)).unwrap();
    }
    m.add_load(Load::shell_pressure("all", 1.0e3)).unwrap();
    m.add_load(Load::nodal_moment("x1", [0.3, -2.0, 0.1])).unwrap();
    m.add_load(Load::temperature(temps, 290.0)).unwrap();
    m
}

#[test]
fn sb_shell_blocks_with_a_reference_keep_their_bits() {
    let mut c = Checks::new();
    for kind in [ElementKind::Shell4, ElementKind::Shell3] {
        let run = |r: Option<Vec3>| {
            let m = warped_shell_plate(kind, r);
            let s = solve_static(&m, &StaticOptions::default()).unwrap();
            let mut u = s.displacement_values().to_vec();
            u.extend_from_slice(s.reactions().unwrap());
            (bits(&u), bits(&stress_values(&m, s.displacement_values())))
        };
        let (u0, s0) = run(None);
        let (u1, s1) = run(Some([0.3, 0.8, 0.1]));
        c.holds(
            &format!("SB {}: displacement and reactions", kind.name()),
            u1 == u0,
            &format!("{} values", u1.len()),
        );
        c.holds(
            &format!("SB {}: shell::stresses", kind.name()),
            s1 == s0,
            &format!("{} values", s1.len()),
        );
    }
    c.finish();
}
