//! A preload on a section of a body (F-1614, ADR 1697): the body is cut along element faces, its two sides are pulled
//! together by a given force, and the section is then locked at the length found while the loads of the model act.
//!
//! Each node of a section becomes two, `q` on the first side and `p` on the second, with the rows `u_p - u_q = s n` for
//! every pair: `n` the unit normal from the first side to the second, `s` one number for the section. Tightening leaves `s`
//! free under the force `-P n` on `p` and `P n` on `q` of one pair; in service the rows hold with the `s` found. The rows
//! are linear multipoint constraints of [`crate::mpc`]. The force of a section is `-n . sum_p r_p` with the constraint
//! forces `r_p` of the second side.
//!
//! A plane need not follow the mesh: which layer of faces is taken does not change the result, since a uniform shift of the
//! nodes between two layers strains nothing.

use crate::error::{FemError, Result, SetKind};
use crate::loads::NodalForceAt;
use crate::mesh::{FaceRef, SolidMesh};
use crate::model::{Constraint, LinearTerm, Load, SolidModel, SolidResult};
use rcfd_core::vec3::{add, dot, norm, scale, sub, Vec3};
use std::collections::{BTreeMap, BTreeSet};

/// A component of a normal below this is zero: the rounding of a sum of face areas.
const ALIGNED: f64 = 1e-9;

fn refused(reason: impl Into<String>) -> FemError {
    FemError::InvalidValue {
        key: "section",
        reason: reason.into(),
    }
}

/// A section that cuts a body in two along faces of its elements.
#[derive(Debug, Clone, PartialEq)]
pub struct Section {
    normal: Vec3,
    /// The nodes of the section, ascending.
    nodes: Vec<usize>,
    /// The elements of the second side that have a node of the section.
    second: BTreeSet<usize>,
    faces: usize,
    area: f64,
}

/// A section and the force that pulls its two sides together, N.
#[derive(Debug, Clone, PartialEq)]
pub struct Preload {
    /// The section.
    pub section: Section,
    /// The force after tightening, above 0.
    pub force: f64,
}

/// What is found at a section.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SectionState {
    /// The force after tightening, from the solve, N.
    pub preload: f64,
    /// The force under the loads of the model, N.
    pub force: f64,
    /// How much shorter the body became by tightening, m.
    pub shortening: f64,
}

/// The two solves of [`solve`].
#[derive(Debug, Clone, PartialEq)]
pub struct Preloaded<T> {
    /// The model in service: the sections cut and locked. The copies of their nodes stand behind all nodes of the mesh.
    pub model: SolidModel,
    /// The solve of the tightening.
    pub tightened: T,
    /// The solve in service.
    pub service: T,
    /// The state of each section, in the order given.
    pub sections: Vec<SectionState>,
}

/// The faces of the elements of a body by their sorted corner nodes.
type Faces = BTreeMap<Vec<usize>, Vec<FaceRef>>;

fn corners(mesh: &SolidMesh, f: FaceRef) -> Vec<usize> {
    let mut key = mesh.face_nodes(f);
    key.truncate(mesh.element_kind(f.element).corners_of_face(f.face));
    key.sort_unstable();
    key
}

fn body<'a>(mesh: &'a SolidMesh, element_set: &str) -> Result<(&'a [usize], Faces)> {
    let elements = mesh.element_set(element_set).ok_or_else(|| FemError::UnknownSet {
        kind: SetKind::Element,
        name: element_set.to_string(),
    })?;
    let mut faces = Faces::new();
    for &element in elements {
        let kind = mesh.element_kind(element);
        if !kind.is_solid() {
            return Err(refused(format!(
                "element {element} of '{element_set}' is a {}: a section cuts solid elements",
                kind.name()
            )));
        }
        for face in 0..kind.n_faces() {
            let f = FaceRef { element, face };
            faces.entry(corners(mesh, f)).or_default().push(f);
        }
    }
    Ok((elements, faces))
}

