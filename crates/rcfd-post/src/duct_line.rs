//! Total pressure along a duct (F-1733, ADR 1789): a row of cuts square to a line that the user gives, and through each the
//! flow and the total pressure weighted with it. The line is a smooth curve through the user's points ([`Curve`]); a cut is
//! the part of a plane that holds the place on the line, or lies round it where a solid part is in the duct
//! ([`crate::section::duct_section`]).

use crate::derived::{total_pressure_incompressible, total_pressure_isentropic};
use crate::section::{duct_section, Section};
use rcfd_core::vec3::{self, Vec3};
use rcfd_core::{cancel, Error, Result};
use rcfd_fv::cosim::symmetric_eigen;
use rcfd_fv::point_fit::neighbours;
use rcfd_mesh::Mesh;
use std::collections::HashMap;

/// Most cuts of one line.
pub const MAX_CUTS: usize = 50;
/// The first and the last cut lie this part of the length inside the ends: a plane on the end face of a mesh has cells on
/// one side only.
const INSIDE: f64 = 1e-6;
/// A place this part of the mesh's size off its section is not on it.
const OFF: f64 = 1e-6;
/// The least net flow, as a part of the flow both ways, that has a mean (as in [`crate::section`]).
const NET: f64 = 1e-12;
/// A direction in which the cells around a cell are spread less than this part of the most (as squares of the distances, each
/// over the cell's own) has no slope: the thin direction of a mesh of one layer.
const FLAT: f64 = 1e-6;
/// Below this part the cells across the faces are too few to fit a slope to.
const POOR: f64 = 0.1;
/// Steps in which the length of a piece of the curve is measured.
const STEPS: usize = 64;

/// A smooth curve through points: on each piece a cubic; the direction at an inner point is that of its two chords, each
/// weighted with the length of the other, and at an end that of the chord mirrored from its other point.
#[derive(Debug, Clone)]
pub struct Curve {
    points: Vec<Vec3>,
    directions: Vec<Vec3>,
    chords: Vec<f64>,
    /// The length up to each step of each piece.
    lengths: Vec<f64>,
}

fn unit(a: Vec3) -> Vec3 {
    vec3::scale(a, 1.0 / vec3::norm(a))
}

impl Curve {
    /// The curve through at least two points; neighbours must differ, and the line must not turn back on itself.
    pub fn new(points: &[Vec3]) -> Result<Curve> {
        let bad = |why: String| Err(Error::Other(why));
        if points.len() < 2 {
            return bad("a line has at least two points".into());
        }
        let steps: Vec<Vec3> = points.windows(2).map(|p| vec3::sub(p[1], p[0])).collect();
        let chords: Vec<f64> = steps.iter().map(|d| vec3::norm(*d)).collect();
        if let Some(i) = chords.iter().position(|l| !(l.is_finite() && *l > 0.0)) {
            return bad(format!(
                "the points {} and {} of the line are the same place",
                i + 1,
                i + 2
            ));
        }
        let along: Vec<Vec3> = steps.iter().map(|d| unit(*d)).collect();
        let last = points.len() - 1;
        let mut directions = vec![along[0]; points.len()];
        for i in 1..last {
            let d = vec3::add(
                vec3::scale(along[i - 1], chords[i]),
                vec3::scale(along[i], chords[i - 1]),
            );
            if vec3::norm(d) <= 1e-6 * (chords[i - 1] + chords[i]) {
                return bad(format!("the line turns back at its point {}", i + 1));
            }
            directions[i] = unit(d);
        }
        let mirrored = |e: Vec3, d: Vec3| unit(vec3::sub(vec3::scale(e, 2.0 * vec3::dot(e, d)), d));
        if last > 1 {
            directions[0] = mirrored(along[0], directions[1]);
            directions[last] = mirrored(along[last - 1], directions[last - 1]);
        } else {
            directions[last] = along[0];
        }
        let mut c = Curve {
            points: points.to_vec(),
            directions,
            chords,
            lengths: vec![0.0],
        };
        let mut length = 0.0;
        for i in 0..last {
            for k in 0..STEPS {
                let speed = |t: f64| vec3::norm(c.on(i, (k as f64 + t) / STEPS as f64).1);
                length += (speed(0.0) + 4.0 * speed(0.5) + speed(1.0)) / (6.0 * STEPS as f64);
                c.lengths.push(length);
            }
        }
        Ok(c)
    }

