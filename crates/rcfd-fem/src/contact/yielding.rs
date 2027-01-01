//! F-1738 (ADR 1794): metal that yields in the contact solve of the linear body, over stages of loads and heat.
//!
//! The elastic stiffness `K` of the first stage stays. For the cells of a yielding material, and for those of a table over
//! temperature beside one, [`Metal`] adds the force `sum w B^T (s - D_0 e + s_h)` and the tangent `sum w B^T (C - D_0) B`:
//! `D_0` is the elasticity in `K`, `s` and `C` the stress and the consistent tangent of [`mat_j2::return_map`] at `e - e_h`,
//! and `s_h` the heat stress that the nodal loads of the load step contain (D1, D2). The state at the points is that at the
//! end of the load step before until the step is accepted (D4).
//!
//! In a cell of a yielding material of a half section `B` in `B^T s` and in the strain of the law has its volume part fitted
//! over the cell (ADR 1843 D10); that of `K` and `D_0` stays.

use super::friction::ContactState;
use super::*;
use crate::assemble::element_dofs;
use crate::element::element_for;
use crate::mat_j2;
use crate::mat_table::{constants_at, expansion_strain, interpolate, Constants};
use crate::material::{apply, isotropic_elasticity};
use crate::model::PlasticStrain;
use crate::thermal::{point_temperature_change, temperature_field};
use rayon::prelude::*;

/// A property as a number or over temperature.
#[derive(Debug, Clone, PartialEq)]
pub struct Curve {
    temperatures: Vec<f64>,
    values: Vec<f64>,
}

impl Curve {
    /// The same value at every temperature.
    pub fn constant(value: f64) -> Curve {
        Curve {
            temperatures: Vec::new(),
            values: vec![value],
        }
    }
    /// Linear between the entries; a temperature outside is refused in the solve.
    pub fn table(temperatures: Vec<f64>, values: Vec<f64>) -> Curve {
        Curve { temperatures, values }
    }
    fn at(&self, t: f64) -> Result<f64> {
        match self.values[..] {
            [v] => Ok(v),
            _ => interpolate(&self.temperatures, &self.values, t),
        }
    }
    fn check(&self, key: &'static str, smallest: f64) -> Result<()> {
        let n = self.temperatures.len();
        let rising = self.temperatures.windows(2).all(|w| w[0] < w[1]);
        let long = self.values.len() == n && n >= 2 || self.values.len() == 1 && n == 0;
        let good = |v: &f64| *v >= smallest && v.is_finite();
        if long && rising && self.values.iter().all(good) {
            return Ok(());
        }
        Err(FemError::InvalidValue {
            key,
            reason: format!(
                "{:?} over {:?}: one value, or one for each of at least 2 rising temperatures, none below {smallest:e}",
                self.values, self.temperatures
            ),
        })
    }
}

/// How the metal hardens (ADR 1794 D3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hardening {
    /// The yield strength grows with the plastic strain, in both directions.
    Isotropic,
    /// The range between yielding in one direction and in the other stays and moves along.
    Kinematic,
}

/// When and how a material yields (von Mises).
#[derive(Debug, Clone, PartialEq)]
pub struct Law {
    /// The yield strength, Pa.
    pub strength: Curve,
    /// The slope of the stress over the plastic strain, Pa; 0 for none.
    pub hardening: Curve,
    /// The rule of the hardening.
    pub rule: Hardening,
}

/// The state at the points of the cells that [`Metal`] looks at, cell by cell.
#[derive(Debug, Clone, PartialEq)]
struct Points {
    /// The states of [`mat_j2`].
    state: Vec<[f64; mat_j2::STATE_SIZE]>,
    temperature: Vec<f64>,
    /// The heat stress that the nodal loads contain, Pa.
    heat: Vec<[f64; 6]>,
}

/// What yielded in a solve.
#[derive(Debug, Clone, PartialEq)]
pub struct Yielded {
    /// The plastic strain at the end, for [`SolidModel::set_plastic_strain`].
    pub plastic: PlasticStrain,
    /// The cell of each point that can yield.
    pub cells: Vec<usize>,
    /// Its place.
    pub positions: Vec<Vec3>,
    /// Its volume, m^3.
    pub volumes: Vec<f64>,
    /// The equivalent plastic strain of these points at the end of each stage.
    pub stages: Vec<Vec<f64>>,
    /// That from which the first stage began.
    pub before: Vec<f64>,
    end: Points,
}

