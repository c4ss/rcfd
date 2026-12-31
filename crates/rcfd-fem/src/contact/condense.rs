//! F-1643 (ADR 1724): the linear bodies of a contact solve condensed to the unknowns that a contact can touch.
//!
//! With these unknowns `c` eliminated last, `K_ii = L D L^T` and `S = K_cc - K_ci K_ii^-1 K_ic` are made once. The linear
//! system of an iteration with the contact entries `C` is then `(S + C) x_c = r_c - K_ci K_ii^-1 r_i` and one
//! back-substitution. The dense factor of an earlier iteration serves as the preconditioner of conjugate gradients while few
//! points change (D3).

use super::*;
use rcfd_linalg::sparse_chol::{
    packed_place, packed_times, CondensedAnalysis, CondensedLdlt, PackedLdlt, SupernodalAnalysis,
};
use std::cell::Cell;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

/// Whether the bodies are condensed (D4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Condense {
    /// Every iteration factors the matrix of all bodies.
    #[default]
    Off,
    /// Condensed where it is possible.
    On,
    /// Condensed where the estimated cost is smaller.
    Auto,
}

/// What became of the choice, for the result and the report.
#[derive(Debug, Clone, PartialEq)]
pub struct Condensation {
    /// The free unknowns, and those among them that a contact can touch.
    pub unknowns: (usize, usize),
    /// Why the bodies were not condensed; `None` when they were.
    pub refused: Option<String>,
    /// Whether the condensed bodies of an earlier solve were used.
    pub reused: bool,
    /// The dense factors made.
    pub dense_factors: usize,
    /// The steps of conjugate gradients between them.
    pub steps: usize,
}

impl Condensation {
    /// The body moves far: its stiffness changes with the displacement.
    pub(super) fn not_linear(unknowns: usize) -> Condensation {
        let why = "the bodies are not linear (total Lagrangian)".to_string();
        watch::note(&format!("bodies not condensed: {why}"));
        Condensation {
            unknowns: (unknowns, 0),
            refused: Some(why),
            reused: false,
            dense_factors: 0,
            steps: 0,
        }
    }
}

/// The condensed bodies of the last solve, for the next with the same matrix and contact nodes (D6). Clones share them. It
/// holds no choice, so any two are equal.
#[derive(Debug, Clone, Default)]
pub struct KeptBodies(Arc<Mutex<Option<Arc<Bodies>>>>);

impl PartialEq for KeptBodies {
    fn eq(&self, _: &KeptBodies) -> bool {
        true
    }
}

#[derive(Debug)]
struct Bodies {
    matrix: CsrMatrix,
    kept: Vec<usize>,
    factor: CondensedLdlt,
}

/// The matrix work of the contact solves on this thread (S7, S8 of ADR 1724).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Work {
    /// Seconds of all of it, from the contact entries to the correction.
    pub seconds: f64,
    /// Those of the condensations among them.
    pub condensing: f64,
    /// Iterations that solved a linear system.
    pub solves: usize,
    /// Factors of the matrix of all bodies.
    pub sparse_factors: usize,
    /// Condensations.
    pub condensations: usize,
    /// Dense factors.
    pub dense_factors: usize,
    /// Steps of conjugate gradients.
    pub steps: usize,
}

thread_local! {
    static WORK: Cell<Work> = const { Cell::new(Work {
        seconds: 0.0, condensing: 0.0, solves: 0, sparse_factors: 0, condensations: 0, dense_factors: 0, steps: 0,
    }) };
}

/// The work since the last call on this thread.
pub fn take_work() -> Work {
    WORK.take()
}

pub(super) fn count(add: impl FnOnce(&mut Work)) {
    let mut w = WORK.get();
    add(&mut w);
    WORK.set(w);
}

/// The most contact unknowns: 1.6 GB for each dense matrix.
const MOST: usize = 20_000;
/// The iterations and the dense factors that `auto` expects (D4).
const ITERATIONS: f64 = 10.0;
const DENSE_FACTORS: f64 = 4.0;
/// Conjugate gradients stop at this share of the right-hand side.
const SETTLED: f64 = 1e-12;

/// The place of a full unknown among the contact unknowns, with its share: through the ties, or itself.
type Places = Vec<Vec<(usize, f64)>>;

/// The condensed bodies in one contact solve.
pub(super) struct Condensed {
    bodies: Arc<Bodies>,
    places: Places,
    /// The factor of `S + C` of an earlier iteration.
    earlier: Option<PackedLdlt>,
    pub(super) told: Condensation,
}

