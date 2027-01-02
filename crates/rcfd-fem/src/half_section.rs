//! Solids of revolution in a half section (F-1787, ADR 1843).
//!
//! A flat mesh of the half section (the radius along x, the axis along y or z) stands for the full body. It is turned about
//! the axis by a small angle into one layer of Hex8, Hex20, Wedge6 or Wedge15 elements ([`FlatMesh::turned`]). The nodes of
//! the section keep their numbers; each has a copy at the angle, a corner of a quadratic element one more at half of it. A
//! copy moves as its section node, turned by its angle, and a section node stays in the section
//! ([`HalfSection::constraints`]), so the layer has the unknowns of an axisymmetric problem. Forces, volumes and heats of
//! the layer times [`HalfSection::factor`] are those of the full turn.
//!
//! A mesh that came from here carries its [`HalfSection`] ([`SolidMesh::half_section`]). Where it does, the stress recovery
//! gives every tensor in the axes of the section, so that the component across it is the stress round the axis, and the
//! contact knows which direction of a face goes round the axis.

use crate::element::IntegrationPoint;
use crate::error::{FemError, Result};
use crate::mesh::{ElementKind, FaceRef, SolidMesh};
use crate::model::{Constraint, LinearTerm, SolidModel};
use rcfd_core::vec3::Vec3;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// The angle of the layer that a case file gets, degrees (ADR 1843 D1).
pub const LAYER_DEGREES: f64 = 0.1;

/// The radius that stands for the axis, in parts of the largest radius (ADR 1843 D2).
pub const AXIS_RADIUS: f64 = 1e-9;

/// The kind of a flat element; the corners come first, then the node of each edge (corner i to i + 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum FlatKind {
    /// Triangle of 3 nodes.
    Tri3,
    /// Quadrilateral of 4 nodes.
    Quad4,
    /// Triangle of 6 nodes.
    Tri6,
    /// Quadrilateral of 8 nodes.
    Quad8,
}

impl FlatKind {
    /// Number of nodes.
    pub fn nodes(self) -> usize {
        match self {
            FlatKind::Tri3 => 3,
            FlatKind::Quad4 => 4,
            FlatKind::Tri6 => 6,
            FlatKind::Quad8 => 8,
        }
    }

    /// Number of corners.
    pub fn corners(self) -> usize {
        match self {
            FlatKind::Tri3 | FlatKind::Tri6 => 3,
            FlatKind::Quad4 | FlatKind::Quad8 => 4,
        }
    }

    /// Whether the edges have a node of their own.
    pub fn quadratic(self) -> bool {
        self.nodes() > self.corners()
    }

    fn solid(self) -> ElementKind {
        match self {
            FlatKind::Tri3 => ElementKind::Wedge6,
            FlatKind::Quad4 => ElementKind::Hex8,
            FlatKind::Tri6 => ElementKind::Wedge15,
            FlatKind::Quad8 => ElementKind::Hex20,
        }
    }
}

/// A flat mesh with its sets. Elements are numbered across the blocks in block order.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FlatMesh {
    /// The nodes.
    pub nodes: Vec<Vec3>,
    /// The elements by kind, each with the node lists one after the other.
    pub blocks: Vec<(FlatKind, Vec<usize>)>,
    /// Elements by name.
    pub element_sets: BTreeMap<String, Vec<usize>>,
    /// Edges by name, each by its two corners.
    pub edge_sets: BTreeMap<String, Vec<[usize; 2]>>,
    /// Nodes by name.
    pub node_sets: BTreeMap<String, Vec<usize>>,
}

/// What a layer knows of the section that it stands for.
#[derive(Debug, Clone, PartialEq)]
pub struct HalfSection {
    axis: usize,
    angle: f64,
    factor: f64,
    nodes: usize,
    /// Per node of the layer the node of the section that it copies (itself below `nodes`), and the angle between them.
    source: Vec<(usize, f64)>,
    on_axis: Vec<usize>,
    points: Vec<Vec3>,
    flat: Vec<(FlatKind, Vec<usize>)>,
}