/// A solve with [`solve_stages`].
#[derive(Debug, Clone, PartialEq)]
pub struct Solved {
    /// The contact solve.
    pub contact: ContactResult,
    /// What yielded.
    pub yielded: Yielded,
}

/// The contact solve over a path of loads with metal that yields: `laws` holds the place of a material in
/// [`SolidModel::materials`] and its law. It goes on from `start`, or from the body without load; then an overlap at the
/// start is put on in equal shares over the load steps of the first stage (D6). With `unloaded` the loads that `start` bears
/// are taken as none, as after a tightening. Refused: a stage without a step, stages that differ in more than their loads
/// and values, options that keep the state or have the total Lagrangian body, a law of a material that is not isotropic, and
/// cells of another formulation than the usual one.
pub fn solve_stages(
    stages: &[Stage],
    pairs: &[ContactPair],
    options: &ContactOptions,
    laws: &[(usize, Law)],
    start: Option<&Solved>,
    unloaded: bool,
) -> Result<Solved> {
    let state: Option<ContactState> = start.map(|s| {
        let mut end = s.contact.end.clone();
        if unloaded {
            end.load.fill(0.0);
        }
        end
    });
    friction::check_stages(stages, options)?;
    if options.keep.is_on() {
        return Err(FemError::InvalidValue {
            key: "keep",
            reason: "the state of a solve with metal that yields is not kept".into(),
        });
    }
    let mut metal = Metal::new(stages, laws)?;
    if let Some(s) = start {
        metal.resume(&s.yielded, unloaded)?;
    }
    let contact = drive_with(stages, pairs, options, state.as_ref(), &[], Some(&mut metal))?;
    Ok(Solved {
        contact,
        yielded: metal.yielded(),
    })
}

/// A cell, with its points from `first` on and their gradients from `gradients` on.
struct Cell {
    element: usize,
    material: usize,
    law: Option<usize>,
    equations: Vec<usize>,
    first: usize,
    points: usize,
    gradients: usize,
    /// Where the gains of [`Metal::fits`] begin, in a cell with a fit.
    fit: Option<usize>,
}

/// What a point is made of in a load step.
#[derive(Clone, Copy, Default)]
struct Now {
    e: f64,
    nu: f64,
    /// The heat strain in each direction.
    heat: f64,
    strength: f64,
    isotropic: f64,
    kinematic: f64,
}

/// The cells that [`solve_stages`] evaluates itself.
pub(super) struct Metal {
    laws: Vec<Law>,
    cells: Vec<Cell>,
    gradients: Vec<Vec3>,
    /// What the gradients gain in the volume change (ADR 1843 D10), laid out as they are; only in a half section.
    fits: Vec<Vec3>,
    shapes: Vec<f64>,
    volumes: Vec<f64>,
    positions: Vec<Vec3>,
    /// `E` and `nu` in the stiffness.
    base: Vec<(f64, f64)>,
    /// The temperature without heat strain; `None` in a case without a temperature.
    reference: Option<f64>,
    n_elements: usize,
    committed: Points,
    before: Vec<f64>,
    /// Temperature and heat stress at the start and at the end of the stage.
    from: (Vec<f64>, Vec<[f64; 6]>),
    to: (Vec<f64>, Vec<[f64; 6]>),
    now: Vec<Now>,
    ends: Vec<Vec<f64>>,
}

/// The strain (Voigt, engineering shear) of the nodal displacements `u` with the gradients `g`.
fn strain(g: &[Vec3], u: &[f64]) -> [f64; 6] {
    let mut e = [0.0; 6];
    for (g, u) in g.iter().zip(u.chunks(3)) {
        for c in 0..3 {
            e[c] += g[c] * u[c];
        }
        e[3] += g[1] * u[0] + g[0] * u[1];
        e[4] += g[2] * u[1] + g[1] * u[2];
        e[5] += g[2] * u[0] + g[0] * u[2];
    }
    e
}

/// The strain `e` with its volume change fitted over the cell: a third of `sum d_a . u_a` more in each direction.
fn fitted(e: &[f64; 6], gains: &[Vec3], u: &[f64]) -> [f64; 6] {
    let more: f64 = gains
        .iter()
        .zip(u.chunks(3))
        .map(|(d, u)| dot(*d, [u[0], u[1], u[2]]))
        .sum();
    std::array::from_fn(|k| {
        if k < 3 && !gains.is_empty() {
            e[k] + more / 3.0
        } else {
            e[k]
        }
    })
}