    /// Place and derivative on piece `i` at `t` from 0 to 1.
    fn on(&self, i: usize, t: f64) -> (Vec3, Vec3) {
        let (p0, p1) = (self.points[i], self.points[i + 1]);
        let m0 = vec3::scale(self.directions[i], self.chords[i]);
        let m1 = vec3::scale(self.directions[i + 1], self.chords[i]);
        let sum = |w: [f64; 4]| [0, 1, 2].map(|k| w[0] * p0[k] + w[1] * m0[k] + w[2] * p1[k] + w[3] * m1[k]);
        let (t2, t3) = (t * t, t * t * t);
        (
            sum([
                2.0 * t3 - 3.0 * t2 + 1.0,
                t3 - 2.0 * t2 + t,
                3.0 * t2 - 2.0 * t3,
                t3 - t2,
            ]),
            sum([
                6.0 * t2 - 6.0 * t,
                3.0 * t2 - 4.0 * t + 1.0,
                6.0 * t - 6.0 * t2,
                3.0 * t2 - 2.0 * t,
            ]),
        )
    }

    /// Its length.
    pub fn length(&self) -> f64 {
        self.lengths[self.lengths.len() - 1]
    }

    /// The place at the length `s` from its start and the direction of the curve there.
    pub fn at(&self, s: f64) -> (Vec3, Vec3) {
        let k = self
            .lengths
            .partition_point(|l| *l <= s)
            .clamp(1, self.lengths.len() - 1)
            - 1;
        let part = ((s - self.lengths[k]) / (self.lengths[k + 1] - self.lengths[k])).clamp(0.0, 1.0);
        let (p, d) = self.on(k / STEPS, ((k % STEPS) as f64 + part) / STEPS as f64);
        (p, unit(d))
    }
}

/// How the total pressure and the density follow from the fields of a run.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Relation {
    /// One density [kg/m^3]; the pressure field is divided by it, as the solver has it.
    Constant {
        /// The density.
        rho: f64,
    },
    /// An ideal gas with constant specific heats; the pressure field is absolute [Pa].
    IdealGas {
        /// Ratio of the specific heats.
        gamma: f64,
        /// Gas constant [J/(kg K)].
        gas_constant: f64,
    },
}

/// The fields of a run, one value for each cell.
#[derive(Debug, Clone)]
pub struct Fields {
    /// Velocity [m/s].
    pub u: Vec<Vec3>,
    /// The pressure that the [`Relation`] takes.
    pub p: Vec<f64>,
    /// Temperature [K], for a gas.
    pub t: Option<Vec<f64>>,
}

/// What the value at a point of a cut is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Values {
    /// The cell's own value.
    Cell,
    /// The cell's value and its gradient times the way from its centre.
    Linear,
}

/// The flow and the total pressure of one cut.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Through {
    /// Area [m^2].
    pub area: f64,
    /// How many separate parts the plane's whole cut has.
    pub parts: usize,
    /// How many of them are one duct with the line, split by a solid part in it, and count here.
    pub taken: usize,
    /// How far the place on the line is from the gas [m]: 0 in the gas, more where the line runs through a solid part.
    pub away: f64,
    /// Mass flow along the line [kg/s].
    pub out: f64,
    /// Mass flow against it, not negative.
    pub back: f64,
    /// Total pressure weighted with the mass flow [Pa]; `None` when the net flow is zero but for rounding.
    pub p_total: Option<f64>,
}

impl Through {
    /// The net mass flow along the line.
    pub fn net(&self) -> f64 {
        self.out - self.back
    }

    /// The smaller of the two flows over the larger.
    pub fn back_share(&self) -> f64 {
        let most = self.out.max(self.back);
        if most > 0.0 {
            self.out.min(self.back) / most
        } else {
            0.0
        }
    }
}

/// One cut of a line.
#[derive(Debug, Clone, PartialEq)]
pub struct Cut {
    /// Its place along the line [m].
    pub s: f64,
    /// The place.
    pub point: Vec3,
    /// The direction of the line there.
    pub normal: Vec3,
    /// What goes through it, or why there is nothing.
    pub through: std::result::Result<Through, String>,
}

/// The `n` cuts (2 to [`MAX_CUTS`]) of `mesh` at equal steps along `line`.
pub fn cuts(mesh: &Mesh, f: &Fields, relation: Relation, line: &Curve, n: usize, values: Values) -> Result<Vec<Cut>> {
    cuts_seen(mesh, f, relation, line, n, values, &mut |_, _, _| ())
}

/// What is shown a cut: its number, its place and normal, and its section.
pub type See<'a> = &'a mut dyn FnMut(usize, (Vec3, Vec3), &Section);