impl Section {
    /// The section of the body `element_set` by the plane through `origin` with the normal `normal`: the faces between the
    /// elements whose centre is on the side of the normal and the others.
    pub fn plane(mesh: &SolidMesh, element_set: &str, origin: Vec3, normal: Vec3) -> Result<Section> {
        let length = norm(normal);
        if !(length > 0.0 && length.is_finite() && origin.iter().all(|c| c.is_finite())) {
            return Err(refused("the origin must be finite and the normal have a length"));
        }
        let n = scale(normal, 1.0 / length);
        let (elements, faces) = body(mesh, element_set)?;
        let beyond: BTreeSet<usize> = elements
            .iter()
            .copied()
            .filter(|&e| {
                let nodes = mesh.element_nodes(e);
                let sum = nodes
                    .iter()
                    .fold([0.0; 3], |s, &v| add(s, sub(mesh.nodes()[v], origin)));
                dot(sum, n) >= 0.0
            })
            .collect();
        if beyond.is_empty() || beyond.len() == elements.len() {
            return Err(refused(format!("the plane does not cut '{element_set}'")));
        }
        let cut = |m: &[FaceRef]| m.len() == 2 && beyond.contains(&m[0].element) != beyond.contains(&m[1].element);
        Section::between(
            mesh,
            element_set,
            elements,
            &faces,
            &cut,
            |e| beyond.contains(&e),
            Some(n),
        )
    }

    /// The section of the body `element_set` along the surface set `surface`, whose faces lie between its elements; the
    /// normal is that of the sum of their areas, away from the side of the body's first element.
    pub fn surface(mesh: &SolidMesh, element_set: &str, surface: &str) -> Result<Section> {
        let listed = mesh.surface_set(surface).ok_or_else(|| FemError::UnknownSet {
            kind: SetKind::Surface,
            name: surface.to_string(),
        })?;
        let (elements, faces) = body(mesh, element_set)?;
        let mut keys = BTreeSet::new();
        for &f in listed {
            let key = corners(mesh, f);
            if faces.get(&key).map_or(0, Vec::len) != 2 {
                return Err(refused(format!(
                    "face {} of element {} of '{surface}' is not between two elements of '{element_set}'",
                    f.face, f.element
                )));
            }
            keys.insert(key);
        }
        let cut = |m: &[FaceRef]| keys.contains(&corners(mesh, m[0]));
        let sides = pieces(elements, &faces, &cut);
        let first = elements.iter().min().map(|e| sides[e]);
        Section::between(
            mesh,
            element_set,
            elements,
            &faces,
            &cut,
            |e| Some(sides[&e]) != first,
            None,
        )
    }

    /// The section along the faces `cut`, with the elements of `second` beyond it.
    fn between(
        mesh: &SolidMesh,
        element_set: &str,
        elements: &[usize],
        faces: &Faces,
        cut: &dyn Fn(&[FaceRef]) -> bool,
        second: impl Fn(usize) -> bool,
        normal: Option<Vec3>,
    ) -> Result<Section> {
        let count = pieces(elements, faces, cut).values().collect::<BTreeSet<_>>().len();
        if count != 2 {
            return Err(refused(format!(
                "it leaves {count} connected pieces of '{element_set}', not 2: a section cuts one body once"
            )));
        }
        let mut sum = [0.0; 3];
        let mut n_faces = 0;
        for m in faces.values().filter(|m| cut(m)) {
            let (a, b) = (second(m[0].element), second(m[1].element));
            if a == b {
                return Err(refused(format!(
                    "a face of element {} has the same piece of '{element_set}' on both sides",
                    m[0].element
                )));
            }
            sum = add(sum, mesh.face_area_vector(if a { m[1] } else { m[0] }));
            n_faces += 1;
        }
        let length = norm(sum);
        let mut n = match normal {
            Some(n) => n,
            None if length > 0.0 => scale(sum, 1.0 / length),
            None => return Err(refused("the areas of its faces cancel: it has no normal")),
        };
        for c in &mut n {
            if c.abs() < ALIGNED {
                *c = 0.0;
            }
        }
        let n = scale(n, 1.0 / norm(n));

        let of = |side: bool| {
            let own = elements.iter().filter(|&&e| second(e) == side);
            own.flat_map(|&e| mesh.element_nodes(e))
                .copied()
                .collect::<BTreeSet<usize>>()
        };
        let nodes: BTreeSet<usize> = of(false).intersection(&of(true)).copied().collect();
        let meets = |e: usize| mesh.element_nodes(e).iter().any(|v| nodes.contains(v));
        let members: BTreeSet<usize> = elements.iter().copied().collect();
        if let Some(e) = (0..mesh.n_elements()).find(|&e| !members.contains(&e) && meets(e)) {
            return Err(refused(format!(
                "element {e}, which is not in '{element_set}', shares a node with it"
            )));
        }
        Ok(Section {
            normal: n,
            second: elements.iter().copied().filter(|&e| second(e) && meets(e)).collect(),
            nodes: nodes.into_iter().collect(),
            faces: n_faces,
            area: dot(sum, n).abs(),
        })
    }