/// `B_a^T s` of a node with the gradient `g`.
fn node_force(g: &Vec3, s: &[f64; 6]) -> Vec3 {
    [
        g[0] * s[0] + g[1] * s[3] + g[2] * s[5],
        g[1] * s[1] + g[0] * s[3] + g[2] * s[4],
        g[2] * s[2] + g[1] * s[4] + g[0] * s[5],
    ]
}

/// The elastic constants of an isotropic material at `t`.
fn elastic(material: &Material, t: f64) -> Result<(f64, f64)> {
    let refuse = || FemError::InvalidValue {
        key: "material",
        reason: format!(
            "a {} material beside metal that yields: isotropic ones alone",
            material.name()
        ),
    };
    match material {
        Material::IsotropicElastic { e, nu, .. } => Ok((*e, *nu)),
        Material::Tabulated { .. } => match constants_at(material, t)? {
            Constants::Isotropic(e, nu) => Ok((e, nu)),
            _ => Err(refuse()),
        },
        _ => Err(refuse()),
    }
}

/// What a cell adds: its force, and its tangent if it differs from that of the stiffness.
type Added = (Vec<f64>, Option<Vec<f64>>);

impl Metal {
    fn new(stages: &[Stage], laws: &[(usize, Law)]) -> Result<Metal> {
        let model = stages[0].model;
        for (m, law) in laws {
            law.strength.check("yield_strength", f64::MIN_POSITIVE)?;
            law.hardening.check("hardening", 0.0)?;
            if *m >= model.materials().len() {
                return Err(FemError::InvalidValue {
                    key: "material",
                    reason: format!("a law for material {m} of {}", model.materials().len()),
                });
            }
        }
        let mut reference = None;
        for s in stages {
            reference = reference.or(temperature_field(s.model)?.map(|(_, r)| r));
        }
        let tables = laws
            .iter()
            .any(|(_, l)| !(l.strength.temperatures.is_empty() && l.hardening.temperatures.is_empty()));
        if tables && reference.is_none() {
            return Err(FemError::InvalidValue {
                key: "temperature",
                reason: "a strength over temperature needs a temperature".into(),
            });
        }
        let (mesh, dofs) = (model.mesh(), model.dof_map());
        let mut metal = Metal {
            laws: laws.iter().map(|(_, l)| l.clone()).collect(),
            cells: Vec::new(),
            gradients: Vec::new(),
            fits: Vec::new(),
            shapes: Vec::new(),
            volumes: Vec::new(),
            positions: Vec::new(),
            base: Vec::new(),
            reference,
            n_elements: mesh.n_elements(),
            committed: Points {
                state: Vec::new(),
                temperature: Vec::new(),
                heat: Vec::new(),
            },
            before: Vec::new(),
            from: Default::default(),
            to: Default::default(),
            now: Vec::new(),
            ends: Vec::new(),
        };
        for (e, material) in model.material_indices()?.into_iter().enumerate() {
            let law = laws.iter().position(|(m, _)| *m == material);
            let own = &model.materials()[material].1;
            if law.is_none() && !matches!(own, Material::Tabulated { .. }) {
                continue;
            }
            let located = |source: FemError| FemError::Element {
                element: e,
                source: Box::new(source),
            };
            let kind = mesh.element_kind(e);
            if crate::geometric_struct::is_structural(kind) || crate::hex8x::opted(mesh, e).is_some() {
                return Err(located(FemError::InvalidValue {
                    key: "material",
                    reason: "metal that yields takes solid cells of the usual formulation".into(),
                }));
            }
            let element = element_for(kind);
            let nodes = mesh.element_nodes(e);
            let coords: Vec<Vec3> = nodes.iter().map(|&n| mesh.nodes()[n]).collect();
            let (first, gradients) = (metal.volumes.len(), metal.gradients.len());
            let points = element
                .integration_points(&coords, element.stiffness_rule())
                .map_err(located)?;
            let fit = match mesh.half_section().filter(|_| law.is_some()) {
                Some(half) => {
                    let begin = metal.fits.len();
                    metal.fits.extend(half.volume_fit(kind, &points).map_err(located)?);
                    Some(begin)
                }
                None => None,
            };
            for ip in &points {
                metal.gradients.extend(&ip.geometry.grad);
                metal.shapes.extend(&ip.geometry.n);
                metal.volumes.push(ip.weight);
                metal.positions.push(ip.geometry.x);
            }
            metal.cells.push(Cell {
                element: e,
                material,
                law,
                equations: element_dofs(&dofs, nodes),
                first,
                points: points.len(),
                gradients,
                fit,
            });
        }
        let n = metal.volumes.len();
        metal.committed = Points {
            state: vec![[0.0; mat_j2::STATE_SIZE]; n],
            temperature: vec![reference.unwrap_or(0.0); n],
            heat: vec![[0.0; 6]; n],
        };
        metal.before = vec![0.0; n];
        metal.now = vec![Now::default(); n];
        // the stiffness is that of the temperatures at the end of the first stage
        let (at_first, _) = metal.heat_of(model)?;
        for c in &metal.cells {
            for q in c.first..c.first + c.points {
                metal.base.push(elastic(&model.materials()[c.material].1, at_first[q])?);
            }
        }
        Ok(metal)
    }

