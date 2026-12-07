//! Six- and fifteen-node wedges (Wedge6, Wedge15): shape functions, the collapsed product rules, faces, stiffness and
//! mass through the [`Element`] trait, and the quadratic upgrade of a mesh of Wedge6. Registered; derived there from
//! first principles, no published source used.
//!
//! Reference wedge (D1): `(xi, eta)` in the triangle `xi, eta >= 0`, `xi + eta <= 1`, `zeta` in `[-1, 1]`; area coordinates
//! `L1 = 1 - xi - eta`, `L2 = xi`, `L3 = eta`. Nodes 0, 1, 2 are the corners `(0,0)`, `(1,0)`, `(0,1)` at `zeta = -1`, nodes
//! 3, 4, 5 the same at `zeta = 1`. Wedge15 adds the mid-edge node `6 + k` on edge `k` of (0,1), (1,2), (2,0), (3,4), (4,5),
//! (5,3), (0,3), (1,4), (2,5). Faces, outward: the triangles (0,2,1) and (3,4,5), then the quadrilaterals (0,1,4,3),
//! (1,2,5,4), (2,0,3,5), with the mid-edge nodes of their edges after the corners for Wedge15 (the face orders of Tet10 and
//! Hex20, so the face functions of [`crate::loads`] apply).
//!
//! Functions (D2, D3), with `i` the triangle corner (column) of node `a` and `zeta_a = -1` or `1`:
//! Wedge6 `L_i (1 + zeta_a zeta) / 2`; Wedge15 corners `L_i (1 + zeta_a zeta)(2 L_i - 1) / 2 - L_i (1 - zeta^2) / 2`, the
//! triangle mid-edge node of edge `(i, j)` `2 L_i L_j (1 + zeta_a zeta)`, the vertical mid-edge node of column `i`
//! `L_i (1 - zeta^2)`. Rules (D4): [`crate::quadrature::wedge_2`] for Wedge6, [`crate::quadrature::wedge_3`] for Wedge15,
//! for the stiffness and the mass.

use crate::builders::MidEdgeNode;
use crate::element::{Element, ElementMatrix};
use crate::error::invalid;
use crate::error::OrBroken;
use crate::error::{FemError, Result};
use crate::mesh::{ElementKind, SolidMesh};
use crate::quadrature::{self, QuadratureRule};
use rcfd_core::vec3::Vec3;
use std::collections::{BTreeSet, HashMap};

/// The linear wedge, integrated with the 8-point rule.
#[derive(Debug, Clone, Copy, Default)]
pub struct Wedge6;

/// The quadratic wedge, integrated with the 27-point rule.
#[derive(Debug, Clone, Copy, Default)]
pub struct Wedge15;

static WEDGE6: Wedge6 = Wedge6;
static WEDGE15: Wedge15 = Wedge15;

/// The element of Wedge6.
pub fn element6() -> &'static dyn Element {
    &WEDGE6
}

/// The element of Wedge15.
pub fn element15() -> &'static dyn Element {
    &WEDGE15
}

const REF: [[f64; 3]; 15] = [
    [0.0, 0.0, -1.0],
    [1.0, 0.0, -1.0],
    [0.0, 1.0, -1.0],
    [0.0, 0.0, 1.0],
    [1.0, 0.0, 1.0],
    [0.0, 1.0, 1.0],
    [0.5, 0.0, -1.0],
    [0.5, 0.5, -1.0],
    [0.0, 0.5, -1.0],
    [0.5, 0.0, 1.0],
    [0.5, 0.5, 1.0],
    [0.0, 0.5, 1.0],
    [0.0, 0.0, 0.0],
    [1.0, 0.0, 0.0],
    [0.0, 1.0, 0.0],
];

/// The edges between corner nodes; edge `k` carries the mid-edge node `6 + k` of a Wedge15.
pub const EDGES: [[usize; 2]; 9] = [[0, 1], [1, 2], [2, 0], [3, 4], [4, 5], [5, 3], [0, 3], [1, 4], [2, 5]];

const FACES6: [&[usize]; 5] = [&[0, 2, 1], &[3, 4, 5], &[0, 1, 4, 3], &[1, 2, 5, 4], &[2, 0, 3, 5]];
const FACES15: [&[usize]; 5] = [
    &[0, 2, 1, 8, 7, 6],
    &[3, 4, 5, 9, 10, 11],
    &[0, 1, 4, 3, 6, 13, 9, 12],
    &[1, 2, 5, 4, 7, 14, 10, 13],
    &[2, 0, 3, 5, 8, 12, 11, 14],
];

// The triangle edges of the mid-edge nodes 6 to 11 as (column i, column j, zeta_a).
const TRI_MIDS: [(usize, usize, f64); 6] = [
    (0, 1, -1.0),
    (1, 2, -1.0),
    (2, 0, -1.0),
    (0, 1, 1.0),
    (1, 2, 1.0),
    (2, 0, 1.0),
];

/// Reference coordinates of the Wedge6 nodes.
pub fn reference_nodes6() -> &'static [[f64; 3]] {
    &REF[..6]
}