    /// The first node of the section that a linear row binds along the normal, and the angle between what the row binds
    /// there and the plane of the section, degrees. A row across the normal holds for both sides as soon as it holds for
    /// one, since they move apart along the normal alone (ADR 1777).
    fn opened_by(&self, terms: &[LinearTerm]) -> Option<(usize, f64)> {
        let mut bound: BTreeMap<usize, Vec3> = BTreeMap::new();
        for t in terms.iter().filter(|t| self.nodes.binary_search(&t.node).is_ok()) {
            if t.component > 2 {
                // a rotation has no normal to be across
                return Some((t.node, 90.0));
            }
            bound.entry(t.node).or_default()[t.component] += t.coefficient;
        }
        bound.into_iter().find_map(|(node, a)| {
            let along = dot(a, self.normal).abs();
            let share = along / norm(a);
            (along > ALIGNED * norm(a)).then(|| (node, share.min(1.0).asin().to_degrees()))
        })
    }

    /// The unit normal, from the first side to the second.
    pub fn normal(&self) -> Vec3 {
        self.normal
    }
    /// The nodes of the section, ascending.
    pub fn nodes(&self) -> &[usize] {
        &self.nodes
    }
    /// The number of its faces.
    pub fn faces(&self) -> usize {
        self.faces
    }
    /// The area of its faces projected on the normal, m^2.
    pub fn area(&self) -> f64 {
        self.area
    }
}

/// The piece of each of `elements`, joined through the faces that are not `cut`, by its smallest element.
fn pieces(elements: &[usize], faces: &Faces, cut: &dyn Fn(&[FaceRef]) -> bool) -> BTreeMap<usize, usize> {
    let mut next: BTreeMap<usize, Vec<usize>> = elements.iter().map(|&e| (e, Vec::new())).collect();
    for m in faces.values().filter(|m| m.len() > 1 && !cut(m)) {
        for f in &m[1..] {
            next.entry(m[0].element).or_default().push(f.element);
            next.entry(f.element).or_default().push(m[0].element);
        }
    }
    let mut piece = BTreeMap::new();
    for &start in next.keys() {
        let mut open = vec![start];
        while let Some(e) = open.pop() {
            if let std::collections::btree_map::Entry::Vacant(v) = piece.entry(e) {
                v.insert(start);
                open.extend(&next[&e]);
            }
        }
    }
    piece
}

/// The normal of a section and its pairs of nodes `(q, p)`.
type Sides = (Vec3, Vec<(usize, usize)>);

/// A model cut at its sections.
#[derive(Debug, Clone, PartialEq)]
pub struct CutModel {
    model: SolidModel,
    sections: Vec<Sides>,
}

