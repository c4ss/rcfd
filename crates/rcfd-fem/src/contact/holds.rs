//! Holds by the mean of a set (F-1823, ADR 1879): the mean displacement of a surface or of cells along a direction, or their
//! mean rotation about one, is 0 in space or equal to that of another set. A body that nothing else holds is then held
//! without a single node that drags it.
//!
//! The row of a hold has an entry at every node of its set, so no unknown is eliminated by it. The solve factors the system
//! with a weak spring at one node in its place and takes the spring out again by a small dense system (D7).

use super::*;
use crate::element::element_for;
use crate::loads::face_rule;
use std::borrow::Cow;

/// The nodes of which a hold takes the mean.
#[derive(Debug, Clone, PartialEq)]
pub enum HoldSet {
    /// The faces of a surface set, by their area.
    Surface(String),
    /// The cells of an element set, by their volume.
    Elements(String),
}

/// What of the mean motion a hold takes away.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum HoldOf {
    /// The displacement along this direction.
    Displacement(Vec3),
    /// The rotation about this direction.
    Rotation(Vec3),
}

/// A hold: the mean of `of` over `set` is 0, or that over `to`. For small rotations.
#[derive(Debug, Clone, PartialEq)]
pub struct MeanHold {
    /// The motion.
    pub of: HoldOf,
    /// The set.
    pub set: HoldSet,
    /// The set of another body that it moves with; `None`: it stands still in space.
    pub to: Option<HoldSet>,
    /// The node of the spring that only the factorisation sees, and a factor on its stiffness; `None`: chosen. The result does
    /// not depend on it.
    pub helper: Option<(usize, f64)>,
}

impl MeanHold {
    /// A hold in space.
    pub fn new(of: HoldOf, set: HoldSet) -> MeanHold {
        MeanHold {
            of,
            set,
            to: None,
            helper: None,
        }
    }
    /// The same hold relative to the mean of `set`.
    pub fn relative_to(mut self, set: HoldSet) -> MeanHold {
        self.to = Some(set);
        self
    }
    /// The same hold with the spring of the factorisation at `node`, `factor` times as stiff.
    pub fn helper(mut self, node: usize, factor: f64) -> MeanHold {
        self.helper = Some((node, factor));
        self
    }

    /// The centroid of the set, about which a rotation is taken.
    pub fn centroid(&self, model: &SolidModel) -> Result<Vec3> {
        Ok(Mean::of(model, &self.set)?.centroid)
    }

    /// The row: `sum_i row_i . u_i` is the mean displacement in metres or the mean rotation in radians that the hold sets to 0.
    /// Its multiplier is a force or a moment.
    pub fn row(&self, model: &SolidModel) -> Result<Vec<(usize, Vec3)>> {
        let mut row = Mean::of(model, &self.set)?.row(self.of)?;
        if let Some(to) = &self.to {
            let other = Mean::of(model, to)?.row(self.of)?;
            row.extend(other.into_iter().map(|(v, c)| (v, c.map(|x| -x))));
        }
        Ok(row)
    }
}

fn bad(reason: String) -> FemError {
    FemError::InvalidValue { key: "holds", reason }
}

fn unit(v: Vec3) -> Result<Vec3> {
    let l = norm(v);
    if l > 0.0 && l.is_finite() {
        Ok(v.map(|x| x / l))
    } else {
        Err(bad(format!("the direction {v:?} has no length")))
    }
}

/// The integrals of a set.
struct Mean {
    /// By nodes: that of the shape function, and that of the shape function times the place from the centroid.
    nodes: BTreeMap<usize, (f64, Vec3)>,
    /// The area or the volume.
    size: f64,
    centroid: Vec3,
    /// The integral of `|r|^2 1 - r r^T`.
    inertia: [Vec3; 3],
}