/// Adds to `model` the constraints that make its layer a body of revolution ([`HalfSection::constraints`]), after its
/// prescribed displacements and before its ties. Nothing for a model of any other mesh.
pub fn hold_in_section(model: &mut SolidModel) {
    if let Some(rows) = model.mesh().half_section().map(HalfSection::constraints) {
        model.add_made_constraints(rows);
    }
}

fn refused(reason: String) -> FemError {
    FemError::InvalidValue {
        key: "half_section",
        reason,
    }
}

impl FlatMesh {
    /// The meshes side by side; every set of a part is renamed `part.set`, and no node is merged.
    pub fn assembled(parts: &[(&str, FlatMesh)]) -> FlatMesh {
        let mut out = FlatMesh::default();
        let mut elements = 0;
        for (part, m) in parts {
            let first = out.nodes.len();
            let named = |set: &String| format!("{part}.{set}");
            out.nodes.extend_from_slice(&m.nodes);
            for (kind, list) in &m.blocks {
                out.blocks.push((*kind, list.iter().map(|n| n + first).collect()));
            }
            for (set, list) in &m.element_sets {
                out.element_sets
                    .insert(named(set), list.iter().map(|e| e + elements).collect());
            }
            for (set, list) in &m.edge_sets {
                out.edge_sets
                    .insert(named(set), list.iter().map(|e| e.map(|n| n + first)).collect());
            }
            for (set, list) in &m.node_sets {
                out.node_sets
                    .insert(named(set), list.iter().map(|n| n + first).collect());
            }
            elements += m.n_elements();
        }
        out
    }

    /// Number of elements.
    pub fn n_elements(&self) -> usize {
        self.blocks.iter().map(|(k, list)| list.len() / k.nodes()).sum()
    }