/// [`cuts`], which shows each cut that has a value to `see`: its number from 0 on, its place and normal, and its section.
pub fn cuts_seen(
    mesh: &Mesh,
    f: &Fields,
    relation: Relation,
    line: &Curve,
    n: usize,
    values: Values,
    see: See,
) -> Result<Vec<Cut>> {
    let bad = |why: String| Err(Error::Other(why));
    if !(2..=MAX_CUTS).contains(&n) {
        return bad(format!("a line has 2 to {MAX_CUTS} cuts, not {n}"));
    }
    let gas = matches!(relation, Relation::IdealGas { .. });
    if gas && f.t.is_none() {
        return bad("the total pressure of a gas needs its temperature".into());
    }
    let component = |k: usize| f.u.iter().map(|u| u[k]).collect::<Vec<f64>>();
    let mut fields = vec![f.p.clone(), component(0), component(1), component(2)];
    fields.extend(f.t.clone().filter(|_| gas));
    if fields.iter().any(|v| v.len() != mesh.n_cells()) {
        return bad("a field has not one value for each cell".into());
    }
    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for p in mesh.points() {
        for k in 0..3 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    let off = OFF * vec3::norm(vec3::sub(hi, lo));
    let length = line.length();
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        cancel::point();
        let part = (i as f64 / (n - 1) as f64).clamp(INSIDE, 1.0 - INSIDE);
        let s = part * length;
        let (point, normal) = line.at(s);
        let through = match duct_section(mesh, point, normal)? {
            None => Err("the plane across the line meets no cell here".to_string()),
            Some(cut) if cut.away > off && !cut.surrounds(point, normal) => Err(format!(
                "the line is outside the duct here, {:.3e} m from the nearest cut",
                cut.away
            )),
            Some(cut) => {
                let mut t = flow(mesh, &fields, values, relation, &cut);
                t.away = if cut.away > off { cut.away } else { 0.0 };
                if [t.out, t.back, t.p_total.unwrap_or(0.0)].iter().all(|x| x.is_finite()) {
                    see(i, (point, normal), &cut);
                    Ok(t)
                } else {
                    Err("a value of the run is not a finite number here".to_string())
                }
            }
        };
        out.push(Cut {
            s,
            point,
            normal,
            through,
        });
    }
    Ok(out)
}

/// The slope of each field in cell `c` by [`fit`], exact for linear fields: over the cells across its faces, and where those lie
/// nearly in one plane with it, as beside a tetrahedron at an edge of the duct, over all cells that share a point with it.
fn slopes(mesh: &Mesh, fields: &[Vec<f64>], c: usize) -> Vec<Vec3> {
    let near = fit(mesh, fields, c, mesh.cell_neighbours(c), POOR);
    near.unwrap_or_else(|| {
        let all = neighbours(mesh, c).into_iter().map(|o| o as usize);
        fit(mesh, fields, c, all, 0.0).unwrap_or_else(|| vec![vec3::ZERO; fields.len()])
    })
}

/// Least squares over the cells `around`, each weighted with the inverse square of its distance. `None` when the cells are
/// spread in some direction less than `least` of the most.
fn fit(
    mesh: &Mesh,
    fields: &[Vec<f64>],
    c: usize,
    around: impl IntoIterator<Item = usize>,
    least: f64,
) -> Option<Vec<Vec3>> {
    let centre = mesh.cell_centres();
    let mut m = [[0.0; 3]; 3];
    let mut rhs = vec![[0.0; 3]; fields.len()];
    for o in around {
        let d = vec3::sub(centre[o], centre[c]);
        let w = 1.0 / vec3::dot(d, d);
        for i in 0..3 {
            for j in 0..3 {
                m[i][j] += w * d[i] * d[j];
            }
            for (r, v) in rhs.iter_mut().zip(fields) {
                r[i] += w * d[i] * (v[o] - v[c]);
            }
        }
    }
    let (size, way) = symmetric_eigen(m);
    let most = size[0].max(size[1]).max(size[2]);
    if size.iter().any(|s| *s < least * most) {
        return None;
    }
    let mut out = vec![vec3::ZERO; fields.len()];
    for k in (0..3).filter(|&k| size[k] > FLAT * most) {
        let e = [way[0][k], way[1][k], way[2][k]];
        for (g, r) in out.iter_mut().zip(&rhs) {
            *g = vec3::add(*g, vec3::scale(e, vec3::dot(e, *r) / size[k]));
        }
    }
    Some(out)
}