impl CutModel {
    /// Cuts `model` at `sections`. A copy `p` of a node is in every node set its node `q` is in, and has its values of a
    /// nodal field. Refused: a section that shares a node with another, with a nodal force, or with a constraint or a
    /// linear row that is not across its normal; any constraint but prescribed displacements and linear ones; elastic supports.
    pub fn new(model: &SolidModel, sections: &[Section]) -> Result<CutModel> {
        let mesh = model.mesh();
        let mut copy: BTreeMap<usize, usize> = BTreeMap::new();
        let mut nodes = mesh.nodes().to_vec();
        for s in sections {
            for &q in &s.nodes {
                if copy.insert(q, nodes.len()).is_some() {
                    return Err(refused(format!("node {q} is on two sections")));
                }
                nodes.push(mesh.nodes()[q]);
            }
        }
        if !model.supports().is_empty() {
            return Err(refused("a model with elastic supports is not cut"));
        }
        for c in model.constraints() {
            match c {
                Constraint::Displacement { set, component, .. } => {
                    let held = mesh.node_set(set).unwrap_or(&[]);
                    for s in sections.iter().filter(|s| s.normal[*component] != 0.0) {
                        if let Some(v) = held.iter().find(|v| s.nodes.binary_search(v).is_ok()) {
                            return Err(refused(format!(
                                "node {v} is held along the normal by the constraint on '{set}'"
                            )));
                        }
                    }
                }
                Constraint::Linear { terms, .. } => {
                    if let Some((node, angle)) = sections.iter().find_map(|s| s.opened_by(terms)) {
                        return Err(refused(format!(
                            "node {node} is in a linear constraint, as a tie has them, whose direction makes {angle:.3} \
                             degrees with the plane of the section: tightening moves the two sides apart along the normal, so \
                             a flat face or a linear constraint there must have its direction in that plane; put the section \
                             elsewhere"
                        )));
                    }
                }
                other => {
                    return Err(refused(format!(
                        "a model with a {} constraint is not cut",
                        other.name()
                    )))
                }
            }
        }
        let extended = |v: &[f64]| -> Vec<f64> {
            let mut out = v.to_vec();
            out.extend(sections.iter().flat_map(|s| &s.nodes).map(|&q| v[q]));
            out
        };
        let mut loads = Vec::with_capacity(model.loads().len());
        for l in model.loads() {
            let forced: Vec<usize> = match l {
                Load::NodalForce { set, .. } | Load::NodalMoment { set, .. } => {
                    mesh.node_set(set).unwrap_or(&[]).to_vec()
                }
                Load::NodalForces { values } => values.iter().map(|v| v.0).collect(),
                _ => Vec::new(),
            };
            if let Some(v) = forced.iter().find(|v| copy.contains_key(v)) {
                return Err(refused(format!(
                    "node {v} has a nodal force: put the section elsewhere"
                )));
            }
            loads.push(match l {
                Load::Temperature { nodal, reference } => Load::temperature(extended(nodal), *reference),
                Load::BodyForceNodal { values } => {
                    let copies = sections.iter().flat_map(|s| &s.nodes).map(|&q| values[q]);
                    Load::body_force_nodal(values.iter().copied().chain(copies).collect())
                }
                l => l.clone(),
            });
        }

        let mut cut = SolidMesh::new(nodes)?;
        let second: BTreeSet<usize> = sections.iter().flat_map(|s| &s.second).copied().collect();
        let of_section: BTreeMap<usize, usize> = sections
            .iter()
            .enumerate()
            .flat_map(|(k, s)| s.nodes.iter().map(move |&q| (q, k)))
            .collect();
        let mut element = 0;
        for b in mesh.blocks() {
            let mut connectivity = b.connectivity().to_vec();
            for nodes in connectivity.chunks_mut(b.kind().nodes_per_element()) {
                if second.contains(&element) {
                    for v in nodes {
                        // an element between two sections is beyond the one and short of the other
                        if of_section
                            .get(v)
                            .is_some_and(|&k| sections[k].second.contains(&element))
                        {
                            *v = copy[v];
                        }
                    }
                }
                element += 1;
            }
            let k = cut.add_block(b.kind(), connectivity)?;
            if let Some(p) = b.property() {
                cut.set_block_property(k, p.clone())?;
            }
            if let Some(r) = b.shell_orientation() {
                cut.set_shell_orientation(k, r)?;
            }
        }
        for name in mesh.node_set_names() {
            let own = mesh.node_set(name).unwrap_or(&[]);
            let copies = own.iter().filter_map(|v| copy.get(v));
            cut.add_node_set(name, own.iter().chain(copies).copied().collect())?;
        }
        for name in mesh.element_set_names() {
            cut.add_element_set(name, mesh.element_set(name).unwrap_or(&[]).to_vec())?;
        }
        for name in mesh.surface_set_names() {
            cut.add_surface_set(name, mesh.surface_set(name).unwrap_or(&[]).to_vec())?;
        }
        let pairs = |s: &Section| (s.normal, s.nodes.iter().map(|q| (*q, copy[q])).collect());
        Ok(CutModel {
            model: model.on_mesh(cut, model.constraints().to_vec(), loads),
            sections: sections.iter().map(pairs).collect(),
        })
    }