/// The most unknowns that a condensation of `model` keeps: those of the nodes that a contact can touch. 0 when they are more
/// than it takes. For an estimate of its memory.
pub fn most_kept(model: &SolidModel, pairs: &[ContactPair], options: &ContactOptions) -> Result<usize> {
    let m = touched(&ContactSet::new(model, pairs, options)?).len();
    Ok(if m > MOST { 0 } else { m })
}

/// Every equation that a contact can touch: those of the nodes of both surfaces.
fn touched(set: &ContactSet) -> Vec<usize> {
    let mut nodes = Vec::new();
    for p in &set.pairs {
        match &p.points {
            Some(points) => nodes.extend(points.iter().flat_map(|g| g.nodes.iter().copied())),
            None => nodes.extend(&p.nodes),
        }
        if let TargetData::Faces(faces) = &p.target {
            nodes.extend(faces.iter().flat_map(|f| f.nodes.iter().copied()));
        }
    }
    nodes.sort_unstable();
    nodes.dedup();
    let first = |v: usize| set.dofs.equation(v, 0).expect("checked node");
    nodes
        .into_iter()
        .flat_map(|v| (0..3).map(move |c| (v, c)))
        .map(|(v, c)| first(v) + c)
        .collect()
}

/// The bodies condensed as `options` ask, or why not. The first two arguments are those of the driver.
pub(super) fn condensed(
    k: &CsrMatrix,
    (fixed, ties): (&[(usize, f64)], Option<&Transformation>),
    set: &ContactSet,
    others: bool,
    options: &ContactOptions,
) -> Result<std::result::Result<Condensed, Condensation>> {
    let begun = Instant::now();
    let zero = vec![0.0; k.n];
    let matrix = match ties {
        None => reduce(k, &zero, &fixed.iter().map(|&(eq, _)| (eq, 0.0)).collect::<Vec<_>>())?.matrix,
        Some(tr) => tr.reduce(k, &vec![0.0; tr.n_unknowns()])?.0,
    };
    // the reduced unknowns of each touched equation
    let of: Places = match ties {
        None => {
            let mut free = vec![true; k.n];
            fixed.iter().for_each(|&(eq, _)| free[eq] = false);
            let mut next = 0;
            let mut own = |f: &bool| {
                next += usize::from(*f);
                if *f {
                    vec![(next - 1, 1.0)]
                } else {
                    Vec::new()
                }
            };
            free.iter().map(&mut own).collect()
        }
        Some(tr) => {
            let t = tr.t();
            let row = |i: usize| (t.row_ptr[i]..t.row_ptr[i + 1]).map(|p| (t.col[p], t.val[p])).collect();
            (0..k.n).map(row).collect()
        }
    };
    let touched = touched(set);
    let mut kept: Vec<usize> = touched.iter().flat_map(|&eq| of[eq].iter().map(|e| e.0)).collect();
    kept.sort_unstable();
    kept.dedup();
    let m = kept.len();
    let mut told = Condensation {
        unknowns: (matrix.n, m),
        refused: None,
        reused: false,
        dense_factors: 0,
        steps: 0,
    };
    let refuse = |mut told: Condensation, why: String| {
        watch::note(&format!("bodies not condensed: {why}"));
        told.refused = Some(why);
        Ok(Err(told))
    };
    if options.coupled_friction && set.friction.is_some() {
        return refuse(told, "the coupled friction has a matrix that is not symmetric".into());
    }
    if others {
        return refuse(told, "the solve has contributions other than the contact".into());
    }
    if m == 0 || m > MOST {
        return refuse(
            told,
            format!("{m} unknowns at the contacts, and 1 to {MOST} are possible"),
        );
    }
    let kept_bodies = &options.kept_bodies.0;
    let last = kept_bodies.lock().unwrap_or_else(PoisonError::into_inner).clone();
    let same = |b: &Arc<Bodies>| {
        let (a, b) = (&b.matrix, &matrix);
        a.row_ptr == b.row_ptr && a.col == b.col && a.val.iter().zip(&b.val).all(|(x, y)| x.to_bits() == y.to_bits())
    };
    let bodies = match last.filter(|b| b.kept == kept && same(b)) {
        Some(b) => {
            told.reused = true;
            watch::note(&format!(
                "condensed bodies of the solve before used again: {m} of {} unknowns are at the contacts",
                matrix.n
            ));
            b
        }
        None => {
            let place = |e: SkylineError| FemError::Solver {
                solver: SOLVER_NAME,
                reason: format!("condensing the bodies: {e}"),
            };
            let analysis = CondensedAnalysis::new(&matrix, &kept).map_err(place)?;
            if options.condense == Condense::Auto {
                let once = analysis.multiply_adds() + DENSE_FACTORS * (m as f64).powi(3) / 3.0;
                let today = SupernodalAnalysis::nested_dissection(&matrix)
                    .map_err(place)?
                    .multiply_adds();
                if once >= ITERATIONS * today {
                    let whole = ITERATIONS * today;
                    return refuse(
                        told,
                        format!("it would take about {once:.1e} multiply-adds, and {whole:.1e} without ({m} of {} unknowns are at the contacts)", matrix.n),
                    );
                }
            }
            watch::note(&format!(
                "condensing the bodies: {m} of {} unknowns are at the contacts",
                matrix.n
            ));
            let factor = match CondensedLdlt::factor(analysis) {
                Ok(f) => f,
                Err(e) => {
                    return refuse(
                        told,
                        format!("a body is not held when its contact nodes do not move ({e})"),
                    );
                }
            };
            let seconds = begun.elapsed().as_secs_f64();
            count(|w| {
                w.condensations += 1;
                w.condensing += seconds;
                w.seconds += seconds;
            });
            watch::note(&format!("bodies condensed in {seconds:.1} s"));
            let b = Arc::new(Bodies { matrix, kept, factor });
            *kept_bodies.lock().unwrap_or_else(PoisonError::into_inner) = Some(b.clone());
            b
        }
    };
    let mut places = of;
    places.iter_mut().flatten().for_each(|e| {
        // an unknown away from the contacts gets a place that no entry may use
        e.0 = bodies.kept.binary_search(&e.0).unwrap_or(usize::MAX);
    });
    Ok(Ok(Condensed {
        bodies,
        places,
        earlier: None,
        told,
    }))
}