    /// The layer of `degrees` about the axis `axis` (1 for y, 2 for z), with its [`HalfSection`].
    ///
    /// Refused: a node off the plane of x and the axis or at a negative radius, a node that no element has, linear and
    /// quadratic elements that share a node, and an element without area. An edge set of edges that one element has becomes a
    /// surface set of that name; one with an edge between two elements, or with edges on the axis alone, does not.
    pub fn turned(&self, axis: usize, degrees: f64) -> Result<SolidMesh> {
        if !(axis == 1 || axis == 2) {
            return Err(refused(format!("the axis {axis} is not y (1) or z (2)")));
        }
        if !(degrees > 0.0 && degrees <= 10.0) {
            return Err(refused(format!(
                "the angle {degrees} must be above 0 and at most 10 degrees"
            )));
        }
        let third = 3 - axis;
        if let Some(n) = self.nodes.iter().position(|p| p.iter().any(|c| !c.is_finite())) {
            return Err(FemError::NonFiniteNode { node: n });
        }
        let size = self.nodes.iter().flatten().fold(0.0f64, |a, c| a.max(c.abs()));
        let radius = self.nodes.iter().fold(0.0f64, |a, p| a.max(p[0]));
        let name = ["x", "y", "z"];
        for (n, p) in self.nodes.iter().enumerate() {
            if p[third].abs() > AXIS_RADIUS * size {
                return Err(refused(format!(
                    "node {n} at {p:?} is not in the section: {} must be 0 with the axis along {}",
                    name[third], name[axis]
                )));
            }
            if p[0] < -AXIS_RADIUS * radius {
                return Err(refused(format!(
                    "node {n} at {p:?} has a negative radius: x is the distance from the axis"
                )));
            }
        }
        // +1: a counter-clockwise element in the plane (x, y) turns towards +z, one in (x, z) towards -y
        let sense = if axis == 1 { 1.0 } else { -1.0 };
        let angle = degrees.to_radians();
        let n = self.nodes.len();
        let mut nodes = self.nodes.clone();
        let mut on_axis = Vec::new();
        for (i, p) in nodes.iter_mut().enumerate() {
            p[third] = 0.0;
            if p[0] <= AXIS_RADIUS * radius {
                p[0] = AXIS_RADIUS * radius;
                on_axis.push(i);
            }
        }
        let place = |p: Vec3, t: f64| {
            let mut q = p;
            q[0] = p[0] * t.cos();
            q[third] = sense * p[0] * t.sin();
            q
        };
        for i in 0..n {
            nodes.push(place(nodes[i], angle));
        }
        let mut source: Vec<(usize, f64)> = (0..n).map(|i| (i, 0.0)).collect();
        source.extend((0..n).map(|i| (i, angle)));

        let mut order: Vec<Option<bool>> = vec![None; n];
        let mut middle: BTreeMap<usize, usize> = BTreeMap::new();
        let mut blocks = Vec::new();
        let mut flat = Vec::new();
        let mut first = 0;
        for (kind, list) in &self.blocks {
            let (k, c) = (kind.nodes(), kind.corners());
            if list.len() % k != 0 {
                return Err(refused(format!("a block of {kind:?} has {} nodes", list.len())));
            }
            let mut turned = Vec::with_capacity(list.len());
            let mut solid = Vec::with_capacity(list.len() * kind.solid().nodes_per_element() / k);
            for (e, own) in list.chunks(k).enumerate() {
                if let Some(&bad) = own.iter().find(|&&i| i >= n) {
                    return Err(FemError::NodeOutOfRange {
                        element: first + e,
                        node: bad,
                        n_nodes: n,
                    });
                }
                for &i in own {
                    if order[i]
                        .replace(kind.quadratic())
                        .is_some_and(|q| q != kind.quadratic())
                    {
                        return Err(refused(format!(
                            "node {i} joins a linear and a quadratic element: one body has elements of one order"
                        )));
                    }
                }
                let at = |i: usize| (self.nodes[own[i % c]][0], self.nodes[own[i % c]][axis]);
                let area: f64 = (0..c).map(|i| at(i).0 * at(i + 1).1 - at(i + 1).0 * at(i).1).sum();
                let mut own = own.to_vec();
                if area < 0.0 {
                    own[1..c].reverse();
                    own[c..].reverse();
                }
                let (corners, edges) = own.split_at(c);
                solid.extend_from_slice(corners);
                solid.extend(corners.iter().map(|i| i + n));
                if kind.quadratic() {
                    solid.extend_from_slice(edges);
                    solid.extend(edges.iter().map(|i| i + n));
                    for &i in corners {
                        solid.push(*middle.entry(i).or_insert_with(|| {
                            nodes.push(place(nodes[i], angle / 2.0));
                            source.push((i, angle / 2.0));
                            nodes.len() - 1
                        }));
                    }
                }
                turned.extend(own);
            }
            first += list.len() / k;
            blocks.push((kind.solid(), solid));
            flat.push((*kind, turned));
        }
        if let Some(i) = order.iter().position(Option::is_none) {
            return Err(refused(format!(
                "node {i} at {:?} belongs to no element",
                self.nodes[i]
            )));
        }

        // The volume of the layer over that of the full turn, exact for elements with straight sides (ADR 1843 D2).
        let swept = if flat.iter().any(|(k, _)| k.quadratic()) {
            (8.0 * (angle / 2.0).sin() - angle.sin()) / 3.0
        } else {
            angle.sin()
        };
        let mut mesh = SolidMesh::new(nodes)?;
        for (kind, list) in blocks {
            mesh.add_block(kind, list)?;
        }
        for (set, list) in &self.element_sets {
            mesh.add_element_set(set, list.clone())?;
        }
        for (set, list) in &self.node_sets {
            mesh.add_node_set(set, list.clone())?;
        }
        let mut owners: BTreeMap<[usize; 2], Vec<usize>> = BTreeMap::new();
        let mut e = 0;
        for (kind, list) in &flat {
            for own in list.chunks(kind.nodes()) {
                for i in 0..kind.corners() {
                    let (a, b) = (own[i], own[(i + 1) % kind.corners()]);
                    owners.entry([a.min(b), a.max(b)]).or_default().push(e);
                }
                e += 1;
            }
        }
        let axis_nodes: BTreeSet<usize> = on_axis.iter().copied().collect();
        for (set, edges) in &self.edge_sets {
            let mut faces = Vec::new();
            let mut inner = false;
            for &[a, b] in edges {
                let Some(of) = owners.get(&[a.min(b), a.max(b)]) else {
                    return Err(refused(format!(
                        "the edge of nodes {a} and {b} in '{set}' is of no element"
                    )));
                };
                inner |= of.len() > 1;
                if axis_nodes.contains(&a) && axis_nodes.contains(&b) {
                    continue;
                }
                let own = mesh.element_nodes(of[0]);
                let holds = |face: &[usize]| [a, b, a + n, b + n].iter().all(|v| face.iter().any(|&l| own[l] == *v));
                let face = mesh.element_kind(of[0]).faces().iter().position(|f| holds(f));
                faces.extend(face.map(|face| FaceRef { element: of[0], face }));
            }
            faces.sort_unstable();
            faces.dedup();
            if !inner && !faces.is_empty() {
                mesh.add_surface_set(set, faces)?;
            }
        }
        mesh.set_half_section(Arc::new(HalfSection {
            axis,
            angle,
            factor: std::f64::consts::TAU / swept,
            nodes: n,
            source,
            on_axis,
            points: self.nodes.clone(),
            flat,
        }));
        Ok(mesh)
    }
}

