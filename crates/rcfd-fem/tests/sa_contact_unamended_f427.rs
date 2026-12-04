//! F-427 (ADR 0978): the interference fit of ADR 0507 D7 I in plane stress, run again on main with its I1, I2, I4 and NI
//! rows and limits as ADR 0507 registered them, the I3 row left out (ADR 0513 checks it in its own form). `fit_model`,
//! the helpers and the body are copies of `sa_contact.rs` (ADR 0507), unchanged but for the I3 row.

use rcfd_core::vec3::Vec3;
use rcfd_fem::contact::{solve, ContactOptions, ContactPair, Target};
use rcfd_fem::nonlinear::NewtonOptions;
use rcfd_fem::recover::IntegrationPointField;
use rcfd_fem::{Constraint, ElementKind, FaceRef, Material, SolidMesh, SolidModel};
use std::f64::consts::PI;

struct Checks(Vec<String>);

impl Checks {
    fn new() -> Checks {
        Checks(Vec::new())
    }
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value.is_finite() && value <= limit;
        println!(
            "{name}: {value:.6e} (limit <= {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value:e} > {limit:e}"));
        }
    }
    fn at_least(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value.is_finite() && value >= limit;
        println!(
            "{name}: {value:.6e} (limit >= {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value:e} < {limit:e}"));
        }
    }
    fn holds(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {detail} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{name}: {detail}"));
        }
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:?}", self.0);
    }
}

/// The largest of the values; infinite if any is not finite (a NaN must not hide behind `f64::max`).
fn worst(values: impl IntoIterator<Item = f64>) -> f64 {
    let mut w: f64 = 0.0;
    for v in values {
        if !v.is_finite() {
            return f64::INFINITY;
        }
        w = w.max(v);
    }
    w
}

fn elastic(e: f64, nu: f64) -> Material {
    Material::isotropic_elastic(e, nu, 1.0, 0.0).unwrap()
}

fn newton() -> NewtonOptions {
    NewtonOptions::new(1).max_iterations(30)
}

const E_FIT: f64 = 2.0e11;
const NU_FIT: f64 = 0.3;
const A_FIT: f64 = 1.0;
const B_FIT: f64 = 2.0;
const D_FIT: f64 = 1e-3;
const T_FIT: f64 = 0.1;
const N_FIT: usize = 64;

struct Fit {
    model: SolidModel,
    ring: Vec<usize>,
    shaft: Vec<usize>,
}

fn fit_model() -> Fit {
    let dth = 2.0 * PI / N_FIT as f64;
    let mut pts: Vec<[f64; 2]> = Vec::new();
    // Core grid (i, j), 17 x 17, half-width 0.5.
    let m = 16;
    let core = |i: usize, j: usize| i + (m + 1) * j;
    for j in 0..=m {
        for i in 0..=m {
            pts.push([-0.5 + i as f64 / m as f64, -0.5 + j as f64 / m as f64]);
        }
    }
    // Perimeter, counter-clockwise from (0.5, 0) = grid (16, 8).
    let mut per = Vec::new();
    for j in 8..=m {
        per.push(core(m, j));
    }
    for i in (0..m).rev() {
        per.push(core(i, m));
    }
    for j in (0..m).rev() {
        per.push(core(0, j));
    }
    for i in 1..=m {
        per.push(core(i, 0));
    }
    for j in 1..8 {
        per.push(core(m, j));
    }
    assert_eq!(per.len(), N_FIT);
    let av = A_FIT / (dth / 2.0).cos();
    let layers = 6;
    let mut band = vec![per.clone()];
    for l in 1..=layers {
        let s = l as f64 / layers as f64;
        let mut row = Vec::new();
        for (p, &q) in per.iter().enumerate() {
            let th = (p as f64 + 0.5) * dth;
            let c = pts[q];
            pts.push([
                (1.0 - s) * c[0] + s * av * th.cos(),
                (1.0 - s) * c[1] + s * av * th.sin(),
            ]);
            row.push(pts.len() - 1);
        }
        band.push(row);
    }
    // Ring (j, k).
    let ring0 = pts.len();
    let rk = |k: usize| (A_FIT - D_FIT) + k as f64 * (B_FIT - A_FIT + D_FIT) / 8.0;
    let ring = |j: usize, k: usize| ring0 + (j % N_FIT) + N_FIT * k;
    for k in 0..=8 {
        for j in 0..N_FIT {
            let th = j as f64 * dth;
            pts.push([rk(k) * th.cos(), rk(k) * th.sin()]);
        }
    }
    let n2 = pts.len();
    let mut nodes: Vec<Vec3> = pts.iter().map(|p| [p[0], p[1], 0.0]).collect();
    nodes.extend(pts.iter().map(|p| [p[0], p[1], T_FIT]));
    let hex = |q: [usize; 4]| [q[0], q[1], q[2], q[3], q[0] + n2, q[1] + n2, q[2] + n2, q[3] + n2];
    let mut conn = Vec::new();
    let mut shaft_el = Vec::new();
    let mut ring_el = Vec::new();
    let mut shaft_out = Vec::new();
    let mut ring_in = Vec::new();
    let mut e = 0;
    for j in 0..m {
        for i in 0..m {
            conn.extend_from_slice(&hex([core(i, j), core(i + 1, j), core(i + 1, j + 1), core(i, j + 1)]));
            shaft_el.push(e);
            e += 1;
        }
    }
    for l in 0..layers {
        for p in 0..N_FIT {
            let p1 = (p + 1) % N_FIT;
            conn.extend_from_slice(&hex([band[l][p], band[l + 1][p], band[l + 1][p1], band[l][p1]]));
            shaft_el.push(e);
            if l == layers - 1 {
                shaft_out.push(FaceRef { element: e, face: 3 });
            }
            e += 1;
        }
    }
    for k in 0..8 {
        for j in 0..N_FIT {
            conn.extend_from_slice(&hex([ring(j, k), ring(j, k + 1), ring(j + 1, k + 1), ring(j + 1, k)]));
            ring_el.push(e);
            if k == 0 {
                ring_in.push(FaceRef { element: e, face: 5 });
            }
            e += 1;
        }
    }
    let mut mesh = SolidMesh::new(nodes).unwrap();
    mesh.add_block(ElementKind::Hex8, conn).unwrap();
    let ne = mesh.n_elements();
    mesh.add_element_set("all", (0..ne).collect()).unwrap();
    mesh.add_surface_set("ring_in", ring_in).unwrap();
    mesh.add_surface_set("shaft_out", shaft_out).unwrap();
    mesh.add_node_set("z0", (0..n2).collect()).unwrap();
    let both = |v: usize| vec![v, v + n2];
    mesh.add_node_set("centre", both(core(8, 8))).unwrap();
    mesh.add_node_set("shaft_x", both(core(m, 8))).unwrap();
    mesh.add_node_set("ring_0", both(ring(0, 8))).unwrap();
    let mut r90 = both(ring(16, 8));
    r90.extend(both(ring(48, 8)));
    mesh.add_node_set("ring_90_270", r90).unwrap();
    let mut model = SolidModel::new(mesh);
    model.add_material("all", elastic(E_FIT, NU_FIT)).unwrap();
    model.add_constraint(Constraint::displacement("z0", 2, 0.0)).unwrap();
    model
        .add_constraint(Constraint::displacement("centre", 0, 0.0))
        .unwrap();
    model
        .add_constraint(Constraint::displacement("centre", 1, 0.0))
        .unwrap();
    model
        .add_constraint(Constraint::displacement("shaft_x", 1, 0.0))
        .unwrap();
    model
        .add_constraint(Constraint::displacement("ring_0", 1, 0.0))
        .unwrap();
    model
        .add_constraint(Constraint::displacement("ring_90_270", 0, 0.0))
        .unwrap();
    Fit {
        model,
        ring: ring_el,
        shaft: shaft_el,
    }
}