    fn resume(&mut self, start: &Yielded, unloaded: bool) -> Result<()> {
        let (expected, found) = (self.volumes.len(), start.end.state.len());
        if expected != found {
            return Err(FemError::FieldLength {
                key: "start states",
                expected,
                found,
            });
        }
        self.committed = start.end.clone();
        if unloaded {
            self.committed.heat.fill([0.0; 6]);
        }
        self.before = self.committed.state.iter().map(|s| s[12]).collect();
        Ok(())
    }

    /// The gradients of point `q` of cell `c`, with its place among all points.
    fn point<'a>(&'a self, c: &Cell, q: usize) -> (usize, &'a [Vec3]) {
        let n = c.equations.len() / 3;
        let at = c.gradients + q * n;
        (c.first + q, &self.gradients[at..at + n])
    }

    /// The gains of the gradients of point `q` of cell `c` in the volume change; empty in a cell without a fit.
    fn gains(&self, c: &Cell, q: usize) -> &[Vec3] {
        let n = c.equations.len() / 3;
        c.fit.map_or(&[], |f| &self.fits[f + q * n..f + (q + 1) * n])
    }

    /// The heat strain of `material` at `t`.
    fn heat_strain(&self, material: &Material, t: f64) -> Result<f64> {
        let Some(reference) = self.reference else {
            return Ok(0.0);
        };
        match material {
            Material::Tabulated { .. } => Ok(expansion_strain(material, reference, t, t - reference)?[0]),
            _ => Ok(material.expansion() * (t - reference)),
        }
    }

    /// The temperatures at the points at the end of a stage with `model`, and the heat stress in its nodal loads.
    fn heat_of(&self, model: &SolidModel) -> Result<(Vec<f64>, Vec<[f64; 6]>)> {
        let n = self.volumes.len();
        let mut out = (vec![self.reference.unwrap_or(0.0); n], vec![[0.0; 6]; n]);
        let Some((nodal, reference)) = temperature_field(model)? else {
            return Ok(out);
        };
        for c in &self.cells {
            let material = &model.materials()[c.material].1;
            let changes: Vec<f64> = (model.mesh().element_nodes(c.element).iter())
                .map(|&k| nodal[k] - reference)
                .collect();
            for q in 0..c.points {
                let at = c.gradients + q * changes.len();
                let t = reference + point_temperature_change(&self.shapes[at..at + changes.len()], &changes);
                let heat = || -> Result<[f64; 6]> {
                    let (e, nu) = elastic(material, t)?;
                    let h = self.heat_strain(material, t)?;
                    Ok(apply(&isotropic_elasticity(e, nu), &[h, h, h, 0.0, 0.0, 0.0]))
                };
                out.0[c.first + q] = t;
                out.1[c.first + q] = heat().map_err(|source| FemError::Element {
                    element: c.element,
                    source: Box::new(source),
                })?;
            }
        }
        Ok(out)
    }

    /// The way to the end of a stage begins.
    pub(super) fn begin_stage(&mut self, model: &SolidModel) -> Result<()> {
        self.from = (self.committed.temperature.clone(), self.committed.heat.clone());
        self.to = self.heat_of(model)?;
        Ok(())
    }

    /// The load step to the share `lf` of the stage begins; at its end the values are those of the stage bit for bit.
    pub(super) fn begin_step(&mut self, model: &SolidModel, lf: f64) -> Result<()> {
        let between = |a: f64, b: f64| if lf == 1.0 { b } else { a + lf * (b - a) };
        for q in 0..self.volumes.len() {
            self.committed.temperature[q] = between(self.from.0[q], self.to.0[q]);
            self.committed.heat[q] = std::array::from_fn(|k| between(self.from.1[q][k], self.to.1[q][k]));
        }
        for c in &self.cells {
            let material = &model.materials()[c.material].1;
            for q in c.first..c.first + c.points {
                let t = self.committed.temperature[q];
                let of = || -> Result<Now> {
                    let (e, nu) = elastic(material, t)?;
                    let mut now = Now {
                        e,
                        nu,
                        heat: self.heat_strain(material, t)?,
                        ..Now::default()
                    };
                    if let Some(l) = c.law.map(|l| &self.laws[l]) {
                        now.strength = l.strength.at(t)?;
                        let h = l.hardening.at(t)?;
                        match l.rule {
                            Hardening::Isotropic => now.isotropic = h,
                            Hardening::Kinematic => now.kinematic = h,
                        }
                    }
                    Ok(now)
                };
                self.now[q] = of().map_err(|source| FemError::Element {
                    element: c.element,
                    source: Box::new(source),
                })?;
            }
        }
        Ok(())
    }

    /// Stress, tangent and state of point `q` at the strain `e`, and whether the tangent is that of the stiffness.
    fn at(&self, law: bool, q: usize, e: &[f64; 6]) -> Result<(mat_j2::Update, bool)> {
        let n = &self.now[q];
        let mut free = *e;
        free[..3].iter_mut().for_each(|v| *v -= n.heat);
        let mut state = self.committed.state[q];
        let same = (n.e, n.nu) == self.base[q];
        if !law {
            let tangent = isotropic_elasticity(n.e, n.nu);
            let update = mat_j2::Update {
                stress: apply(&tangent, &free),
                tangent,
                state,
                plastic: false,
            };
            return Ok((update, same));
        }
        // D3: the back stress is that of the plastic strain at this temperature
        for k in 0..6 {
            let tensor = if k < 3 { state[k] } else { 0.5 * state[k] };
            state[6 + k] = 2.0 / 3.0 * n.kinematic * tensor;
        }
        let u = mat_j2::return_map(n.e, n.nu, n.strength, n.isotropic, n.kinematic, &free, &state)?;
        let same = same && !u.plastic;
        Ok((u, same))
    }

    fn cell(&self, c: &Cell, u: &[f64], tangent: bool) -> Result<Added> {
        let own: Vec<f64> = c.equations.iter().map(|&q| u[q]).collect();
        let size = own.len();
        let mut force = vec![0.0; size];
        let mut matrix: Option<Vec<f64>> = None;
        for q in 0..c.points {
            let (at, g) = self.point(c, q);
            let w = self.volumes[at];
            let e = strain(g, &own);
            let base = isotropic_elasticity(self.base[at].0, self.base[at].1);
            let elastic = apply(&base, &e);
            let gains = self.gains(c, q);
            let (now, same) = self.at(c.law.is_some(), at, &fitted(&e, gains, &own))?;
            let heat = &self.committed.heat[at];
            let s: [f64; 6] = std::array::from_fn(|k| w * (now.stress[k] - elastic[k] + heat[k]));
            for (f, g) in force.chunks_mut(3).zip(g) {
                let of = node_force(g, &s);
                (0..3).for_each(|k| f[k] += of[k]);
            }
            let mean = w * (now.stress[0] + now.stress[1] + now.stress[2]) / 3.0;
            for (f, d) in force.chunks_mut(3).zip(gains) {
                (0..3).for_each(|k| f[k] += mean * d[k]);
            }
            if !tangent || same && gains.is_empty() {
                continue;
            }
            let m = matrix.get_or_insert_with(|| vec![0.0; size * size]);
            for (b, gb) in g.iter().enumerate() {
                for k in 0..3 {
                    let mut unit = [0.0; 3];
                    unit[k] = w;
                    let e = strain(&[*gb], &unit);
                    if let Some(d) = gains.get(b) {
                        let all = apply(&now.tangent, &fitted(&e, &[*d], &unit));
                        let less = apply(&base, &e);
                        let s: [f64; 6] = std::array::from_fn(|i| all[i] - less[i]);
                        let mean = (all[0] + all[1] + all[2]) / 3.0;
                        for (a, (ga, da)) in g.iter().zip(gains).enumerate() {
                            let f = node_force(ga, &s);
                            (0..3).for_each(|r| m[(3 * a + r) * size + 3 * b + k] += f[r] + mean * da[r]);
                        }
                        continue;
                    }
                    let s: [f64; 6] =
                        std::array::from_fn(|i| (0..6).map(|j| (now.tangent[i][j] - base[i][j]) * e[j]).sum());
                    for (a, ga) in g.iter().enumerate() {
                        let f = node_force(ga, &s);
                        (0..3).for_each(|r| m[(3 * a + r) * size + 3 * b + k] += f[r]);
                    }
                }
            }
        }
        Ok((force, matrix))
    }

    /// Adds the force at `u` to `force`, and the tangent to `matrix`, which has the pattern of the stiffness. The sums go
    /// cell by cell in their order, whatever the number of threads.
    pub(super) fn add(&self, u: &[f64], force: &mut [f64], mut matrix: Option<&mut CsrMatrix>) -> Result<()> {
        for some in self.cells.chunks(2048) {
            let tangent = matrix.is_some();
            let all: Vec<Result<Added>> = some.par_iter().map(|c| self.cell(c, u, tangent)).collect();
            for (c, added) in some.iter().zip(all) {
                let (f, m) = added.map_err(|source| FemError::Element {
                    element: c.element,
                    source: Box::new(source),
                })?;
                c.equations.iter().zip(&f).for_each(|(&q, f)| force[q] += f);
                let (Some(k), Some(m)) = (matrix.as_deref_mut(), m) else {
                    continue;
                };
                for (&r, row) in c.equations.iter().zip(m.chunks(f.len())) {
                    let (begin, end) = (k.row_ptr[r], k.row_ptr[r + 1]);
                    for (col, v) in c.equations.iter().zip(row) {
                        let at = k.col[begin..end]
                            .binary_search(col)
                            .expect("in the stiffness of the cell");
                        k.val[begin + at] += v;
                    }
                }
            }
        }
        Ok(())
    }

    /// Takes over the state at `u`: the load step is accepted.
    pub(super) fn commit(&mut self, u: &[f64]) -> Result<()> {
        let of = |c: &Cell| -> Result<Vec<[f64; mat_j2::STATE_SIZE]>> {
            let own: Vec<f64> = c.equations.iter().map(|&q| u[q]).collect();
            let at = |q| {
                let (at, g) = self.point(c, q);
                let e = fitted(&strain(g, &own), self.gains(c, q), &own);
                Ok(self.at(c.law.is_some(), at, &e)?.0.state)
            };
            (0..c.points).map(at).collect()
        };
        let states: Vec<_> = self.cells.par_iter().map(of).collect::<Result<_>>()?;
        self.committed.state = states.into_iter().flatten().collect();
        Ok(())
    }

    pub(super) fn end_stage(&mut self) {
        self.ends.push(self.committed.state.iter().map(|s| s[12]).collect());
    }

    /// What a failed solve says: the plastic strain so far, and what to do.
    pub(super) fn told(&self, stage: usize, share: f64) -> String {
        let largest = self.committed.state.iter().map(|s| s[12]).fold(0.0, f64::max);
        format!(
            ". Metal may yield here: the share {share} of the loads of stage {stage} was reached with a plastic strain of up to \
             {largest:.2e}. Above the limit load, which a part without hardening can not bear, there is no solution; below it \
             more load steps help"
        )
    }

    fn yielded(self) -> Yielded {
        let mut first = vec![None; self.n_elements];
        let mut fitted = vec![false; self.n_elements];
        let mut cells = Vec::with_capacity(self.volumes.len());
        for c in &self.cells {
            first[c.element] = Some(c.first);
            fitted[c.element] = c.fit.is_some();
            cells.resize(cells.len() + c.points, c.element);
        }
        let strains = self.committed.state.iter().map(|s| mat_j2::plastic_strain(s)).collect();
        Yielded {
            plastic: PlasticStrain::new(first, strains, fitted),
            cells,
            positions: self.positions,
            volumes: self.volumes,
            stages: self.ends,
            before: self.before,
            end: self.committed,
        }
    }
}

