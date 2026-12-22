//! F-1061 (ADR 1264): the Shell4 steel strip of ADR 0937's diagnosis under a non-uniform temperature, meshed again with every
//! facet's nodes shifted cyclically, against limits from a rounding analysis: S1 the free strip (one node clamped), S2 the
//! strip also held against its in-plane rotation, E1 to E3 the matrix and the thermal load of one facet, with the negative
//! controls NC1, NC2. The registered run is made once; every value is printed.

use rcfd_core::vec3::Vec3;
use rcfd_fem::constraint::Prescribed;
use rcfd_fem::shell::{element_stiffness, thermal_load_vector};
use rcfd_fem::solve::{solve_static_with, StaticOptions};
use rcfd_fem::{BlockProperty, Constraint, ElementKind, Load, Material, SolidMesh, SolidModel};

struct Checks(Vec<String>);

impl Checks {
    fn row(&mut self, name: &str, value: f64, ok: bool, limit: &str) {
        println!(
            "{name}: {value:.4e} (limit {limit}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value:e}, limit {limit}"));
        }
    }
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        self.row(name, value, value <= limit, &format!("<= {limit:e}"));
    }
    fn at_least(&mut self, name: &str, value: f64, limit: f64) {
        self.row(
            name,
            value,
            value.is_finite() && value >= limit,
            &format!(">= {limit:e}"),
        );
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:#?}", self.0);
    }
}

const T_REF: f64 = 293.15;
const THICKNESS: f64 = 0.002;

fn steel() -> Material {
    Material::isotropic_elastic(2.0e11, 0.3, 7850.0, 1.2e-5).unwrap()
}