/// For each entry of a contactor, the points of its faces and their shares in its gap.
type Lists = Vec<Vec<(usize, f64)>>;

impl HalfSection {
    /// The axis: 1 for y, 2 for z.
    pub fn axis(&self) -> usize {
        self.axis
    }

    /// The direction across the section, in which the stress round the axis acts: 2 for the axis y, 1 for z.
    pub fn across(&self) -> usize {
        3 - self.axis
    }

    /// The angle of the layer, radians.
    pub fn angle(&self) -> f64 {
        self.angle
    }

    /// What a force, a volume or a heat of the layer is multiplied with for the full turn.
    pub fn factor(&self) -> f64 {
        self.factor
    }

    /// Number of nodes of the section: nodes `0..nodes()` of the layer are those of the flat mesh, in its order.
    pub fn nodes(&self) -> usize {
        self.nodes
    }

    /// The nodes of the flat mesh as they were given: in the layer a node on the axis has a small radius.
    pub fn points(&self) -> &[Vec3] {
        &self.points
    }

    /// The flat elements in the order of the layer's, each counter-clockwise.
    pub fn flat(&self) -> &[(FlatKind, Vec<usize>)] {
        &self.flat
    }

    /// The place in the section of a point of the layer: the radius as x, and the height along the axis.
    pub fn place(&self, x: Vec3) -> Vec3 {
        let mut p = [x[0].hypot(x[self.across()]), 0.0, 0.0];
        p[self.axis] = x[self.axis];
        p
    }

    /// The fit of the volume change over a cell of metal that yields (ADR 1843 D10), of the shape functions' gradients at
    /// its points: what each gradient gains at each point, point by point and node by node. The fit is a constant over
    /// linear cells and triangles of 6 nodes, and a plane in the section over quadrilaterals of 8 nodes. Triangles of 3
    /// nodes lock with it too and are refused.
    pub(crate) fn volume_fit(&self, kind: ElementKind, points: &[IntegrationPoint]) -> Result<Vec<Vec3>> {
        let plane = match kind {
            ElementKind::Hex8 | ElementKind::Wedge15 => false,
            ElementKind::Hex20 => true,
            _ => {
                let reason =
                    "triangles of 3 nodes lock where metal flows: with metal that yields a half section takes \
                              triangles of 6 nodes or quadrilaterals";
                return Err(FemError::InvalidValue {
                    key: "half section",
                    reason: reason.into(),
                });
            }
        };
        let places: Vec<Vec3> = points.iter().map(|p| self.place(p.geometry.x)).collect();
        let total: f64 = points.iter().map(|p| p.weight).sum();
        // the functions of the fit, each at right angles to those before it over the cell
        let mut basis = vec![vec![1.0 / total.sqrt(); points.len()]];
        for c in [0, self.axis].into_iter().filter(|_| plane) {
            let mut f: Vec<f64> = places.iter().map(|p| p[c]).collect();
            for _ in 0..2 {
                for b in &basis {
                    let along: f64 = (points.iter().zip(&f).zip(b)).map(|((p, f), b)| p.weight * f * b).sum();
                    f.iter_mut().zip(b).for_each(|(f, b)| *f -= along * b);
                }
            }
            let length = points.iter().zip(&f).map(|(p, f)| p.weight * f * f).sum::<f64>().sqrt();
            f.iter_mut().for_each(|f| *f /= length);
            basis.push(f);
        }
        let nodes = kind.nodes_per_element();
        let mut out: Vec<Vec3> = points
            .iter()
            .flat_map(|p| p.geometry.grad.iter().map(|g| g.map(|v| -v)))
            .collect();
        for b in &basis {
            for a in 0..nodes {
                for c in 0..3 {
                    let along: f64 = (points.iter().zip(b))
                        .map(|(p, b)| p.weight * b * p.geometry.grad[a][c])
                        .sum();
                    (0..points.len()).for_each(|q| out[q * nodes + a][c] += along * b[q]);
                }
            }
        }
        Ok(out)
    }