impl Mean {
    fn of(model: &SolidModel, set: &HoldSet) -> Result<Mean> {
        let points = points_of(model, set)?;
        let size: f64 = points.iter().map(|p| p.1).sum();
        if !(size > 0.0 && size.is_finite()) {
            return Err(bad(format!("{set:?} is empty")));
        }
        let first = points[0].0;
        // from a point of the set, so that a body far from the origin loses no digits
        let sum = points
            .iter()
            .fold([0.0; 3], |s, (x, w, _)| add(s, sub(*x, first).map(|d| d * w)));
        let centroid = add(first, sum.map(|s| s / size));
        let mut inertia = [[0.0; 3]; 3];
        let mut nodes: BTreeMap<usize, (f64, Vec3)> = BTreeMap::new();
        for (x, w, shape) in &points {
            let r = sub(*x, centroid);
            for (i, row) in inertia.iter_mut().enumerate() {
                for (j, v) in row.iter_mut().enumerate() {
                    *v += w * (if i == j { dot(r, r) } else { 0.0 } - r[i] * r[j]);
                }
            }
            for &(node, n) in shape {
                let e = nodes.entry(node).or_insert((0.0, [0.0; 3]));
                e.0 += w * n;
                e.1 = add(e.1, r.map(|c| c * w * n));
            }
        }
        Ok(Mean {
            nodes,
            size,
            centroid,
            inertia,
        })
    }

    fn row(&self, of: HoldOf) -> Result<Vec<(usize, Vec3)>> {
        match of {
            HoldOf::Displacement(d) => {
                let d = unit(d)?;
                let one = |(&v, &(w, _)): (&usize, &(f64, Vec3))| (v, d.map(|x| x * w / self.size));
                Ok(self.nodes.iter().map(one).collect())
            }
            HoldOf::Rotation(n) => {
                let n = unit(n)?;
                // the inertia is symmetric, so its inverse has the cross products of its rows as rows
                let [x, y, z] = self.inertia;
                let volume = dot(x, cross(y, z));
                let mean = (x[0] + y[1] + z[2]) / 3.0;
                if volume.is_nan() || volume <= 1e-12 * mean.powi(3) {
                    return Err(bad("the set lies on a line, so it has no mean rotation".to_string()));
                }
                let m = [cross(y, z), cross(z, x), cross(x, y)].map(|row| dot(row, n) / volume);
                Ok(self.nodes.iter().map(|(&v, &(_, r))| (v, cross(m, r))).collect())
            }
        }
    }

    /// The node at which a spring across `of` serves best, and its direction: for a displacement the nearest one to the
    /// centroid, for a rotation one far from the axis and close to the plane across it through the centroid. A node that is free
    /// in every direction if there is one, else one that is free along its spring; `None` if the set has neither.
    fn spring(&self, x: &[Vec3], of: HoldOf, free: impl Fn(usize, usize) -> bool) -> Option<(usize, Vec3)> {
        let score = |v: usize| {
            let r = sub(x[v], self.centroid);
            match of {
                HoldOf::Displacement(_) => -norm(r),
                HoldOf::Rotation(n) => norm(cross(n, r)) - dot(n, r).abs(),
            }
        };
        let best = |usable: &dyn Fn(usize, Vec3) -> bool| {
            let nodes = self
                .nodes
                .keys()
                .filter_map(|&v| Some((v, self.across(x, of, v).ok()?)));
            let nodes = nodes.filter(|&(v, d)| usable(v, d));
            nodes.max_by(|a, b| score(a.0).total_cmp(&score(b.0)).then(b.0.cmp(&a.0)))
        };
        best(&|v, _| (0..3).all(|c| free(v, c)))
            .or_else(|| best(&|v, d| (0..3).all(|c| d[c].abs() < 1e-9 || free(v, c))))
    }

    fn across(&self, x: &[Vec3], of: HoldOf, node: usize) -> Result<Vec3> {
        match of {
            HoldOf::Displacement(d) => unit(d),
            HoldOf::Rotation(n) => unit(cross(n, sub(x[node], self.centroid))),
        }
    }
}

/// A point of a rule: its place, its weight, and the shape functions there by the nodes.
type Point = (Vec3, f64, Vec<(usize, f64)>);