impl Condensed {
    /// The solution of the reduced system with the contact entries `contact` (of the full unknowns) for `rhs`.
    pub(super) fn solve(
        &mut self,
        contact: &[(usize, usize, f64)],
        rhs: &[f64],
    ) -> std::result::Result<Vec<f64>, SkylineError> {
        let m = self.bodies.kept.len();
        let mut a = self.bodies.factor.schur().to_vec();
        for &(r, c, v) in contact {
            for &(i, ti) in &self.places[r] {
                for &(j, tj) in &self.places[c] {
                    if i >= j {
                        a[packed_place(i, j, m)] += ti * v * tj;
                    }
                }
            }
        }
        let (g, inner) = self.bodies.factor.condense(rhs);
        let mut x = None;
        if let Some(l) = &self.earlier {
            let (steps, found) = gradients(&a, l, &g, 10.max(m / 20));
            self.told.steps += steps;
            count(|w| w.steps += steps);
            x = found;
        }
        let x = match x {
            Some(x) => x,
            None => {
                self.earlier = None;
                self.told.dense_factors += 1;
                count(|w| w.dense_factors += 1);
                let l = PackedLdlt::factor(m, a)?;
                let x = l.solve(&g);
                self.earlier = Some(l);
                x
            }
        };
        Ok(self.bodies.factor.expand(inner, &x))
    }
}

/// Conjugate gradients on the packed `a` with the factor of a matrix near it: the steps taken, and the solution unless it
/// takes more than `most` or a direction has no positive curvature.
fn gradients(a: &[f64], near: &PackedLdlt, b: &[f64], most: usize) -> (usize, Option<Vec<f64>>) {
    let dot = |x: &[f64], y: &[f64]| x.iter().zip(y).map(|(a, b)| a * b).sum::<f64>();
    let goal = SETTLED * dot(b, b).sqrt();
    let mut x = vec![0.0; b.len()];
    let mut r = b.to_vec();
    let mut z = near.solve(&r);
    let mut p = z.clone();
    let mut rz = dot(&r, &z);
    for step in 0..=most {
        if dot(&r, &r).sqrt() <= goal {
            return (step, Some(x));
        }
        if step == most {
            break;
        }
        let q = packed_times(a, &p);
        let curvature = dot(&p, &q);
        if !(curvature > 0.0 && curvature.is_finite() && rz > 0.0) {
            return (step, None);
        }
        let alpha = rz / curvature;
        x.iter_mut().zip(&p).for_each(|(x, p)| *x += alpha * p);
        r.iter_mut().zip(&q).for_each(|(r, q)| *r -= alpha * q);
        z = near.solve(&r);
        let next = dot(&r, &z);
        let beta = next / rz;
        rz = next;
        p.iter_mut().zip(&z).for_each(|(p, z)| *p = z + beta * *p);
    }
    (most, None)
}