    /// The node of the section that `node` of the layer copies; a node of the section is its own.
    pub fn source(&self, node: usize) -> usize {
        self.source[node].0
    }

    /// The points of a contactor in the layer with one entry for each ring, at its node of the section: the areas of the
    /// ring's nodes are added, and a weighted gap is the mean over them. The copies move with their node, so entries of
    /// their own would ask for the same gap twice, and how the force of the ring is split between them has no answer.
    pub(crate) fn one_per_ring(
        &self,
        nodes: Vec<usize>,
        areas: Vec<f64>,
        lists: Option<Lists>,
    ) -> (Vec<usize>, Vec<f64>, Option<Lists>) {
        let mut rings: BTreeMap<usize, (f64, BTreeMap<usize, f64>)> = BTreeMap::new();
        for (i, (&node, &area)) in nodes.iter().zip(&areas).enumerate() {
            let ring = rings.entry(self.source(node)).or_default();
            ring.0 += area;
            for &(point, share) in lists.iter().flat_map(|l| &l[i]) {
                *ring.1.entry(point).or_insert(0.0) += area * share;
            }
        }
        let whole = |(area, list): &(f64, BTreeMap<usize, f64>)| -> Vec<(usize, f64)> {
            list.iter().map(|(&g, c)| (g, c / area)).collect()
        };
        (
            rings.keys().copied().collect(),
            rings.values().map(|r| r.0).collect(),
            lists.is_some().then(|| rings.values().map(whole).collect()),
        )
    }

    fn sense(&self) -> f64 {
        if self.axis == 1 {
            1.0
        } else {
            -1.0
        }
    }

    /// The constraints that make the layer a body of revolution: nothing leaves the section, the axis has no radius to
    /// move by, and every copy moves as its node does, turned by its angle.
    pub fn constraints(&self) -> Vec<Constraint> {
        let t = self.across();
        let held = |node: usize, c: usize| Constraint::linear(vec![LinearTerm::new(node, c, 1.0)], 0.0);
        let mut out: Vec<Constraint> = (0..self.nodes).map(|n| held(n, t)).collect();
        out.extend(self.on_axis.iter().map(|&n| held(n, 0)));
        for (copy, &(n, angle)) in self.source.iter().enumerate().skip(self.nodes) {
            let mut follow = |c: usize, from: usize, share: f64| {
                let terms = vec![LinearTerm::new(copy, c, 1.0), LinearTerm::new(n, from, -share)];
                out.push(Constraint::linear(terms, 0.0));
            };
            follow(0, 0, angle.cos());
            follow(t, 0, self.sense() * angle.sin());
            follow(self.axis, self.axis, 1.0);
        }
        out
    }

    /// The rows of a tie between surfaces of the layer as rows of the section: those whose dependent is a copy, or the
    /// direction across the section, follow from [`HalfSection::constraints`] and are left out; in the others a copy is
    /// replaced by what it follows.
    pub fn tie_rows(&self, rows: &[Constraint]) -> Vec<Constraint> {
        let mut out = Vec::new();
        for row in rows {
            let Constraint::Linear { terms, value } = row else {
                out.push(row.clone());
                continue;
            };
            let Some(first) = terms.first() else { continue };
            if first.node >= self.nodes || first.component == self.across() {
                continue;
            }
            let mut sum: BTreeMap<(usize, usize), f64> = BTreeMap::new();
            for t in &terms[1..] {
                let (node, angle) = self.source[t.node];
                let turn = if t.component == 0 { angle.cos() } else { 1.0 };
                *sum.entry((node, t.component)).or_insert(0.0) += turn * t.coefficient;
            }
            let mut terms = vec![*first];
            terms.extend(sum.into_iter().map(|((n, c), w)| LinearTerm::new(n, c, w)));
            out.push(Constraint::linear(terms, *value));
        }
        out
    }

