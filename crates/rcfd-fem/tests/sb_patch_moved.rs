//! F-461 (ADR 0358): the constant-strain patch test of Hex8 on a box whose interior nodes are moved by the seed
//! 0xF461_0358. Checks V1, V2, P1, P2 and N1 of the registration. The one-point stiffness rule (check M1) is a library
//! mutation run on a scratch copy; this file only measures and prints.
//!
//! The node-moving code, the field type, the error rule and the error norms are copied from `sb_mms_distorted.rs`
//! (ADR 0355), which is not edited.

use rcfd_fem::builders::{hex_box, BOX_FACES};
use rcfd_fem::mesh::SolidMesh;
use std::collections::BTreeSet;

const SEED: u64 = 0xF461_0358;

// D2: the registered configurations.
const NS: [usize; 3] = [3, 4, 6];
const ALPHAS: [f64; 2] = [0.15, 0.05];
const DRAWS: [u64; 3] = [0, 1, 2];

// Limits (checks table of the registration).
const MOVE_FRACTION: f64 = 0.3;

/// SplitMix64, a deterministic source only (as in sb_mms_distorted.rs).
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
            "{name}: {value:.4e} (limit >= {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value:e} < {limit:e}"));
        }
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:#?}", self.0);
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Moved meshes (D2)

/// A moved box with the regular one it came from.
struct Cube {
    mesh: SolidMesh,
    regular: SolidMesh,
    n: usize,
    alpha: f64,
    /// The largest offset component relative to h.
    max_offset: f64,
    /// The rms of the offset components of the interior nodes relative to h.
    rms_offset: f64,
}

/// The builder mesh with its interior nodes (in no face node set) moved by `alpha h (2 r - 1)` per component, the uniforms
/// `r` drawn from `Rng::new(tag)` in ascending node order; blocks and sets copied. Returns the moved mesh, the largest offset
/// component relative to h and the rms of the offset components of the moved nodes relative to h.
fn moved(mesh: &SolidMesh, alpha: f64, n: usize, tag: u64) -> (SolidMesh, f64, f64) {
    let h = 1.0 / n as f64;
    let mut boundary = BTreeSet::new();
    for name in BOX_FACES {
        boundary.extend(mesh.node_set(name).unwrap().iter().copied());
    }
    let mut rng = Rng::new(tag);
    let mut nodes = mesh.nodes().to_vec();
    let mut max_offset = 0.0f64;
    let (mut sq, mut count) = (0.0f64, 0usize);
    for (v, x) in nodes.iter_mut().enumerate() {
        if boundary.contains(&v) {
            continue;
        }
        for xc in x.iter_mut() {
            let d = alpha * h * (2.0 * rng.uniform() - 1.0);
            *xc += d;
            max_offset = max_offset.max(d.abs() / h);
            sq += (d / h) * (d / h);
            count += 1;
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
    (out, max_offset, (sq / count as f64).sqrt())
}

fn cube(n: usize, alpha: f64, draw: u64) -> Cube {
    let regular = hex_box([0.0; 3], [1.0; 3], [n; 3]).unwrap();
    let (mesh, max_offset, rms_offset) = moved(&regular, alpha, n, 1000 * draw + n as u64);
    Cube {
        mesh,
        regular,
        n,
        alpha,
        max_offset,
        rms_offset,
    }
}

/// V1: the minimum over elements and nodes of `det J / (h^3/8)`.
fn min_jacobian_ratio(c: &Cube) -> f64 {
    let regular_det = (1.0 / c.n as f64).powi(3) / 8.0;
    let mut min = f64::INFINITY;
    for e in 0..c.mesh.n_elements() {
        for j in c.mesh.jacobians_at_nodes(e) {
            min = min.min(j / regular_det);
        }
    }
    min
}

// ---------------------------------------------------------------------------------------------------------------------
// Model, solve, errors

/// The 18 registered meshes as (cells per edge, amplitude, draw).
fn configs() -> Vec<(usize, f64, u64)> {
    let mut out = Vec::new();
    for &draw in &DRAWS {
        for &alpha in &ALPHAS {
            for &n in &NS {
                out.push((n, alpha, draw));
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------------------------------------------------
// Tests (D3)

#[test]
fn v1_moved_boxes_valid_and_really_moved() {
    let mut checks = Checks::new();
    for (n, alpha, draw) in configs() {
        let c = cube(n, alpha, draw);
        let tag = format!("n = {n} alpha = {alpha} draw {draw}");
        let bound = (1.0 - 6.0 * alpha).powi(3);
        checks.at_least(
            &format!("V1 {tag}: min det J / regular, every node"),
            min_jacobian_ratio(&c),
            bound,
        );
        checks.at_most(&format!("V1 {tag}: largest offset / h"), c.max_offset, c.alpha);
        checks.at_least(
            &format!("V2 {tag}: rms interior offset component / h"),
            c.rms_offset,
            MOVE_FRACTION * alpha,
        );
        assert_eq!(c.mesh.nodes().len(), c.regular.nodes().len());
    }
    checks.finish();
}