/// Reference coordinates of the Wedge15 nodes.
pub fn reference_nodes15() -> &'static [[f64; 3]] {
    &REF
}

/// The local faces of Wedge6: the two triangles, then the three quadrilaterals, counter-clockwise from outside.
pub fn faces6() -> &'static [&'static [usize]] {
    &FACES6
}

/// The local faces of Wedge15: the faces of Wedge6 with the mid-edge nodes of the face edges after the corners.
pub fn faces15() -> &'static [&'static [usize]] {
    &FACES15
}

fn area(xi: [f64; 3]) -> [f64; 3] {
    [1.0 - xi[0] - xi[1], xi[0], xi[1]]
}

// dL_i / d(xi, eta)
const DL: [[f64; 2]; 3] = [[-1.0, -1.0], [1.0, 0.0], [0.0, 1.0]];

fn corner_zeta(a: usize) -> f64 {
    if a < 3 {
        -1.0
    } else {
        1.0
    }
}

/// Wedge6 shape functions at `xi` (D2).
pub fn shape_functions6(xi: [f64; 3]) -> Vec<f64> {
    let l = area(xi);
    (0..6)
        .map(|a| l[a % 3] * (1.0 + corner_zeta(a) * xi[2]) / 2.0)
        .collect()
}

/// Wedge6 shape function derivatives with respect to `(xi, eta, zeta)` (D2).
pub fn shape_gradients6(xi: [f64; 3]) -> Vec<[f64; 3]> {
    let l = area(xi);
    (0..6)
        .map(|a| {
            let (i, za) = (a % 3, corner_zeta(a));
            let f = (1.0 + za * xi[2]) / 2.0;
            [DL[i][0] * f, DL[i][1] * f, l[i] * za / 2.0]
        })
        .collect()
}

/// Wedge15 shape functions at `xi` (D3).
pub fn shape_functions15(xi: [f64; 3]) -> Vec<f64> {
    let l = area(xi);
    let z = xi[2];
    let b = 1.0 - z * z;
    let mut n = Vec::with_capacity(15);
    for a in 0..6 {
        let (i, za) = (a % 3, corner_zeta(a));
        n.push(l[i] * (1.0 + za * z) * (2.0 * l[i] - 1.0) / 2.0 - l[i] * b / 2.0);
    }
    for (i, j, za) in TRI_MIDS {
        n.push(2.0 * l[i] * l[j] * (1.0 + za * z));
    }
    for li in l {
        n.push(li * b);
    }
    n
}

/// Wedge15 shape function derivatives with respect to `(xi, eta, zeta)` (D3).
pub fn shape_gradients15(xi: [f64; 3]) -> Vec<[f64; 3]> {
    let l = area(xi);
    let z = xi[2];
    let b = 1.0 - z * z;
    let mut g = Vec::with_capacity(15);
    for a in 0..6 {
        let (i, za) = (a % 3, corner_zeta(a));
        // d/dL [L (1 + za z)(2 L - 1) / 2 - L b / 2] = (1 + za z)(4 L - 1) / 2 - b / 2
        let s = (1.0 + za * z) * (4.0 * l[i] - 1.0) / 2.0 - b / 2.0;
        g.push([
            DL[i][0] * s,
            DL[i][1] * s,
            l[i] * za * (2.0 * l[i] - 1.0) / 2.0 + l[i] * z,
        ]);
    }
    for (i, j, za) in TRI_MIDS {
        let f = 1.0 + za * z;
        g.push([
            2.0 * (DL[i][0] * l[j] + l[i] * DL[j][0]) * f,
            2.0 * (DL[i][1] * l[j] + l[i] * DL[j][1]) * f,
            2.0 * l[i] * l[j] * za,
        ]);
    }
    for i in 0..3 {
        g.push([DL[i][0] * b, DL[i][1] * b, -2.0 * l[i] * z]);
    }
    g
}

/// The volume of a wedge, `sum_q w_q det J(xi_q)` over the element's rule (`kind` Wedge6 or Wedge15; NaN for another kind).
pub fn volume(kind: ElementKind, jacobian_at: &dyn Fn([f64; 3]) -> f64) -> f64 {
    let rule = match kind {
        ElementKind::Wedge6 => quadrature::wedge_2(),
        ElementKind::Wedge15 => quadrature::wedge_3(),
        ElementKind::Tet4
        | ElementKind::Hex8
        | ElementKind::Tet10
        | ElementKind::Hex20
        | ElementKind::Beam2
        | ElementKind::Shell4
        | ElementKind::Shell3 => return f64::NAN,
    };
    rule.points()
        .iter()
        .zip(rule.weights())
        .map(|(&xi, &w)| w * jacobian_at(xi))
        .sum()
}

