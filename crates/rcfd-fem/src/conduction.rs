//! Steady heat conduction in a [`SolidMesh`] (F-1575, ADR 1669): `div(k(T) grad T) = 0` with given temperatures, heat
//! fluxes and films on surface sets, and contact resistances between two surface sets.
//!
//! The residual of node `a` is `int k grad N_a . grad T dV - int N_a q dA - int N_a h (T_g - T) dA` plus the heat of the
//! contacts; at a node with a given temperature it is the heat that holds the temperature. The functions of an element and
//! of a face sum to 1, so the heats into the body sum to the residual of the free nodes. A contact exchanges
//! `(T_1 - T_2)/R` at each face point of its first surface with the nearest point of the second; what leaves one side
//! enters the other to rounding, also where the nodes do not meet.
//!
//! Each step solves `K(T) d = -r(T)`, `K` symmetric positive definite, by the supernodal `L D L^T`.

use crate::element::element_for;
use crate::error::{FemError, Result, SetKind};
use crate::loads::{face_rule, face_shape_functions};
use crate::mat_table::interpolate;
use crate::mesh::{ElementKind, SolidMesh};
use crate::progress::{say, Said};
pub use crate::tie::Apart;
use crate::tie::{facing_points, FacingPoint};
use rcfd_core::cancel::step;
use rcfd_core::vec3::{cross, dot, norm, Vec3};
use rcfd_linalg::sparse_chol::{nested_dissection_order_with_points, SparseOptions, SparseOrdering, SupernodalLdlt};
use rcfd_linalg::CsrMatrix;

/// The solution stands when the largest change of a step is at most this part of the largest temperature.
const TOLERANCE: f64 = 1e-12;
/// The largest number of steps.
const MAX_STEPS: usize = 100;

fn invalid(key: &'static str, reason: String) -> FemError {
    FemError::InvalidValue { key, reason }
}

fn positive(key: &'static str, v: f64) -> Result<()> {
    if v > 0.0 && v.is_finite() {
        Ok(())
    } else {
        Err(invalid(key, format!("{v} is not positive and finite")))
    }
}

/// A conductivity, W/(m K): constant, or linear between the entries of a table over temperature.
#[derive(Debug, Clone, PartialEq)]
pub struct Conductivity {
    temperatures: Vec<f64>,
    values: Vec<f64>,
}

impl Conductivity {
    /// The constant conductivity `k`. Refuses a value that is not positive and finite.
    pub fn constant(k: f64) -> Result<Conductivity> {
        positive("conductivity", k)?;
        Ok(Conductivity {
            temperatures: Vec::new(),
            values: vec![k],
        })
    }

    /// The table `values` over `temperatures` (at least 2, finite, strictly increasing).
    pub fn table(temperatures: Vec<f64>, values: Vec<f64>) -> Result<Conductivity> {
        if temperatures.len() < 2
            || !temperatures.iter().all(|t| t.is_finite())
            || temperatures.windows(2).any(|w| w[1] <= w[0])
        {
            return Err(invalid(
                "temperatures",
                format!("{temperatures:?}: at least 2, finite and strictly increasing"),
            ));
        }
        if values.len() != temperatures.len() {
            return Err(FemError::FieldLength {
                key: "conductivity",
                expected: temperatures.len(),
                found: values.len(),
            });
        }
        for &k in &values {
            positive("conductivity", k)?;
        }
        Ok(Conductivity { temperatures, values })
    }

    /// The value at `t`; refused outside the table.
    pub fn at(&self, t: f64) -> Result<f64> {
        match self.temperatures.is_empty() {
            true => Ok(self.values[0]),
            false => interpolate(&self.temperatures, &self.values, t),
        }
    }

    /// `t`, or outside the table its nearer end.
    fn within(&self, t: f64) -> f64 {
        match (self.temperatures.first(), self.temperatures.last()) {
            (Some(&lo), Some(&hi)) => t.clamp(lo, hi),
            _ => t,
        }
    }
}

/// What holds on a surface.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Boundary {
    /// A given temperature, K.
    Temperature(f64),
    /// A heat flux into the body, W/m^2.
    Flux(f64),
    /// A film: `h (gas_temperature - T)` into the body.
    Film {
        /// The film coefficient `h`, W/(m^2 K).
        coefficient: f64,
        /// The temperature of the gas, K.
        gas_temperature: f64,
    },
}