#[cfg(test)]
mod tests {
    //! ADR 1794 (F-1738), F1: the tangent with contact, heat and yielding against central differences of the force.
    use super::*;
    use crate::builders::hex_box;
    use crate::model::Load;
    use crate::tie::assemble_parts;

    #[test]
    fn f1_the_tangent_is_the_slope_of_the_force() {
        let low = hex_box([0.0; 3], [0.02, 0.02, 0.01], [2, 2, 1]).unwrap();
        let top = hex_box([0.0, 0.0, 0.01], [0.02, 0.02, 0.01], [2, 2, 1]).unwrap();
        let mut model = SolidModel::new(assemble_parts(&[("low", &low), ("top", &top)]).unwrap());
        let base = Material::isotropic_elastic(7e10, 0.3, 2700.0, 2.3e-5).unwrap();
        let table = |m: &Material| {
            let columns = vec![("e".to_string(), vec![7e10, 5e10])];
            Material::tabulated(m.clone(), vec![300.0, 600.0], columns).unwrap()
        };
        model.add_material("low.all", table(&base)).unwrap();
        model.add_material("top.all", base).unwrap();
        let heat = model.mesh().nodes().iter().map(|x| 350.0 + 9e3 * x[0]).collect();
        model.add_load(Load::temperature(heat, 300.0)).unwrap();
        let law = |rule| Law {
            strength: Curve::table(vec![300.0, 600.0], vec![2e8, 1e8]),
            hardening: Curve::constant(3e9),
            rule,
        };
        let laws = [(0, law(Hardening::Kinematic)), (1, law(Hardening::Isotropic))];
        let stage = [Stage::new(&model, 2)];
        let mut metal = Metal::new(&stage, &laws).unwrap();
        metal.begin_stage(&model).unwrap();
        metal.begin_step(&model, 0.5).unwrap();
        let pair = ContactPair::new("top.zmin", Target::Surface("low.zmax".into()), 1e14);
        let options = ContactOptions::new(1, 1e-9);
        let set = ContactSet::new(&model, &[pair], &options).unwrap();
        let n = model.dof_map().n_equations();
        // a pattern of numbers, large enough to yield and pressing the bodies into each other
        let some = |q: usize, k: usize| ((q * k + 7) % 23) as f64 / 23.0 - 0.5;
        let half = n / 2;
        let u: Vec<f64> = (0..n)
            .map(|q| 1e-4 * some(q, 11) - if q >= half && q % 3 == 2 { 1.2e-4 } else { 0.0 })
            .collect();
        metal.commit(&u.iter().map(|v| 0.6 * v).collect::<Vec<_>>()).unwrap();
        metal.begin_step(&model, 1.0).unwrap();
        let k = stiffness_with_materials(&model, None).unwrap();
        let force = |u: &[f64]| {
            let mut f = vec![0.0; n];
            k.matvec(u, &mut f);
            metal.add(u, &mut f, None).unwrap();
            set.add(u, 1.0, &mut f, &mut Vec::new()).unwrap();
            f
        };
        let mut tangent = k.clone();
        metal.add(&u, &mut vec![0.0; n], Some(&mut tangent)).unwrap();
        let mut trip = Vec::new();
        set.add(&u, 1.0, &mut vec![0.0; n], &mut trip).unwrap();
        assert!(!trip.is_empty(), "no contact");
        add_triplets(&mut tangent, &trip);
        let plastic = (metal.committed.state.iter()).filter(|s| s[12] > 0.0).count();
        assert!(plastic * 2 > metal.volumes.len(), "{plastic} points yield");
        let mut worst = 0.0f64;
        for d in 0..6 {
            let v: Vec<f64> = (0..n).map(|q| some(q, 5 + 2 * d)).collect();
            let h = 1e-10;
            let at = |s: f64| force(&u.iter().zip(&v).map(|(a, b)| a + s * h * b).collect::<Vec<_>>());
            let (up, down) = (at(1.0), at(-1.0));
            let mut slope = vec![0.0; n];
            tangent.matvec(&v, &mut slope);
            let off: Vec<f64> = (0..n).map(|q| (up[q] - down[q]) / (2.0 * h) - slope[q]).collect();
            worst = worst.max(norm2(off.into_iter()) / norm2(slope.into_iter()));
        }
        println!("F1: {worst:.3e} (limit <= 1e-6)");
        assert!(worst <= 1e-6, "{worst:e}");
    }
}