fn points_of(model: &SolidModel, set: &HoldSet) -> Result<Vec<Point>> {
    let mesh = model.mesh();
    let dofs = model.dof_map();
    let unknown = |kind, name: &String| FemError::UnknownSet {
        kind,
        name: name.clone(),
    };
    let solid = |nodes: &[usize]| {
        if nodes.iter().all(|&v| dofs.components(v) == 3) {
            Ok(())
        } else {
            Err(bad(format!(
                "{set:?} has nodes that turn: a hold takes solid cells alone"
            )))
        }
    };
    let mut out = Vec::new();
    match set {
        HoldSet::Elements(name) => {
            for &e in mesh.element_set(name).ok_or_else(|| unknown(SetKind::Element, name))? {
                let nodes = mesh.element_nodes(e);
                solid(nodes)?;
                let x: Vec<Vec3> = nodes.iter().map(|&v| mesh.nodes()[v]).collect();
                let element = element_for(mesh.element_kind(e));
                for p in element.integration_points(&x, element.mass_rule())? {
                    let shape = nodes.iter().copied().zip(p.geometry.n).collect();
                    out.push((p.geometry.x, p.weight, shape));
                }
            }
        }
        HoldSet::Surface(name) => {
            for &f in mesh.surface_set(name).ok_or_else(|| unknown(SetKind::Surface, name))? {
                let nodes = mesh.face_nodes(f);
                solid(&nodes)?;
                for (uv, w) in face_rule(nodes.len())? {
                    let (n, d) = face_shape_functions(nodes.len(), uv)?;
                    let (mut x, mut a, mut b) = ([0.0; 3], [0.0; 3], [0.0; 3]);
                    for ((&v, n), d) in nodes.iter().zip(&n).zip(&d) {
                        let y = mesh.nodes()[v];
                        x = add(x, y.map(|c| c * n));
                        a = add(a, y.map(|c| c * d[0]));
                        b = add(b, y.map(|c| c * d[1]));
                    }
                    let shape = nodes.iter().copied().zip(n).collect();
                    out.push((x, w * norm(cross(a, b)), shape));
                }
            }
        }
    }
    Ok(out)
}

/// The weights `row` by the equations of `dofs`.
pub(super) fn equations(dofs: &DofMap, row: &[(usize, Vec3)]) -> Vec<(usize, f64)> {
    let one = |&(v, c): &(usize, Vec3)| (0..3).filter_map(move |k| Some((dofs.equation(v, k)?, c[k])));
    row.iter().flat_map(one).collect()
}

/// A hold in the unknowns of a solve.
struct Row {
    /// Of length 1, in all unknowns.
    full: Vec<(usize, f64)>,
    /// What a force of the hold counts of its multiplier on `full`.
    unit: f64,
    /// `full` as the independent unknowns see it.
    seen: Vec<f64>,
    /// The spring: its direction in all unknowns, of length 1, as the independent ones see it, and its stiffness.
    spring: Vec<(usize, f64)>,
    spring_seen: Vec<f64>,
    stiffness: f64,
}

/// The holds of a contact solve; empty for most.
#[derive(Default)]
pub(super) struct Rows(Vec<Row>);

/// The answers of the factored system to the rows and springs of the holds, kept as long as its factor.
#[derive(Default)]
pub(super) struct Answers {
    /// The entries of the contact that the factor has, where nothing else tells that it is another one.
    of: Vec<(usize, usize, f64)>,
    rows: Vec<Vec<f64>>,
    springs: Vec<Vec<f64>>,
}

fn times(a: &[(usize, f64)], x: &[f64]) -> f64 {
    a.iter().map(|&(e, c)| c * x[e]).sum()
}