/// A resistance between two surfaces.
#[derive(Debug, Clone, PartialEq)]
pub struct HeatContact {
    /// The first surface set, whose face points are integrated: the finer one.
    pub first: String,
    /// The second surface set; it covers the first.
    pub second: String,
    /// The resistance, m^2 K/W.
    pub resistance: f64,
}

/// A steady conduction problem on a mesh of solid elements. A surface without a boundary is adiabatic.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Conduction {
    /// The conductivity of each element set; every element is in one of them.
    pub conductivity: Vec<(String, Conductivity)>,
    /// The boundaries, by surface set.
    pub boundaries: Vec<(String, Boundary)>,
    /// The contacts.
    pub contacts: Vec<HeatContact>,
}

/// The solution of a [`Conduction`].
#[derive(Debug, Clone, PartialEq)]
pub struct ConductionResult {
    /// The temperature of each node, K.
    pub temperature: Vec<f64>,
    /// The heat into the body through each boundary, W, in the order of [`Conduction::boundaries`]. A node on two surfaces of
    /// one given temperature counts to the first.
    pub heat: Vec<f64>,
    /// The heat across each contact from its first surface to its second, W.
    pub contact_heat: Vec<f64>,
    /// The number of linear solves.
    pub steps: usize,
}

impl ConductionResult {
    /// The heat into the body, W: the sum of the positive [`ConductionResult::heat`].
    pub fn heat_in(&self) -> f64 {
        self.heat.iter().filter(|q| **q > 0.0).sum()
    }

    /// The heat out of the body, W.
    pub fn heat_out(&self) -> f64 {
        -self.heat.iter().filter(|q| **q < 0.0).sum::<f64>()
    }
}

/// One integration point of a boundary face.
struct FacePoint {
    n: Vec<f64>,
    weight: f64,
}

/// The key of the error of a contact whose surfaces lie too far apart.
pub const APART: &str = "heat contact";

/// Where a [`Fault`] is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// The contact of this number.
    Contact(usize),
    /// The boundary of this number.
    Boundary(usize),
    /// No single entry: the conductivities, or a part without a level.
    Whole,
}

/// Why a problem cannot be solved (F-1679, ADR 1763).
#[derive(Debug, Clone, PartialEq)]
pub struct Fault {
    /// The entry it is about.
    pub at: Place,
    /// The error of the solve.
    pub error: FemError,
}

/// What the steps share.
struct Prepared<'a> {
    mesh: &'a SolidMesh,
    /// The conductivity of each element.
    conductivity: Vec<&'a Conductivity>,
    /// The faces of each boundary with their points; none for a given temperature.
    faces: Vec<Vec<(Vec<usize>, Vec<FacePoint>)>>,
    contacts: Vec<(f64, Vec<FacingPoint>)>,
    /// The boundary that gives the temperature of each node.
    held_by: Vec<Option<usize>>,
    /// The number of each free node.
    equation: Vec<Option<usize>>,
}

/// The residual, the matrix of the free nodes and the heats at one temperature.
struct Step {
    residual: Vec<f64>,
    matrix: Vec<(usize, usize, f64)>,
    heat: Vec<f64>,
    contact_heat: Vec<f64>,
}

fn sum_at(terms: impl Iterator<Item = (usize, f64)>, t: &[f64]) -> f64 {
    terms.map(|(a, n)| n * t[a]).sum()
}

fn root(parent: &mut [usize], mut a: usize) -> usize {
    while parent[a] != a {
        parent[a] = parent[parent[a]];
        a = parent[a];
    }
    a
}

impl Conduction {
    /// Everything that a solve on `mesh` refuses before it begins, all at once and in the order in which it looks; one of
    /// each kind for each contact and boundary. `tolerances` as for [`Conduction::solve_within`].
    pub fn faults(&self, mesh: &SolidMesh, tolerances: &[Option<f64>]) -> Vec<Fault> {
        let mut faults = Vec::new();
        if let Err(e) = self.look(mesh, tolerances, &mut faults) {
            faults.push(Fault {
                at: Place::Whole,
                error: e,
            });
        }
        faults
    }