fn flow(mesh: &Mesh, fields: &[Vec<f64>], values: Values, relation: Relation, cut: &Section) -> Through {
    let (mut area, mut out, mut back, mut sum) = (0.0, 0.0, 0.0, 0.0);
    let surface = &cut.surface;
    let mut known: HashMap<usize, Vec<Vec3>> = HashMap::new();
    for ((tri, a), c) in surface.tris.iter().zip(surface.area_vectors()).zip(cut.cells()) {
        area += vec3::norm(a);
        let slope = known.entry(c).or_insert_with(|| match values {
            Values::Cell => Vec::new(),
            Values::Linear => slopes(mesh, fields, c),
        });
        let corner = tri.map(|v| surface.points[v]);
        // the middles of the three sides: exact for a product of two linear fields
        for k in 0..3 {
            let x = vec3::scale(vec3::add(corner[k], corner[(k + 1) % 3]), 0.5);
            let way = vec3::sub(x, mesh.cell_centres()[c]);
            let at = |j: usize| fields[j][c] + slope.get(j).map_or(0.0, |g| vec3::dot(*g, way));
            let u = [at(1), at(2), at(3)];
            let (rho, p_total) = match relation {
                Relation::Constant { rho } => (rho, total_pressure_incompressible(rho * at(0), rho, u)),
                Relation::IdealGas { gamma, gas_constant } => {
                    let (p, t) = (at(0), at(4));
                    let mach = vec3::norm(u) / (gamma * gas_constant * t).sqrt();
                    (p / (gas_constant * t), total_pressure_isentropic(p, mach, gamma))
                }
            };
            let q = rho * vec3::dot(u, a) / 3.0;
            // no number counts as flow back and is seen there
            if q >= 0.0 {
                out += q;
            } else {
                back -= q;
            }
            sum += q * p_total;
        }
    }
    let net = out - back;
    Through {
        area,
        parts: cut.parts,
        taken: cut.taken,
        away: cut.away,
        out,
        back,
        p_total: (net.abs() > NET * (out + back) || !sum.is_finite()).then(|| sum / net),
    }
}

/// The flow through the cuts of a line: the size of its spread is the measure of error in a steady run.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spread {
    /// Mean net flow [kg/s].
    pub mean: f64,
    /// Least.
    pub min: f64,
    /// Greatest.
    pub max: f64,
    /// Greatest less least over the size of the mean; `None` when the mean is zero.
    pub spread: Option<f64>,
}

/// The [`Spread`] of the cuts that have a value; `None` when none has.
pub fn spread(cuts: &[Cut]) -> Option<Spread> {
    let net: Vec<f64> = cuts.iter().flat_map(|c| c.through.as_ref()).map(Through::net).collect();
    spread_of(&net)
}

/// The [`Spread`] of these flows; `None` without one.
pub fn spread_of(net: &[f64]) -> Option<Spread> {
    let min = net.iter().copied().reduce(f64::min)?;
    let max = net.iter().copied().reduce(f64::max)?;
    let mean = net.iter().sum::<f64>() / net.len() as f64;
    Some(Spread {
        mean,
        min,
        max,
        spread: (mean != 0.0).then(|| (max - min) / mean.abs()),
    })
}

/// A step of the flow between two neighbouring cuts, as a part of the larger one, from which on a branch is there or gone.
const STEP: f64 = 0.1;
/// A part of the area by which a cut differs from its neighbour where the duct widens, narrows or parts.
const WIDER: f64 = 0.1;
/// The least spread of the flow that is worth a word.
const SPREAD: f64 = 2e-3;

/// What is to be said about where the duct parts: the places between which the flow steps, or else the place where the flow is
/// farthest from the mean, when the area changes there too.
pub fn partings(cuts: &[Cut]) -> Vec<String> {
    let known: Vec<(f64, &Through)> = cuts
        .iter()
        .filter_map(|c| c.through.as_ref().ok().map(|t| (c.s, t)))
        .collect();
    let differ = |a: f64, b: f64, part: f64| (a - b).abs() >= part * a.abs().max(b.abs()) && a != b;
    let steps: Vec<String> = known
        .windows(2)
        .filter(|w| differ(w[0].1.net(), w[1].1.net(), STEP))
        .map(|w| format!("{:.4e} and {:.4e} m", w[0].0, w[1].0))
        .collect();
    if !steps.is_empty() {
        return vec![format!(
            "the flow steps between s = {}: a branch joins or leaves there, and the cuts on one side have the flow of one branch, \
             on the other that of both; the spread of the flow counts this step and is no measure of error",
            steps.join(", ")
        )];
    }
    let Some(all) = spread(cuts).filter(|s| s.spread.is_some_and(|x| x > SPREAD)) else {
        return Vec::new();
    };
    let off = |i: &usize| (known[*i].1.net() - all.mean).abs();
    let worst = (0..known.len()).max_by(|a, b| off(a).total_cmp(&off(b)));
    let area = |i: usize| known.get(i).map(|k| k.1.area);
    worst
        .filter(|&i| {
            let beside = [i.checked_sub(1).and_then(area), area(i + 1)];
            beside.into_iter().flatten().any(|a| differ(a, known[i].1.area, WIDER))
        })
        .map(|i| {
            format!(
                "the flow is farthest from the mean at s = {:.4e} m ({:+.2} %), where the duct widens, narrows or parts: the \
                 values between the cells are least sure there",
                known[i].0,
                100.0 * (known[i].1.net() / all.mean - 1.0)
            )
        })
        .into_iter()
        .collect()
}
