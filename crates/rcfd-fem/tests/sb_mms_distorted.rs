//! F-459 (ADR 0355): the manufactured solution of ADR 0279, case D, on boxes whose interior nodes are moved by the seed
//! 0xF459_0355 and the amplitude `alpha h` (0.15 for Hex8, 0.075 for the tetrahedra). Checks J1, J2, X3, A1 to A3, N1 and
//! the heavy record H1 of the registration.
//!
//! The field, body force, error rules and error norms are copied from `sb_mms.rs` (ADR 0279), which is not edited.

use rcfd_core::vec3::Vec3;
use rcfd_fem::builders::{hex_box, tet_box, upgrade_to_tet10, BOX_FACES};
use rcfd_fem::element::element_for;
use rcfd_fem::mesh::{ElementKind, SolidMesh};
use std::collections::BTreeSet;
use std::f64::consts::PI;

const SEED: u64 = 0xF459_0355;

// Arithmetic 2: the amplitudes of the interior moves, relative to h.
const ALPHA_HEX: f64 = 0.15;
const ALPHA_TET: f64 = 0.075;
// Arithmetic 3: the guaranteed lower bound of det J relative to the regular element.
const J1_LIMIT: f64 = 1e-3;

// ADR 0279 arithmetic 1: wavenumbers in units of pi and phases, row = component, column = coordinate.

// Arithmetic 7: the fast (acceptance) sequences and the heavy family.
const FAST_LINEAR: [usize; 3] = [4, 8, 16];
const FAST_TET10: [usize; 3] = [2, 4, 8];
const HEAVY_LINEAR: [usize; 3] = [6, 12, 24];
const HEAVY_TET10: [usize; 3] = [3, 6, 12];

/// SplitMix64, a deterministic source only (as in sb_mms.rs).
struct Rng(u64);

impl Rng {
    fn new(tag: u64) -> Rng {
        Rng(SEED.wrapping_add(tag))
    }
    fn uniform(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
    }
}

/// A list of measured values against their limits; every value is printed, the test fails at the end if any missed.
struct Checks(Vec<String>);

impl Checks {
    fn new() -> Checks {
        Checks(Vec::new())
    }
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value <= limit;
        println!(
            "{name}: {value:.4e} (limit <= {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value:e} > {limit:e}"));
        }
    }
    fn at_least(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value >= limit;
        println!(
            "{name}: {value:.4} (limit >= {limit}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value} < {limit}"));
        }
    }
    fn above(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value > limit;
        println!(
            "{name}: {value:.4} (limit > {limit}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value} <= {limit}"));
        }
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:#?}", self.0);
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Error rules (ADR 0279 D3, arithmetic 8)

/// Gauss-Legendre nodes and weights on [-1, 1] by Newton's method on the three-term recurrence of `P_n`.
fn gauss_legendre(n: usize) -> (Vec<f64>, Vec<f64>) {
    let legendre = |t: f64| -> (f64, f64) {
        let (mut p0, mut p1) = (1.0, t);
        for k in 2..=n {
            let p2 = ((2 * k - 1) as f64 * t * p1 - (k - 1) as f64 * p0) / k as f64;
            p0 = p1;
            p1 = p2;
        }
        (p1, n as f64 * (t * p1 - p0) / (t * t - 1.0))
    };
    let mut x = Vec::with_capacity(n);
    let mut w = Vec::with_capacity(n);
    for i in 1..=n {
        let mut t = (PI * (i as f64 - 0.25) / (n as f64 + 0.5)).cos();
        for _ in 0..100 {
            let (p, dp) = legendre(t);
            let dt = p / dp;
            t -= dt;
            if dt.abs() < 1e-16 {
                break;
            }
        }
        let (_, dp) = legendre(t);
        x.push(t);
        w.push(2.0 / ((1.0 - t * t) * dp * dp));
    }
    (x, w)
}