    fn prepare<'a>(&'a self, mesh: &'a SolidMesh, tolerances: &[Option<f64>]) -> Result<Prepared<'a>> {
        let mut faults = Vec::new();
        let p = self.look(mesh, tolerances, &mut faults);
        match faults.into_iter().next() {
            Some(first) => Err(first.error),
            None => p,
        }
    }

    /// The preparation, with what it refuses in `faults`: with one there, it is of no use.
    fn look<'a>(
        &'a self,
        mesh: &'a SolidMesh,
        tolerances: &[Option<f64>],
        faults: &mut Vec<Fault>,
    ) -> Result<Prepared<'a>> {
        let nodes = mesh.nodes();
        let mut of_element: Vec<Option<&Conductivity>> = vec![None; mesh.n_elements()];
        let mut wrong = None;
        for (set, k) in &self.conductivity {
            let elements = mesh.element_set(set).ok_or_else(|| FemError::UnknownSet {
                kind: SetKind::Element,
                name: set.clone(),
            })?;
            for &e in elements {
                if of_element[e].replace(k).is_some() {
                    wrong = wrong.or(Some(invalid(
                        "conductivity",
                        format!("element {e} has two conductivities"),
                    )));
                }
            }
        }
        let mut conductivity = Vec::with_capacity(of_element.len());
        for (e, k) in of_element.into_iter().enumerate() {
            match k {
                Some(k) => conductivity.push(k),
                None => {
                    wrong = wrong.or(Some(invalid(
                        "conductivity",
                        format!("element {e} has no conductivity"),
                    )))
                }
            }
            let kind = mesh.element_kind(e);
            if matches!(kind, ElementKind::Beam2 | ElementKind::Shell3 | ElementKind::Shell4) {
                wrong = wrong.or(Some(invalid(
                    "element kind",
                    format!("element {e} is a {}: conduction takes solid elements", kind.name()),
                )));
            }
        }
        faults.extend(wrong.map(|error| Fault {
            at: Place::Whole,
            error,
        }));
        // The parts joined by elements and contacts, and whether a boundary fixes the level of each.
        let mut parent: Vec<usize> = (0..nodes.len()).collect();
        for e in 0..mesh.n_elements() {
            let ids = mesh.element_nodes(e);
            let a = root(&mut parent, ids[0]);
            for &b in &ids[1..] {
                let b = root(&mut parent, b);
                parent[b] = a;
            }
        }
        let mut contacts = Vec::new();
        for (k, c) in self.contacts.iter().enumerate() {
            let tolerance = tolerances.get(k).copied().flatten();
            let found = positive("resistance", c.resistance)
                .and_then(|()| facing_points(mesh, &c.first, &c.second, tolerance))
                .and_then(|f| f.map_err(|apart| invalid(APART, apart.to_string())));
            let points = match found {
                Ok(points) => points,
                Err(error) => {
                    let at = Place::Contact(k);
                    faults.push(Fault { at, error });
                    continue;
                }
            };
            for p in &points {
                let (a, b) = (root(&mut parent, p.first[0].0), root(&mut parent, p.second[0].0));
                parent[b] = a;
            }
            contacts.push((1.0 / c.resistance, points));
        }
        let mut held_by = vec![None; nodes.len()];
        let mut levelled = vec![false; nodes.len()];
        let mut faces = Vec::new();
        for (k, (set, boundary)) in self.boundaries.iter().enumerate() {
            let surface = mesh.surface_set(set).ok_or_else(|| FemError::UnknownSet {
                kind: SetKind::Surface,
                name: set.clone(),
            })?;
            match *boundary {
                Boundary::Temperature(t) if !t.is_finite() => {
                    return Err(invalid("temperature", format!("{t} is not finite")));
                }
                Boundary::Flux(q) if !q.is_finite() => return Err(invalid("flux", format!("{q} is not finite"))),
                Boundary::Film {
                    coefficient,
                    gas_temperature,
                } => {
                    positive("film_coefficient", coefficient)?;
                    if !gas_temperature.is_finite() {
                        return Err(invalid("gas_temperature", format!("{gas_temperature} is not finite")));
                    }
                }
                _ => {}
            }
            let mut points = Vec::new();
            let mut two = None;
            for &face in surface {
                let ids = mesh.face_nodes(face);
                if !matches!(boundary, Boundary::Flux(_)) {
                    levelled[root(&mut parent, ids[0])] = true;
                }
                if let Boundary::Temperature(t) = *boundary {
                    for a in ids {
                        match held_by[a].map(|j: usize| self.boundaries[j].1) {
                            None => held_by[a] = Some(k),
                            Some(Boundary::Temperature(other)) if other == t => {}
                            _ => two = two.or(Some(a)),
                        }
                    }
                    continue;
                }
                let mut at = Vec::new();
                for (uv, w) in face_rule(ids.len())? {
                    let (n, d) = face_shape_functions(ids.len(), uv)?;
                    let (mut xu, mut xv) = ([0.0; 3], [0.0; 3]);
                    for (&a, da) in ids.iter().zip(&d) {
                        for i in 0..3 {
                            xu[i] += nodes[a][i] * da[0];
                            xv[i] += nodes[a][i] * da[1];
                        }
                    }
                    let weight = w * norm(cross(xu, xv));
                    at.push(FacePoint { n, weight });
                }
                points.push((ids, at));
            }
            if let Some(a) = two {
                faults.push(Fault {
                    at: Place::Boundary(k),
                    error: invalid("temperature", format!("node {a} has two given temperatures")),
                });
            }
            faces.push(points);
        }
        // a contact with a fault may be the one that gives a part its level
        let joined = !faults.iter().any(|f| matches!(f.at, Place::Contact(_)));
        let free = |parent: &mut Vec<usize>| (0..nodes.len()).find(|&a| !levelled[root(parent, a)]);
        if let Some(a) = joined.then(|| free(&mut parent)).flatten() {
            faults.push(Fault {
                at: Place::Whole,
                error: invalid(
                    "boundaries",
                    format!(
                        "the part with node {a} at {:?} has neither a given temperature nor a film: its level is free",
                        nodes[a]
                    ),
                ),
            });
        }
        let mut free = 0..;
        let equation = held_by
            .iter()
            .map(|h| h.map_or_else(|| free.next(), |_| None))
            .collect();
        Ok(Prepared {
            mesh,
            conductivity,
            faces,
            contacts,
            held_by,
            equation,
        })
    }

    /// The residual and the heats at `t`, and the matrix if `matrix`.
    fn step(&self, p: &Prepared, t: &[f64], matrix: bool) -> Result<Step> {
        let mut s = Step {
            residual: vec![0.0; t.len()],
            matrix: Vec::new(),
            heat: vec![0.0; self.boundaries.len()],
            contact_heat: Vec::new(),
        };
        let add = |out: &mut Step, a: usize, b: usize, v: f64| {
            if let (true, Some(i), Some(j)) = (matrix, p.equation[a], p.equation[b]) {
                out.matrix.push((i, j, v));
            }
        };
        for (e, k) in p.conductivity.iter().enumerate() {
            step(e);
            let ids = p.mesh.element_nodes(e);
            let element = element_for(p.mesh.element_kind(e));
            let coords: Vec<Vec3> = ids.iter().map(|&a| p.mesh.nodes()[a]).collect();
            let mut ke = vec![0.0; ids.len() * ids.len()];
            for ip in element.integration_points(&coords, element.mass_rule())? {
                let g = &ip.geometry;
                let kw = ip.weight * k.at(k.within(sum_at(ids.iter().copied().zip(g.n.iter().copied()), t)))?;
                let mut grad = [0.0; 3];
                for (&a, ga) in ids.iter().zip(&g.grad) {
                    // the gradients sum to 0: the level of the element is taken off before it can round
                    let d = t[a] - t[ids[0]];
                    for (x, y) in grad.iter_mut().zip(ga) {
                        *x += d * y;
                    }
                }
                for (i, &a) in ids.iter().enumerate() {
                    s.residual[a] += kw * dot(g.grad[i], grad);
                    if matrix {
                        for (j, gb) in g.grad.iter().enumerate() {
                            ke[i * ids.len() + j] += kw * dot(g.grad[i], *gb);
                        }
                    }
                }
            }
            for (i, &a) in ids.iter().enumerate() {
                for (j, &b) in ids.iter().enumerate() {
                    add(&mut s, a, b, ke[i * ids.len() + j]);
                }
            }
        }
        for (k, (_, boundary)) in self.boundaries.iter().enumerate() {
            for (ids, points) in &p.faces[k] {
                for point in points {
                    let (q, h) = match *boundary {
                        Boundary::Temperature(_) => continue,
                        Boundary::Flux(q) => (q, 0.0),
                        Boundary::Film {
                            coefficient,
                            gas_temperature,
                        } => {
                            let wall = sum_at(ids.iter().copied().zip(point.n.iter().copied()), t);
                            (coefficient * (gas_temperature - wall), coefficient)
                        }
                    };
                    s.heat[k] += point.weight * q;
                    for (&a, na) in ids.iter().zip(&point.n) {
                        s.residual[a] -= point.weight * na * q;
                        if h > 0.0 {
                            for (&b, nb) in ids.iter().zip(&point.n) {
                                add(&mut s, a, b, point.weight * h * na * nb);
                            }
                        }
                    }
                }
            }
        }
        for (h, points) in &p.contacts {
            let mut heat = 0.0;
            for point in points {
                let q = h * (sum_at(point.first.iter().copied(), t) - sum_at(point.second.iter().copied(), t));
                heat += point.weight * q;
                // the jump T_1 - T_2 as one sum over the nodes of both sides
                let second = point.second.iter().map(|&(b, n)| (b, -n));
                let jump: Vec<(usize, f64)> = point.first.iter().copied().chain(second).collect();
                for &(a, na) in &jump {
                    s.residual[a] += point.weight * na * q;
                    for &(b, nb) in &jump {
                        add(&mut s, a, b, point.weight * h * na * nb);
                    }
                }
            }
            s.contact_heat.push(heat);
        }
        Ok(s)
    }

    /// Whether every conductivity is the same at all temperatures: the matrix is then made once.
    pub fn is_linear(&self) -> bool {
        self.conductivity.iter().all(|(_, k)| k.temperatures.is_empty())
    }

    /// The matrix of [`Conduction::solve`] with values 0, the nodes of its rows, and the number of element entries that a
    /// step sums into it (F-1632, ADR 1713 amendment 6).
    pub fn pattern(&self, mesh: &SolidMesh) -> Result<(CsrMatrix, Vec<usize>, usize)> {
        self.pattern_within(mesh, &[])
    }

    /// [`Conduction::pattern`] with the `tolerances` of [`Conduction::solve_within`].
    pub fn pattern_within(
        &self,
        mesh: &SolidMesh,
        tolerances: &[Option<f64>],
    ) -> Result<(CsrMatrix, Vec<usize>, usize)> {
        let p = self.prepare(mesh, tolerances)?;
        let free: Vec<usize> = (0..p.equation.len()).filter(|&a| p.equation[a].is_some()).collect();
        let mut rows: Vec<Vec<usize>> = vec![Vec::new(); free.len()];
        let mut summed = 0;
        let mut join = |nodes: &mut dyn Iterator<Item = usize>, times: usize| {
            let at: Vec<usize> = nodes.filter_map(|a| p.equation[a]).collect();
            summed += times * at.len() * at.len();
            for &i in &at {
                rows[i].extend_from_slice(&at);
            }
        };
        for e in 0..mesh.n_elements() {
            step(e);
            join(&mut mesh.element_nodes(e).iter().copied(), 1);
        }
        for ((_, boundary), faces) in self.boundaries.iter().zip(&p.faces) {
            if matches!(boundary, Boundary::Film { .. }) {
                for (ids, points) in faces {
                    join(&mut ids.iter().copied(), points.len());
                }
            }
        }
        for point in p.contacts.iter().flat_map(|(_, points)| points) {
            join(&mut point.first.iter().chain(&point.second).map(|n| n.0), 1);
        }
        let (mut row_ptr, mut col) = (vec![0], Vec::new());
        for mut row in rows {
            row.sort_unstable();
            row.dedup();
            col.append(&mut row);
            row_ptr.push(col.len());
        }
        let val = vec![0.0; col.len()];
        Ok((CsrMatrix::rect(free.len(), free.len(), row_ptr, col, val), free, summed))
    }

    /// Solves the problem on `mesh`.
    pub fn solve(&self, mesh: &SolidMesh) -> Result<ConductionResult> {
        self.solve_within(mesh, &[])
    }

    /// [`Conduction::solve`] with how far a point of the first surface of each contact may lie from the second, m, in the
    /// order of `contacts`; `None` and what is missing: [`GAP_FACTOR`](crate::tie::GAP_FACTOR) times the mean face size of
    /// the second (F-1679, ADR 1763).
    pub fn solve_within(&self, mesh: &SolidMesh, tolerances: &[Option<f64>]) -> Result<ConductionResult> {
        let p = self.prepare(mesh, tolerances)?;
        let levels: Vec<f64> = self
            .boundaries
            .iter()
            .filter_map(|(_, b)| match *b {
                Boundary::Temperature(t) => Some(t),
                Boundary::Film { gas_temperature, .. } => Some(gas_temperature),
                Boundary::Flux(_) => None,
            })
            .collect();
        let start = levels.iter().sum::<f64>() / levels.len() as f64;
        let mut t: Vec<f64> = p
            .held_by
            .iter()
            .map(|h| match h.map(|k| self.boundaries[k].1) {
                Some(Boundary::Temperature(t)) => t,
                _ => start,
            })
            .collect();
        let free: Vec<usize> = (0..t.len()).filter(|&a| p.equation[a].is_some()).collect();
        let constant = self.is_linear();
        let mut order: Option<Vec<usize>> = None;
        let mut factor: Option<SupernodalLdlt> = None;
        let mut steps = 0;
        let mut stands = free.is_empty();
        loop {
            let s = self.step(&p, &t, !stands && factor.is_none())?;
            if stands {
                // the last temperature lies inside every table it was read from
                for (e, k) in p.conductivity.iter().enumerate() {
                    for &a in mesh.element_nodes(e) {
                        // a rounding past the end of a table is not a temperature outside it
                        if (t[a] - k.within(t[a])).abs() > 1e-9 * t[a].abs() {
                            k.at(t[a])?;
                        }
                    }
                }
                let mut heat = s.heat;
                for (a, h) in p.held_by.iter().enumerate() {
                    if let Some(k) = *h {
                        heat[k] += s.residual[a];
                    }
                }
                return Ok(ConductionResult {
                    temperature: t,
                    heat,
                    contact_heat: s.contact_heat,
                    steps,
                });
            }
            let failed = |reason: String| FemError::Solver {
                solver: "conduction",
                reason,
            };
            if steps == MAX_STEPS {
                return Err(failed(format!("the temperature does not settle in {MAX_STEPS} steps")));
            }
            let ldlt = match factor.take() {
                Some(f) => f,
                None => {
                    let a = CsrMatrix::from_triplets(free.len(), s.matrix);
                    let order = order.get_or_insert_with(|| {
                        let points: Vec<Vec3> = free.iter().map(|&n| mesh.nodes()[n]).collect();
                        nested_dissection_order_with_points(&a, &points)
                    });
                    let options = SparseOptions {
                        ordering: SparseOrdering::Given(order.clone()),
                        ..SparseOptions::default()
                    };
                    SupernodalLdlt::factor_with(&a, &options).map_err(|e| failed(e.to_string()))?
                }
            };
            let rhs: Vec<f64> = free.iter().map(|&a| -s.residual[a]).collect();
            let mut change = 0.0f64;
            for (&a, d) in free.iter().zip(ldlt.solve(&rhs)) {
                if !d.is_finite() {
                    return Err(failed(format!("the temperature of node {a} is not finite")));
                }
                t[a] += d;
                change = change.max(d.abs());
            }
            steps += 1;
            say(|| Said::Conduction {
                step: steps,
                change,
                unknowns: ldlt.n(),
                entries: ldlt.factor_entries(),
                bytes: ldlt.storage_bytes() + ldlt.peak_front_bytes(),
            });
            stands = change <= TOLERANCE * t.iter().fold(0.0f64, |m, v| m.max(v.abs()));
            factor = constant.then_some(ldlt);
        }
    }
}