    /// The model while the sections are tightened: their lengths are free, prescribed values are 0, no load acts and the
    /// bodies are at the reference temperature.
    pub fn tightening(&self) -> SolidModel {
        let mut constraints: Vec<Constraint> = Vec::new();
        for c in self.model.constraints() {
            constraints.push(match c {
                Constraint::Displacement { set, component, .. } => Constraint::displacement(set, *component, 0.0),
                c => c.clone(),
            });
        }
        for (n, pairs) in &self.sections {
            let (a, (q0, p0)) = (largest(*n), pairs[0]);
            for &(q, p) in pairs {
                for c in 0..3 {
                    if (p, c) == (p0, a) {
                        continue;
                    }
                    let mut terms = vec![LinearTerm::new(p, c, 1.0), LinearTerm::new(q, c, -1.0)];
                    if n[c] != 0.0 {
                        terms.push(LinearTerm::new(p0, a, -n[c] / n[a]));
                        terms.push(LinearTerm::new(q0, a, n[c] / n[a]));
                    }
                    constraints.push(Constraint::linear(terms, 0.0));
                }
            }
        }
        let cold = self.model.loads().iter().filter_map(|l| match l {
            Load::Temperature { nodal, reference } => {
                Some(Load::temperature(vec![*reference; nodal.len()], *reference))
            }
            _ => None,
        });
        let mesh = self.model.mesh().clone();
        self.model.on_mesh(mesh, constraints, cold.collect())
    }

    /// The unknowns, as node and component, that carry the length of each section: free while it is tightened, and moving as
    /// one when it is locked.
    pub fn lengths(&self) -> Vec<(usize, usize)> {
        let of = |(n, pairs): &Sides| [(pairs[0].0, largest(*n)), (pairs[0].1, largest(*n))];
        self.sections.iter().flat_map(of).collect()
    }

    /// The forces that pull the sides of each section together, one of `forces` each.
    pub fn pull(&self, forces: &[f64]) -> Vec<NodalForceAt> {
        let of = |((n, pairs), &f): (&Sides, &f64)| {
            let (q, p) = pairs[0];
            [NodalForceAt::new(p, scale(*n, -f)), NodalForceAt::new(q, scale(*n, f))]
        };
        self.sections.iter().zip(forces).flat_map(of).collect()
    }

    /// How much shorter each section made its body, from the solve of [`CutModel::tightening`].
    pub fn shortenings(&self, r: &SolidResult) -> Vec<f64> {
        let of = |(n, pairs): &Sides| {
            let (a, (q, p)) = (largest(*n), pairs[0]);
            (r.displacement(q)[a] - r.displacement(p)[a]) / n[a]
        };
        self.sections.iter().map(of).collect()
    }

    /// How much shorter each section has made its body in the displacement `u` of all equations.
    pub fn shortenings_in(&self, u: &[f64]) -> Vec<f64> {
        let dofs = self.model.dof_map();
        let at = |v: usize, c: usize| dofs.equation(v, c).and_then(|e| u.get(e)).copied().unwrap_or(f64::NAN);
        let of = |(n, pairs): &Sides| {
            let (a, (q, p)) = (largest(*n), pairs[0]);
            (at(q, a) - at(p, a)) / n[a]
        };
        self.sections.iter().map(of).collect()
    }

    /// The model with its own loads and the sections locked at `shortenings`.
    pub fn locked(&self, shortenings: &[f64]) -> SolidModel {
        let mut constraints = self.model.constraints().to_vec();
        for ((n, pairs), length) in self.sections.iter().zip(shortenings) {
            for &(q, p) in pairs {
                for (c, along) in n.iter().enumerate() {
                    let terms = vec![LinearTerm::new(p, c, 1.0), LinearTerm::new(q, c, -1.0)];
                    constraints.push(Constraint::linear(terms, -along * length));
                }
            }
        }
        let mesh = self.model.mesh().clone();
        self.model.on_mesh(mesh, constraints, self.model.loads().to_vec())
    }