impl Element for Wedge6 {
    fn kind(&self) -> ElementKind {
        ElementKind::Wedge6
    }
    fn shape_functions(&self, xi: [f64; 3]) -> Vec<f64> {
        shape_functions6(xi)
    }
    fn shape_derivatives(&self, xi: [f64; 3]) -> Vec<[f64; 3]> {
        shape_gradients6(xi)
    }
    fn stiffness_rule(&self) -> &'static QuadratureRule {
        quadrature::wedge_2()
    }
    fn mass_rule(&self) -> &'static QuadratureRule {
        quadrature::wedge_2()
    }
    fn geometric_stiffness(&self, coords: &[Vec3], stress: &[[f64; 6]]) -> Result<ElementMatrix> {
        crate::geometric::element_geometric_stiffness(self, coords, stress)
    }
}

impl Element for Wedge15 {
    fn kind(&self) -> ElementKind {
        ElementKind::Wedge15
    }
    fn shape_functions(&self, xi: [f64; 3]) -> Vec<f64> {
        shape_functions15(xi)
    }
    fn shape_derivatives(&self, xi: [f64; 3]) -> Vec<[f64; 3]> {
        shape_gradients15(xi)
    }
    fn stiffness_rule(&self) -> &'static QuadratureRule {
        quadrature::wedge_3()
    }
    fn mass_rule(&self) -> &'static QuadratureRule {
        quadrature::wedge_3()
    }
    fn geometric_stiffness(&self, coords: &[Vec3], stress: &[[f64; 6]]) -> Result<ElementMatrix> {
        crate::geometric::element_geometric_stiffness(self, coords, stress)
    }
}

/// Upgrades a mesh of Wedge6 to Wedge15 with one new node per edge at `0.5 (p_a + p_b)` (as
/// [`crate::hex20::upgrade_to_hex20`] does for Hex8).
pub fn upgrade_to_wedge15(mesh: &SolidMesh) -> Result<(SolidMesh, Vec<MidEdgeNode>)> {
    upgrade_to_wedge15_mapped(mesh, |x| x)
}

/// Upgrades a mesh of Wedge6 to Wedge15: one new node per edge, numbered after the existing nodes in the order of first
/// appearance (element order, then local edge order of [`EDGES`]); every output node is `map(p)`. Elements keep their
/// numbers, element and surface sets their members; a node set gains the mid-edge node of each edge whose two ends it
/// contains. A block of another kind and a non-finite mapped node are refused.
pub fn upgrade_to_wedge15_mapped<F>(mesh: &SolidMesh, map: F) -> Result<(SolidMesh, Vec<MidEdgeNode>)>
where
    F: Fn(Vec3) -> Vec3,
{
    for (block, b) in mesh.blocks().iter().enumerate() {
        if b.kind() != ElementKind::Wedge6 {
            return Err(FemError::UnsupportedKind {
                block,
                kind: b.kind().name(),
                operation: "upgrade_to_wedge15",
            });
        }
    }
    let params = mesh.nodes();
    let mut nodes: Vec<Vec3> = params.iter().map(|&p| map(p)).collect();
    let mut edge_index: HashMap<(usize, usize), usize> = HashMap::new();
    let mut mids = Vec::new();
    let mut blocks = Vec::new();
    for b in mesh.blocks() {
        let mut conn15 = Vec::with_capacity(b.len() / 6 * 15);
        for w in b.connectivity().chunks(6) {
            conn15.extend_from_slice(w);
            for [la, lb] in EDGES {
                let (a, c) = (w[la], w[lb]);
                let key = (a.min(c), a.max(c));
                let node = *edge_index.entry(key).or_insert_with(|| {
                    let (pa, pc) = (params[key.0], params[key.1]);
                    nodes.push(map([
                        0.5 * (pa[0] + pc[0]),
                        0.5 * (pa[1] + pc[1]),
                        0.5 * (pa[2] + pc[2]),
                    ]));
                    mids.push(MidEdgeNode {
                        node: nodes.len() - 1,
                        ends: [key.0, key.1],
                    });
                    nodes.len() - 1
                });
                conn15.push(node);
            }
        }
        blocks.push(conn15);
    }
    for (i, p) in nodes.iter().enumerate() {
        if p.iter().any(|c| !c.is_finite()) {
            return Err(invalid(
                "mapped node",
                format!("node {i} maps to {p:?}, which is not finite"),
            ));
        }
    }
    let mut out = SolidMesh::new(nodes)?;
    for conn15 in blocks {
        out.add_block(ElementKind::Wedge15, conn15)?;
    }
    for name in mesh.node_set_names() {
        let set = mesh.node_set(name).or_broken("listed")?;
        let members: BTreeSet<usize> = set.iter().copied().collect();
        let mut v = set.to_vec();
        v.extend(
            mids.iter()
                .filter(|m| members.contains(&m.ends[0]) && members.contains(&m.ends[1]))
                .map(|m| m.node),
        );
        out.add_node_set(name, v)?;
    }
    for name in mesh.element_set_names() {
        out.add_element_set(name, mesh.element_set(name).or_broken("listed")?.to_vec())?;
    }
    for name in mesh.surface_set_names() {
        out.add_surface_set(name, mesh.surface_set(name).or_broken("listed")?.to_vec())?;
    }
    Ok((out, mids))
}