fn product(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

impl Rows {
    /// `held`: whether a constraint or tie has to do with an unknown; `seen`: what the independent unknowns see of a force.
    pub(super) fn new(
        model: &SolidModel,
        holds: &[MeanHold],
        k: &CsrMatrix,
        held: impl Fn(usize) -> bool,
        seen: impl Fn(&[f64]) -> Vec<f64>,
    ) -> Result<Rows> {
        let dofs = model.dof_map();
        let x = model.mesh().nodes();
        let free = |v: usize, c: usize| dofs.equation(v, c).is_some_and(|e| !held(e));
        let whole = |row: &[(usize, f64)]| {
            let mut full = vec![0.0; k.n];
            row.iter().for_each(|&(e, c)| full[e] += c);
            seen(&full)
        };
        let of_length_1 = |mut row: Vec<(usize, f64)>| {
            let l = row.iter().map(|(_, c)| c * c).sum::<f64>().sqrt();
            row.iter_mut().for_each(|e| e.1 /= l);
            (row, l)
        };
        let mut rows = Vec::with_capacity(holds.len());
        for h in holds {
            let (full, length) = of_length_1(equations(&dofs, &h.row(model)?));
            let mean = Mean::of(model, &h.set)?;
            let (first, factor) = match h.helper {
                Some((node, factor)) => (Some((node, mean.across(x, h.of, node)?)), factor),
                None => (mean.spring(x, h.of, free), 1.0),
            };
            // a body that is held entirely needs no end of the spring
            let second = match &h.to {
                Some(to) => Mean::of(model, to)?.spring(x, h.of, free),
                None => None,
            };
            let second = second.map(|(node, d)| (node, d.map(|c| -c)));
            let spring: Vec<(usize, Vec3)> = first.into_iter().chain(second).collect();
            if spring.is_empty() {
                return Err(bad("every node of a hold is held or tied already".to_string()));
            }
            let (spring, _) = of_length_1(equations(&dofs, &spring));
            // that of the body at the node, along the spring
            let diagonal = |e: usize| {
                let row = k.row_ptr[e]..k.row_ptr[e + 1];
                row.filter(|&p| k.col[p] == e).map(|p| k.val[p]).sum::<f64>()
            };
            let stiffness = spring.iter().map(|&(e, c)| c * c * diagonal(e)).sum::<f64>();
            let seen = whole(&full);
            if product(&seen, &seen) < 1e-20 {
                return Err(bad("every node of a hold is held or tied already".to_string()));
            }
            rows.push(Row {
                unit: 1.0 / length,
                seen,
                spring_seen: whole(&spring),
                full,
                spring,
                stiffness: factor * stiffness,
            });
        }
        Ok(Rows(rows))
    }

    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The equations of the springs, which a condensation keeps.
    pub(super) fn kept(&self) -> Vec<usize> {
        self.0.iter().flat_map(|r| r.spring.iter().map(|e| e.0)).collect()
    }

    /// `contact` with the springs.
    pub(super) fn with_springs<'a>(&self, contact: &'a [(usize, usize, f64)]) -> Cow<'a, [(usize, usize, f64)]> {
        if self.is_empty() {
            return Cow::Borrowed(contact);
        }
        let mut all = contact.to_vec();
        for r in &self.0 {
            for &(i, a) in &r.spring {
                all.extend(r.spring.iter().map(|&(j, b)| (i, j, r.stiffness * a * b)));
            }
        }
        Cow::Owned(all)
    }

    /// The multipliers that leave the least of the residual `r` of the independent unknowns.
    fn multipliers(&self, r: &[f64]) -> Vec<f64> {
        let h = self.0.len();
        let gram = (0..h * h)
            .map(|k| product(&self.0[k / h].seen, &self.0[k % h].seen))
            .collect();
        let right = self.0.iter().map(|a| product(&a.seen, r)).collect();
        // two holds that say the same are refused by the solve itself
        dense(gram, right).unwrap_or_else(|| vec![0.0; h])
    }

    /// The residual `r` of the independent unknowns without what the holds bear.
    pub(super) fn left(&self, mut r: Vec<f64>) -> Vec<f64> {
        if self.is_empty() {
            return r;
        }
        for (a, l) in self.0.iter().zip(self.multipliers(&r)) {
            r.iter_mut().zip(&a.seen).for_each(|(r, a)| *r -= l * a);
        }
        r
    }

    /// The force or moment of each hold on its set, from the residual (loads less inner forces) of the independent unknowns
    /// at the end of a solve.
    pub(super) fn forces(&self, r: &[f64]) -> Vec<f64> {
        let l = self.multipliers(r);
        l.iter().zip(&self.0).map(|(l, a)| -l * a.unit).collect()
    }

    /// Adds `forces` to those on the unknowns.
    pub(super) fn add_forces(&self, forces: &[f64], on: &mut [f64]) {
        for (a, f) in self.0.iter().zip(forces) {
            a.full.iter().for_each(|&(e, c)| on[e] += f / a.unit * c);
        }
    }

    /// Whether `u` meets every row, to rounding.
    pub(super) fn met(&self, u: &[f64]) -> bool {
        self.0.iter().all(|a| {
            let size: f64 = a.full.iter().map(|&(e, c)| (c * u[e]).abs()).sum();
            times(&a.full, u).abs() <= 1e-10 * size
        })
    }

    /// The correction of the system with the holds at `u` for `rhs`, and the work of the multipliers along it. `factored`
    /// solves with the factored matrix, which has the springs. `None` when the holds do not fix what they say.
    pub(super) fn solve(
        &self,
        u: &[f64],
        rhs: &[f64],
        kept: &mut Answers,
        mut factored: impl FnMut(&[f64]) -> std::result::Result<Vec<f64>, SkylineError>,
    ) -> std::result::Result<Option<(Vec<f64>, f64)>, SkylineError> {
        let mut x = factored(rhs)?;
        let h = self.0.len();
        if h == 0 {
            return Ok(Some((x, 0.0)));
        }
        if kept.rows.len() != h {
            let mut answer = |v: &[f64], k: f64| factored(&v.iter().map(|c| k * c).collect::<Vec<_>>());
            let (mut rows, mut springs) = (Vec::with_capacity(h), Vec::with_capacity(h));
            for a in &self.0 {
                rows.push(answer(&a.seen, a.stiffness)?);
                springs.push(answer(&a.spring_seen, a.stiffness)?);
            }
            (kept.rows, kept.springs) = (rows, springs);
        }
        // (B - s g g^T) x + a l = rhs and a . x = -a . u, with l = s m and q = g . x
        let n = 2 * h;
        let (mut matrix, mut right) = (vec![0.0; n * n], vec![0.0; n]);
        for (i, a) in self.0.iter().enumerate() {
            for j in 0..h {
                matrix[i * n + j] = product(&a.seen, &kept.rows[j]);
                matrix[i * n + h + j] = -product(&a.seen, &kept.springs[j]);
                matrix[(h + i) * n + j] = product(&a.spring_seen, &kept.rows[j]);
                matrix[(h + i) * n + h + j] = f64::from(i == j) - product(&a.spring_seen, &kept.springs[j]);
            }
            right[i] = product(&a.seen, &x) + times(&a.full, u);
            right[h + i] = product(&a.spring_seen, &x);
        }
        let Some(found) = dense(matrix, right) else {
            return Ok(None);
        };
        let mut work = 0.0;
        for (j, a) in self.0.iter().enumerate() {
            for (e, x) in x.iter_mut().enumerate() {
                *x += found[h + j] * kept.springs[j][e] - found[j] * kept.rows[j][e];
            }
            work -= found[j] * a.stiffness * times(&a.full, u);
        }
        Ok(Some((x, work)))
    }
}