    /// The force in each section, positive as a pull, from the constraint forces of `r`.
    pub fn forces(&self, r: &SolidResult) -> Result<Vec<f64>> {
        let all = r.reactions().ok_or_else(|| refused("the result has no reactions"))?;
        let at = |p: usize, c: usize| r.dofs().equation(p, c).map_or(0.0, |e| all[e]);
        let of = |(n, pairs): &Sides| -> f64 {
            -pairs
                .iter()
                .map(|&(_, p)| (0..3).map(|c| n[c] * at(p, c)).sum::<f64>())
                .sum::<f64>()
        };
        Ok(self.sections.iter().map(of).collect())
    }
}

/// The component of `n` of the largest size.
fn largest(n: Vec3) -> usize {
    (1..3).fold(0, |a, c| if n[c].abs() > n[a].abs() { c } else { a })
}

/// Tightens the sections of `preloads` together, each to its force, then locks them and solves with the loads of `model`.
/// `run` solves a model with the forces given; `result` reads the solution out of what it returns.
pub fn solve<T>(
    model: &SolidModel,
    preloads: &[Preload],
    mut run: impl FnMut(&SolidModel, &[NodalForceAt]) -> Result<T>,
    result: impl Fn(&T) -> &SolidResult,
) -> Result<Preloaded<T>> {
    if let Some(p) = preloads.iter().find(|p| !(p.force > 0.0 && p.force.is_finite())) {
        return Err(FemError::InvalidValue {
            key: "force",
            reason: format!("{:e}: the preload must be above 0", p.force),
        });
    }
    let sections: Vec<Section> = preloads.iter().map(|p| p.section.clone()).collect();
    let forces: Vec<f64> = preloads.iter().map(|p| p.force).collect();
    let cut = CutModel::new(model, &sections)?;
    let tightened = tighten(&cut, &forces, &mut run, &result)?;
    let model = cut.locked(&tightened.shortenings);
    let service = run(&model, &[])?;
    let sections = tightened.sections(&cut, result(&service))?;
    Ok(Preloaded {
        model,
        tightened: tightened.solve,
        service,
        sections,
    })
}

/// The end of the tightening, from which one or more solves with loads can go on (F-1656).
#[derive(Debug, Clone, PartialEq)]
pub struct Tightened<T> {
    /// The solve.
    pub solve: T,
    /// How much shorter each section made its body, m: the lengths to lock ([`CutModel::locked`]).
    pub shortenings: Vec<f64>,
    /// The force in each section, N.
    pub preloads: Vec<f64>,
}

/// Tightens the sections of `cut`, each to its force; `run` and `result` as in [`solve`].
pub fn tighten<T>(
    cut: &CutModel,
    forces: &[f64],
    run: impl FnOnce(&SolidModel, &[NodalForceAt]) -> Result<T>,
    result: impl Fn(&T) -> &SolidResult,
) -> Result<Tightened<T>> {
    let solve = run(&cut.tightening(), &cut.pull(forces))?;
    let shortenings = cut.shortenings(result(&solve));
    // the pull is a load on the sides of the section, so their constraint forces hold no part of it: the force found is that
    // of the elements beyond, `f_int - f`, with the pull added back
    let found = cut.forces(result(&solve))?;
    let preloads = found.iter().zip(forces).map(|(a, b)| a + b).collect();
    Ok(Tightened {
        solve,
        shortenings,
        preloads,
    })
}

impl<T> Tightened<T> {
    /// The states of the sections of `cut` in `service`, a solve with the sections locked.
    pub fn sections(&self, cut: &CutModel, service: &SolidResult) -> Result<Vec<SectionState>> {
        let forces = cut.forces(service)?;
        let of = |(k, force)| SectionState {
            preload: self.preloads[k],
            force,
            shortening: self.shortenings[k],
        };
        Ok(forces.into_iter().enumerate().map(of).collect())
    }
}