#[test]
fn i1_i2_i4_ni_plane_stress_fit() {
    let fit = fit_model();
    let m = &fit.model;
    println!(
        "I model: {} ring and {} shaft elements",
        fit.ring.len(),
        fit.shaft.len()
    );
    let pair = ContactPair::new("ring_in", Target::Surface("shaft_out".into()), 100.0 * E_FIT / 0.125);
    let r = solve(m, &[], &[], &[pair], &ContactOptions::new(1, 1e-9).newton(newton())).unwrap();
    let p_cf = E_FIT * D_FIT * (B_FIT * B_FIT - A_FIT * A_FIT) / (2.0 * A_FIT * B_FIT * B_FIT);
    let mean = r.nodes.iter().map(|n| n.pressure).sum::<f64>() / r.nodes.len() as f64;
    let mut c = Checks::new();
    println!(
        "I contact pressure: mean {mean:.6e}, closed form {p_cf:.6e}, {} nodes",
        r.nodes.len()
    );
    c.holds(
        "I nodes",
        r.nodes.len() == 2 * N_FIT,
        &format!("{} contactor nodes", r.nodes.len()),
    );
    c.at_most(
        "I1 every node's pressure",
        worst(r.nodes.iter().map(|n| (n.pressure / p_cf - 1.0).abs())),
        2e-2,
    );
    c.at_most("I1 mean pressure", (mean / p_cf - 1.0).abs(), 2e-2);
    let u = r.result.displacement_values();
    let f = IntegrationPointField::compute(m, u).unwrap();
    let off = f.offsets();
    let mut hoop = Vec::new();
    for &e in &fit.ring {
        let s = &f.stress()[off[e]..off[e + 1]];
        let np = s.len() as f64;
        let mut avg = [0.0; 6];
        for p in s {
            for i in 0..6 {
                avg[i] += p[i] / np;
            }
        }
        let en = m.mesh().element_nodes(e);
        let (mut cx, mut cy) = (0.0, 0.0);
        for &v in en {
            cx += m.mesh().nodes()[v][0] / 8.0;
            cy += m.mesh().nodes()[v][1] / 8.0;
        }
        let rc = (cx * cx + cy * cy).sqrt();
        let (co, si) = (cx / rc, cy / rc);
        let st = avg[0] * si * si - 2.0 * avg[3] * si * co + avg[1] * co * co;
        let lame = mean * A_FIT * A_FIT * (1.0 + B_FIT * B_FIT / (rc * rc)) / (B_FIT * B_FIT - A_FIT * A_FIT);
        hoop.push((st / lame - 1.0).abs());
    }
    c.at_most("I2 ring hoop stress against Lame", worst(hoop), 2e-2);
    c.at_most("I4 penetration", r.steps[0].solves.last().unwrap().penetration, 1e-9);
    let rigid = E_FIT * D_FIT * (B_FIT * B_FIT - A_FIT * A_FIT)
        / (A_FIT * ((1.0 + NU_FIT) * B_FIT * B_FIT + (1.0 - NU_FIT) * A_FIT * A_FIT));
    let ni = (mean / rigid - 1.0).abs();
    println!("NI against the rigid-shaft form {rigid:.6e}: {ni:.6e}");
    c.at_least("NI rigid-shaft form (negative control)", ni, 0.2);
    c.finish();
}