impl Answers {
    /// Forgets them unless they are of the factor with the entries `contact`.
    pub(super) fn at(&mut self, contact: &[(usize, usize, f64)]) {
        let same = self.of.len() == contact.len()
            && self
                .of
                .iter()
                .zip(contact)
                .all(|(a, b)| (a.0, a.1, a.2.to_bits()) == (b.0, b.1, b.2.to_bits()));
        if !same {
            self.forget();
            self.of = contact.to_vec();
        }
    }

    /// Nothing is kept.
    pub(super) fn forget(&mut self) {
        *self = Answers::default();
    }
}

/// The solution of a small dense system by rows, `None` for a singular one.
fn dense(mut a: Vec<f64>, mut b: Vec<f64>) -> Option<Vec<f64>> {
    let n = b.len();
    for i in 0..n {
        let most = a[i * n..(i + 1) * n].iter().fold(0.0f64, |m, v| m.max(v.abs()));
        if !(most > 0.0 && most.is_finite()) {
            return None;
        }
        a[i * n..(i + 1) * n].iter_mut().for_each(|v| *v /= most);
        b[i] /= most;
    }
    for k in 0..n {
        let p = (k..n).max_by(|&i, &j| a[i * n + k].abs().total_cmp(&a[j * n + k].abs()))?;
        if a[p * n + k].abs() < 1e-11 {
            return None;
        }
        for c in 0..n {
            a.swap(k * n + c, p * n + c);
        }
        b.swap(k, p);
        for i in k + 1..n {
            let q = a[i * n + k] / a[k * n + k];
            for c in k..n {
                a[i * n + c] -= q * a[k * n + c];
            }
            b[i] -= q * b[k];
        }
    }
    for k in (0..n).rev() {
        let s: f64 = (k + 1..n).map(|c| a[k * n + c] * b[c]).sum();
        b[k] = (b[k] - s) / a[k * n + k];
    }
    Some(b)
}