    /// The nodal forces of the layer, three for each node, as forces of whole rings on the section: the force of a copy is
    /// turned back onto its node, what acts across the section is left out, and the sum is that of the full turn. The entry
    /// of a copy is 0 afterwards.
    pub fn whole_rings(&self, forces: &mut [f64]) {
        let t = self.across();
        for (copy, &(n, angle)) in self.source.iter().enumerate().skip(self.nodes) {
            let own = [0, 1, 2].map(|c| std::mem::take(&mut forces[3 * copy + c]));
            forces[3 * n] += angle.cos() * own[0] + self.sense() * angle.sin() * own[t];
            forces[3 * n + self.axis] += own[self.axis];
        }
        for f in forces[..3 * self.nodes].chunks_exact_mut(3) {
            f[t] = 0.0;
            f.iter_mut().for_each(|c| *c *= self.factor);
        }
    }

    /// A force of the layer as that of the full turn: what is left of it acts along the axis.
    pub fn whole_force(&self, force: Vec3) -> Vec3 {
        let mut out = [0.0; 3];
        out[self.axis] = self.factor * force[self.axis];
        out
    }

    /// The tensor `s` (Voigt xx, yy, zz, xy, yz, zx; `shear` 1 for a stress, 2 for an engineering strain) at the position
    /// `x` in the axes of the section there: x the radius, and round the axis across the section.
    pub(crate) fn in_section(&self, x: Vec3, s: &[f64; 6], shear: f64) -> [f64; 6] {
        let t = self.across();
        let r = x[0].hypot(x[t]);
        let (c, d) = (x[0] / r, x[t] / r);
        let full = [
            [s[0], s[3] / shear, s[5] / shear],
            [s[3] / shear, s[1], s[4] / shear],
            [s[5] / shear, s[4] / shear, s[2]],
        ];
        // the rows are the directions of the section's axes at x
        let mut q = [[0.0; 3]; 3];
        q[0][0] = c;
        q[0][t] = d;
        q[t][0] = -d;
        q[t][t] = c;
        q[self.axis][self.axis] = 1.0;
        let at = |i: usize, j: usize| -> f64 {
            (0..3)
                .map(|a| (0..3).map(|b| q[i][a] * full[a][b] * q[j][b]).sum::<f64>())
                .sum()
        };
        [
            at(0, 0),
            at(1, 1),
            at(2, 2),
            shear * at(0, 1),
            shear * at(1, 2),
            shear * at(2, 0),
        ]
    }

    /// The direction of the face coordinates (0 or 1) that goes round the axis, from the corners of the face in order.
    pub(crate) fn round(&self, corners: &[usize]) -> Option<usize> {
        let same = |a: usize, b: usize| self.source[a].0 == self.source[b].0;
        match corners {
            [a, b, c, _] if same(*a, *b) => (!same(*b, *c)).then_some(0),
            [_, b, c, _] if same(*b, *c) => Some(1),
            _ => None,
        }
    }

    /// The length of a face in the section, from its nodes in order; `None` for a face that does not go round the axis.
    pub(crate) fn length(&self, mesh: &SolidMesh, nodes: &[usize]) -> Option<f64> {
        let round = self.round(nodes.get(..4)?)?;
        let (a, b) = if round == 0 {
            (nodes[1], nodes[2])
        } else {
            (nodes[0], nodes[1])
        };
        let (p, q) = (mesh.nodes()[self.source[a].0], mesh.nodes()[self.source[b].0]);
        Some(rcfd_core::vec3::norm(rcfd_core::vec3::sub(p, q)))
    }
}