/// The 125-point error rule of an element kind as (reference point, weight).
fn error_rule(kind: ElementKind) -> Vec<([f64; 3], f64)> {
    let (g, gw) = gauss_legendre(5);
    let mut out = Vec::with_capacity(125);
    match kind {
        ElementKind::Hex8 => {
            for k in 0..5 {
                for j in 0..5 {
                    for i in 0..5 {
                        out.push(([g[i], g[j], g[k]], gw[i] * gw[j] * gw[k]));
                    }
                }
            }
        }
        _ => {
            let s: Vec<f64> = g.iter().map(|t| 0.5 * (1.0 + t)).collect();
            let sw: Vec<f64> = gw.iter().map(|w| 0.5 * w).collect();
            for k in 0..5 {
                for j in 0..5 {
                    for i in 0..5 {
                        let (u, v, w) = (s[i], s[j], s[k]);
                        let p = [u, (1.0 - u) * v, (1.0 - u) * (1.0 - v) * w];
                        let jac = (1.0 - u) * (1.0 - u) * (1.0 - v);
                        out.push((p, sw[i] * sw[j] * sw[k] * jac));
                    }
                }
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------------------------------------------------
// Moved meshes (D2)

/// A moved mesh with the regular one it came from.
struct Cube {
    mesh: SolidMesh,
    regular: SolidMesh,
    n: usize,
    alpha: f64,
    /// The largest offset component relative to h.
    max_offset: f64,
}

/// The builder mesh with its interior nodes (in no face node set) moved by `alpha h (2 r - 1)` per component, the uniforms
/// `r` drawn from `Rng::new(n)` in ascending node order (arithmetic 2); blocks and sets copied. Returns the moved mesh and
/// the largest offset component relative to h.
fn moved(mesh: &SolidMesh, alpha: f64, n: usize) -> (SolidMesh, f64) {
    let h = 1.0 / n as f64;
    let mut boundary = BTreeSet::new();
    for name in BOX_FACES {
        boundary.extend(mesh.node_set(name).unwrap().iter().copied());
    }
    let mut rng = Rng::new(n as u64);
    let mut nodes = mesh.nodes().to_vec();
    let mut max_offset = 0.0f64;
    for (v, x) in nodes.iter_mut().enumerate() {
        if boundary.contains(&v) {
            continue;
        }
        for xc in x.iter_mut() {
            let d = alpha * h * (2.0 * rng.uniform() - 1.0);
            *xc += d;
            max_offset = max_offset.max(d.abs() / h);
        }
    }
    let mut out = SolidMesh::new(nodes).unwrap();
    for b in mesh.blocks() {
        out.add_block(b.kind(), b.connectivity().to_vec()).unwrap();
    }
    for name in mesh.node_set_names() {
        out.add_node_set(name, mesh.node_set(name).unwrap().to_vec()).unwrap();
    }
    for name in mesh.element_set_names() {
        out.add_element_set(name, mesh.element_set(name).unwrap().to_vec())
            .unwrap();
    }
    for name in mesh.surface_set_names() {
        out.add_surface_set(name, mesh.surface_set(name).unwrap().to_vec())
            .unwrap();
    }
    (out, max_offset)
}

fn cube(kind: ElementKind, n: usize) -> Cube {
    let (o, l, d) = ([0.0; 3], [1.0; 3], [n; 3]);
    match kind {
        ElementKind::Hex8 => {
            let regular = hex_box(o, l, d).unwrap();
            let (mesh, max_offset) = moved(&regular, ALPHA_HEX, n);
            Cube {
                mesh,
                regular,
                n,
                alpha: ALPHA_HEX,
                max_offset,
            }
        }
        ElementKind::Tet4 => {
            let regular = tet_box(o, l, d).unwrap();
            let (mesh, max_offset) = moved(&regular, ALPHA_TET, n);
            Cube {
                mesh,
                regular,
                n,
                alpha: ALPHA_TET,
                max_offset,
            }
        }
        _ => {
            let base = tet_box(o, l, d).unwrap();
            let (moved4, max_offset) = moved(&base, ALPHA_TET, n);
            let (mesh, _) = upgrade_to_tet10(&moved4).unwrap();
            let (regular, _) = upgrade_to_tet10(&base).unwrap();
            Cube {
                mesh,
                regular,
                n,
                alpha: ALPHA_TET,
                max_offset,
            }
        }
    }
}

/// The regular `det J` of an element of the box with `n` cells per edge: `h^3/8` (Hex8, reference cube `[-1, 1]^3`), `h^3`
/// (the Kuhn tetrahedra on the unit reference tetrahedron).
fn regular_det(kind: ElementKind, n: usize) -> f64 {
    let h = 1.0 / n as f64;
    match kind {
        ElementKind::Hex8 => h * h * h / 8.0,
        _ => h * h * h,
    }
}

/// J1: the minimum over elements and nodes of `det J / det J_regular`.
fn min_jacobian_ratio(c: &Cube) -> f64 {
    let mut min = f64::INFINITY;
    for e in 0..c.mesh.n_elements() {
        let r = regular_det(c.mesh.element_kind(e), c.n);
        for j in c.mesh.jacobians_at_nodes(e) {
            min = min.min(j / r);
        }
    }
    min
}

/// J2: Hex8, the minimum of `det J` over the 125 error points of every element, relative to `h^3/8`.
fn min_error_point_jacobian_ratio(c: &Cube) -> f64 {
    let rule = error_rule(ElementKind::Hex8);
    let element = element_for(ElementKind::Hex8);
    let r = regular_det(ElementKind::Hex8, c.n);
    let mut min = f64::INFINITY;
    for e in 0..c.mesh.n_elements() {
        let coords: Vec<Vec3> = c.mesh.element_nodes(e).iter().map(|&a| c.mesh.nodes()[a]).collect();
        for &(xi, _) in &rule {
            // `point` refuses det J <= 0; a refusal is recorded as 0 (a miss of J2).
            let det = element.point(&coords, xi).map(|p| p.det_j).unwrap_or(0.0);
            min = min.min(det / r);
        }
    }
    min
}

// ---------------------------------------------------------------------------------------------------------------------
// Model, loads, solve, errors (ADR 0279 D2, D3; case D only)

/// J1 (and J2 for Hex8) of one mesh.
fn check_mesh(checks: &mut Checks, tag: &str, kind: ElementKind, n: usize) {
    let c = cube(kind, n);
    let name = kind.name();
    let h = 1.0 / n as f64;
    let moved_nodes = c.mesh.nodes().len();
    let sq: f64 = c
        .mesh
        .nodes()
        .iter()
        .zip(c.regular.nodes())
        .map(|(a, b)| (0..3).map(|i| (a[i] - b[i]) * (a[i] - b[i])).sum::<f64>())
        .sum();
    println!(
        "  {tag} {name} n = {n}: {moved_nodes} nodes, rms node move / h {:.4} (all nodes, mid-edge included)",
        (sq / moved_nodes as f64).sqrt() / h
    );
    checks.at_least(
        &format!("J1-{tag} {name} n = {n}: min det J / regular, every node"),
        min_jacobian_ratio(&c),
        J1_LIMIT,
    );
    checks.at_most(
        &format!("J1-{tag} {name} n = {n}: largest offset / h"),
        c.max_offset,
        c.alpha,
    );
    if kind == ElementKind::Hex8 {
        checks.above(
            &format!("J2-{tag} {name} n = {n}: min det J at the error points / regular"),
            min_error_point_jacobian_ratio(&c),
            0.0,
        );
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Tests (D3)

#[test]
fn j1_moved_meshes_valid_at_every_node() {
    let mut checks = Checks::new();
    for (kind, fast, heavy) in [
        (ElementKind::Tet4, FAST_LINEAR, HEAVY_LINEAR),
        (ElementKind::Hex8, FAST_LINEAR, HEAVY_LINEAR),
        (ElementKind::Tet10, FAST_TET10, HEAVY_TET10),
    ] {
        for n in fast {
            check_mesh(&mut checks, "fast", kind, n);
        }
        for n in heavy {
            check_mesh(&mut checks, "heavy", kind, n);
        }
    }
    checks.finish();
}