/// The strip: 20 x 4 facets on 0.1 x 0.02 m, listed counter-clockwise from the lower left corner.
fn strip_mesh() -> (Vec<Vec3>, Vec<[usize; 4]>) {
    let (nx, ny) = (20, 4);
    let idx = |i: usize, j: usize| j * (nx + 1) + i;
    let mut nodes = Vec::new();
    for j in 0..=ny {
        for i in 0..=nx {
            nodes.push([0.1 * i as f64 / nx as f64, 0.02 * j as f64 / ny as f64, 0.0]);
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

/// `c` started at its entry `s`.
fn shifted<T: Copy>(c: &[T; 4], s: usize) -> [T; 4] {
    std::array::from_fn(|i| c[(s + i) % 4])
}

type Shift = (&'static str, fn(usize) -> usize);

const SHIFTS: [Shift; 4] = [
    ("shift 1", |_| 1),
    ("shift 2", |_| 2),
    ("shift 3", |_| 3),
    ("shift e mod 4", |e| e % 4),
];

fn temperature(k: usize) -> f64 {
    T_REF + 10.0 + (k % 7) as f64
}

/// The displacement of the strip with facet `e` started at its node `shift(e)`, node 0 clamped, `held`: also `u_y = 0` at node
/// 20, the other end of the edge.
fn strip(shift: &dyn Fn(usize) -> usize, held: bool, temperature: &dyn Fn(usize) -> f64) -> Vec<f64> {
    let (nodes, el) = strip_mesh();
    let n = nodes.len();
    let conn: Vec<[usize; 4]> = el.iter().enumerate().map(|(e, c)| shifted(c, shift(e))).collect();
    // NC2, second part: a facet keeps its node list only where the shift is 0.
    for (e, (a, b)) in conn.iter().zip(&el).enumerate() {
        assert_eq!(a == b, shift(e) == 0, "facet {e}");
    }
    let mut mesh = SolidMesh::new(nodes).unwrap();
    mesh.add_block(ElementKind::Shell4, conn.into_iter().flatten().collect())
        .unwrap();
    mesh.set_block_property(0, BlockProperty::shell(THICKNESS).unwrap())
        .unwrap();
    mesh.add_element_set("all", (0..el.len()).collect()).unwrap();
    mesh.add_node_set("origin", vec![0]).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", steel()).unwrap();
    for comp in 0..6 {
        m.add_constraint(Constraint::displacement("origin", comp, 0.0)).unwrap();
    }
    m.add_load(Load::temperature((0..n).map(temperature).collect(), T_REF))
        .unwrap();
    let extra = if held {
        vec![Prescribed::new(20, 1, 0.0)]
    } else {
        Vec::new()
    };
    let s = solve_static_with(&m, &extra, &[], &StaticOptions::default()).unwrap();
    s.displacement_values().to_vec()
}

fn max_abs(v: impl IntoIterator<Item = f64>) -> f64 {
    v.into_iter()
        .fold(0.0, |m, x| if x.is_nan() { x } else { x.abs().max(m) })
}

/// `max abs(a - b) / max abs(b)`.
fn rel_diff(a: &[f64], b: &[f64]) -> f64 {
    assert_eq!(a.len(), b.len());
    max_abs(a.iter().zip(b).map(|(x, y)| x - y)) / max_abs(b.iter().copied())
}

#[test]
fn s1_free_strip_with_shifted_facets() {
    let mut c = Checks(Vec::new());
    let u0 = strip(&|_| 0, false, &temperature);
    println!("S1 max abs(u) {:.4e}", max_abs(u0.iter().copied()));
    for (name, f) in SHIFTS {
        let u = strip(&f, false, &temperature);
        c.at_most(&format!("S1 {name}"), rel_diff(&u, &u0), 4e-4);
    }
    let moved = strip(&|_| 0, false, &|k| temperature(k + 1));
    c.at_least("NC1 temperatures moved by one node", rel_diff(&moved, &u0), 4e-2);
    c.finish();
}

#[test]
fn s2_strip_held_in_its_plane_with_shifted_facets() {
    let mut c = Checks(Vec::new());
    let u0 = strip(&|_| 0, true, &temperature);
    println!("S2 max abs(u) {:.4e}", max_abs(u0.iter().copied()));
    for (name, f) in SHIFTS {
        let u = strip(&f, true, &temperature);
        c.at_most(&format!("S2 {name}"), rel_diff(&u, &u0), 8e-9);
    }
    c.finish();
}

/// The matrix and the load of a facet started at its node `s`, put back in the node order of `s = 0` if `back`.
fn facet_data(x: &[Vec3; 4], t: f64, dt: &[f64; 4], s: usize, back: bool) -> (Vec<f64>, Vec<f64>) {
    let xs = shifted(x, s);
    let k = element_stiffness(&xs, t, &steel()).unwrap();
    let f = thermal_load_vector(&xs, t, &steel(), &shifted(dt, s)).unwrap();
    let at = |i: usize| if back { 6 * ((i / 6 + 4 - s) % 4) + i % 6 } else { i };
    let v = k.values();
    let kb = (0..24 * 24).map(|q| v[at(q / 24) * 24 + at(q % 24)]).collect();
    (kb, (0..24).map(|i| f[at(i)]).collect())
}

/// The largest entry difference of the matrices over `sqrt(K_ii K_jj)`.
fn matrix_diff(a: &[f64], b: &[f64]) -> f64 {
    max_abs((0..24 * 24).map(|q| (a[q] - b[q]) / (b[q / 24 * 25] * b[q % 24 * 25]).sqrt()))
}

/// The largest differences of the matrix and the load over the shifts 1, 2, 3.
fn facet_diffs(x: &[Vec3; 4], t: f64, dt: &[f64; 4]) -> (f64, f64) {
    let (k0, f0) = facet_data(x, t, dt, 0, true);
    let d: Vec<(f64, f64)> = (1..4)
        .map(|s| {
            let (k, f) = facet_data(x, t, dt, s, true);
            (matrix_diff(&k, &k0), rel_diff(&f, &f0))
        })
        .collect();
    (max_abs(d.iter().map(|p| p.0)), max_abs(d.iter().map(|p| p.1)))
}

#[test]
fn e_one_facet_with_shifted_nodes() {
    let mut c = Checks(Vec::new());
    let (nodes, el) = strip_mesh();
    let d: Vec<(f64, f64)> = el
        .iter()
        .map(|e| facet_diffs(&e.map(|k| nodes[k]), THICKNESS, &e.map(|k| temperature(k) - T_REF)))
        .collect();
    c.at_most("E1 strip facets, matrix", max_abs(d.iter().map(|p| p.0)), 2e-14);
    c.at_most("E2 strip facets, thermal load", max_abs(d.iter().map(|p| p.1)), 2e-14);

    let warped = [
        [0.0, 0.0, 0.01],
        [1.1, 0.1, -0.01],
        [1.0, 0.9, 0.02],
        [-0.1, 1.05, -0.005],
    ];
    let (k, f) = facet_diffs(&warped, 0.05, &[10.0, 13.0, 16.0, 12.0]);
    c.at_most("E3 warped facet, matrix", k, 2e-13);
    c.at_most("E3 warped facet, thermal load", f, 6e-14);

    let x = el[0].map(|k| nodes[k]);
    let k0 = facet_data(&x, THICKNESS, &[10.0; 4], 0, true).0;
    let k1 = facet_data(&x, THICKNESS, &[10.0; 4], 1, false).0;
    c.at_least(
        "NC2 matrix of the shifted facet, nodes not put back",
        matrix_diff(&k1, &k0),
        1e-2,
    );
    c.finish();
}
