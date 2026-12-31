//! F-1643 (ADR 1724): the linear bodies of a contact solve condensed to the unknowns that a contact can touch.
//!
//! With these unknowns `c` eliminated last, `K_ii = L D L^T` and `S = K_cc - K_ci K_ii^-1 K_ic` are made once. The linear
//! system of an iteration with the contact entries `C` is then `(S + C) x_c = r_c - K_ci K_ii^-1 r_i` and one
//! back-substitution. The dense factor of an earlier iteration serves as the preconditioner of conjugate gradients while few
//! points change (D3), with a change of low rank where more do (F-1669, ADR 1751).

use super::*;
use rcfd_linalg::sparse_chol::{
    packed_place, packed_times, CondensedAnalysis, CondensedLdlt, PackedLdlt, SupernodalAnalysis, UnitColumns,
    UpdatedLdlt,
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
pub struct KeptBodies(Arc<Mutex<Option<Kept>>>);

impl PartialEq for KeptBodies {
    fn eq(&self, _: &KeptBodies) -> bool {
        true
    }
}

/// What the last solve leaves for the next one with the same bodies (ADR 1751 D4).
#[derive(Debug)]
struct Kept {
    bodies: Arc<Bodies>,
    factor: Option<Factored>,
    /// Without friction: the displacement at the end of the first Newton solve of each load step.
    starts: Vec<Vec<f64>>,
}

/// The contact entries at the contact unknowns, row at least column, in order, each place once.
type Entries = Vec<(usize, usize, f64)>;

/// The dense factor of `S + C` with its `C`.
#[derive(Debug)]
struct Factored {
    of: Entries,
    factor: PackedLdlt,
    units: UnitColumns,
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
    /// Changes of low rank of a dense factor.
    pub updates: usize,
}

thread_local! {
    static WORK: Cell<Work> = const { Cell::new(Work {
        seconds: 0.0, condensing: 0.0, solves: 0, sparse_factors: 0, condensations: 0, dense_factors: 0, steps: 0,
        updates: 0,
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
/// The most steps: together they cost about as much as a dense factor.
const STEPS: usize = 60;
/// A row counts as changed from this share of the largest contact entry on.
const CHANGED: f64 = 1e-4;
/// Up to so many changed rows the steps alone do.
const FEW: usize = 60;

/// The place of a full unknown among the contact unknowns, with its share: through the ties, or itself.
type Places = Vec<Vec<(usize, f64)>>;

/// The condensed bodies in one contact solve.
pub(super) struct Condensed {
    bodies: Arc<Bodies>,
    places: Places,
    /// The factor of `S + C` of an earlier iteration, or of the solve before.
    earlier: Option<Factored>,
    /// Where the solve before stood in each load step, and where this one does.
    before: Vec<Vec<f64>>,
    starts: Vec<Vec<f64>>,
    home: KeptBodies,
    pub(super) told: Condensation,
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
    let last = kept_bodies.lock().unwrap_or_else(PoisonError::into_inner).take();
    let same = |b: &Arc<Bodies>| {
        let (a, b) = (&b.matrix, &matrix);
        a.row_ptr == b.row_ptr && a.col == b.col && a.val.iter().zip(&b.val).all(|(x, y)| x.to_bits() == y.to_bits())
    };
    let last = match last.filter(|k| k.bodies.kept == kept && same(&k.bodies)) {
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
            Kept {
                bodies: Arc::new(Bodies { matrix, kept, factor }),
                factor: None,
                starts: Vec::new(),
            }
        }
    };
    let bodies = last.bodies;
    // the bodies stay for the next solve even if this one fails
    *kept_bodies.lock().unwrap_or_else(PoisonError::into_inner) = Some(Kept {
        bodies: bodies.clone(),
        factor: None,
        starts: Vec::new(),
    });
    let mut places = of;
    places.iter_mut().flatten().for_each(|e| {
        // an unknown away from the contacts gets a place that no entry may use
        e.0 = bodies.kept.binary_search(&e.0).unwrap_or(usize::MAX);
    });
    Ok(Ok(Condensed {
        bodies,
        places,
        earlier: last.factor,
        before: if set.friction.is_none() {
            last.starts
        } else {
            Vec::new()
        },
        starts: Vec::new(),
        home: options.kept_bodies.clone(),
        told,
    }))
}

impl Condensed {
    /// The displacement at which the solve before ended its first Newton solve of load step `step`, counted from 0.
    pub(super) fn start(&self, step: usize) -> Option<&[f64]> {
        self.before.get(step).map(Vec::as_slice)
    }

    /// Keeps where the first Newton solve of load step `step` ended.
    pub(super) fn ended(&mut self, step: usize, u: &[f64]) {
        self.starts.truncate(step);
        self.starts.push(u.to_vec());
    }

    /// Leaves the factor and the displacements to the next solve with these bodies.
    pub(super) fn leave(self) -> Condensation {
        *self.home.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(Kept {
            bodies: self.bodies,
            factor: self.earlier,
            starts: self.starts,
        });
        self.told
    }

    /// `contact`, of the full unknowns, at the contact unknowns.
    fn entries(&self, contact: &[(usize, usize, f64)]) -> Entries {
        let m = self.bodies.kept.len();
        let mut rows = vec![Vec::new(); m];
        for &(r, c, v) in contact {
            for &(i, ti) in &self.places[r] {
                for &(j, tj) in &self.places[c] {
                    if i >= j {
                        rows[i].push((j, ti * v * tj));
                    }
                }
            }
        }
        // equal places are added up in the order they came
        let (mut sums, mut there) = (vec![0.0; m], vec![false; m]);
        let mut all = Vec::new();
        for (i, row) in rows.into_iter().enumerate() {
            let mut places = Vec::new();
            for (j, v) in row {
                if !std::mem::replace(&mut there[j], true) {
                    places.push(j);
                }
                sums[j] += v;
            }
            places.sort_unstable();
            for j in places {
                all.push((i, j, std::mem::take(&mut sums[j])));
                there[j] = false;
            }
        }
        all
    }

    /// The solution of the reduced system with the contact entries `contact` (of the full unknowns) for `rhs`.
    pub(super) fn solve(
        &mut self,
        contact: &[(usize, usize, f64)],
        rhs: &[f64],
    ) -> std::result::Result<Vec<f64>, SkylineError> {
        let m = self.bodies.kept.len();
        let c = self.entries(contact);
        let (g, inner) = self.bodies.factor.condense(rhs);
        let schur = self.bodies.factor.schur();
        let times = |x: &[f64]| {
            let mut y = packed_times(schur, x);
            for &(i, j, v) in &c {
                y[i] += v * x[j];
                if i != j {
                    y[j] += v * x[i];
                }
            }
            y
        };
        let mut x = None;
        if let Some(l) = &mut self.earlier {
            let (rows, change) = changed(&l.of, &c, m);
            let (steps, found) = if rows.len() <= FEW {
                gradients(times, |r| l.factor.solve(r), &g)
            } else if rows.len() <= m / 4 {
                count(|w| w.updates += 1);
                match UpdatedLdlt::new(&l.factor, &mut l.units, &rows, change) {
                    Some(near) => gradients(times, |r| near.solve(r), &g),
                    None => (0, None),
                }
            } else {
                (0, None)
            };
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
                let mut a = schur.to_vec();
                c.iter().for_each(|&(i, j, v)| a[packed_place(i, j, m)] += v);
                let l = PackedLdlt::factor(m, a)?;
                let x = l.solve(&g);
                self.earlier = Some(Factored {
                    of: c,
                    factor: l,
                    units: UnitColumns::default(),
                });
                x
            }
        };
        Ok(self.bodies.factor.expand(inner, &x))
    }
}

/// The rows of the `m` in which `now` differs from `then` by more than [`CHANGED`] of the largest entry, in order, and by
/// rows the difference at them. More than `m / 4` rows come without the difference (ADR 1751 D1).
fn changed(then: &Entries, now: &Entries, m: usize) -> (Vec<usize>, Vec<f64>) {
    let mut change: Entries = Vec::new();
    let (mut a, mut b) = (then.iter().peekable(), now.iter().peekable());
    loop {
        let place = |e: Option<&&(usize, usize, f64)>| e.map_or((usize::MAX, 0), |e| (e.0, e.1));
        let (p, q) = (place(a.peek()), place(b.peek()));
        let (i, j) = p.min(q);
        if i == usize::MAX {
            break;
        }
        let old = if p <= q { a.next().map_or(0.0, |e| e.2) } else { 0.0 };
        let new = if q <= p { b.next().map_or(0.0, |e| e.2) } else { 0.0 };
        change.push((i, j, new - old));
    }
    let largest = then.iter().chain(now).fold(0.0f64, |s, e| s.max(e.2.abs()));
    let mut at = vec![usize::MAX; m];
    for &(i, j, _) in change.iter().filter(|e| e.2.abs() > CHANGED * largest) {
        (at[i], at[j]) = (0, 0);
    }
    let rows: Vec<usize> = (0..m).filter(|&i| at[i] == 0).collect();
    let d = rows.len();
    if d > m / 4 {
        return (rows, Vec::new());
    }
    rows.iter().enumerate().for_each(|(k, &i)| at[i] = k);
    let mut dense = vec![0.0; d * d];
    for (i, j, v) in change {
        if at[i] < d && at[j] < d {
            dense[at[i] * d + at[j]] = v;
            dense[at[j] * d + at[i]] = v;
        }
    }
    (rows, dense)
}

/// Conjugate gradients on the matrix of `times` with the inverse `near` of a matrix near it: the steps taken, and the
/// solution unless it takes more than [`STEPS`] or a direction has no positive curvature.
fn gradients(
    times: impl Fn(&[f64]) -> Vec<f64>,
    near: impl Fn(&[f64]) -> Vec<f64>,
    b: &[f64],
) -> (usize, Option<Vec<f64>>) {
    let dot = |x: &[f64], y: &[f64]| x.iter().zip(y).map(|(a, b)| a * b).sum::<f64>();
    let goal = SETTLED * dot(b, b).sqrt();
    let mut x = vec![0.0; b.len()];
    let mut r = b.to_vec();
    let mut z = near(&r);
    let mut p = z.clone();
    let mut rz = dot(&r, &z);
    for step in 0..=STEPS {
        if dot(&r, &r).sqrt() <= goal {
            return (step, Some(x));
        }
        if step == STEPS {
            break;
        }
        let q = times(&p);
        let curvature = dot(&p, &q);
        if !(curvature > 0.0 && curvature.is_finite() && rz > 0.0) {
            return (step, None);
        }
        let alpha = rz / curvature;
        x.iter_mut().zip(&p).for_each(|(x, p)| *x += alpha * p);
        r.iter_mut().zip(&q).for_each(|(r, q)| *r -= alpha * q);
        z = near(&r);
        let next = dot(&r, &z);
        let beta = next / rz;
        rz = next;
        p.iter_mut().zip(&z).for_each(|(p, z)| *p = z + beta * *p);
    }
    (STEPS, None)
}
