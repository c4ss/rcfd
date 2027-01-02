//! F-1643 (ADR 1724): the linear bodies of a contact solve condensed to the unknowns that a contact can touch.
//!
//! With these unknowns `c` eliminated last, `K_ii = L D L^T` and `S = K_cc - K_ci K_ii^-1 K_ic` are made once. The linear
//! system of an iteration with the contact entries `C` is then `(S + C) x_c = r_c - K_ci K_ii^-1 r_i` and one
//! back-substitution. The dense factor of an earlier iteration serves as the preconditioner of conjugate gradients while few
//! points change (D3), with a change of low rank where more do (F-1669, ADR 1751). One condensation serves the tightening of
//! a preload, the loads and further loads, as long as they differ in the length of a section alone (F-1672, ADR 1754).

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

/// When the conjugate gradients at the contact unknowns end (F-1855, ADR 1911 D3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DenseSteps {
    /// At 1e-12 of the right-hand side.
    #[default]
    Exact,
    /// At 0.03 of it, and at 0.0003 near the end of a contact solve.
    Enough,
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
    /// Why those of an earlier solve could not be used; `None` when there were none or they were used.
    pub again: Option<String>,
    /// The dense factors made.
    pub dense_factors: usize,
    /// The steps of conjugate gradients between them.
    pub steps: usize,
}

impl Condensation {
    /// The stiffness of the bodies changes with the displacement, for the reason `what`.
    pub(super) fn not_linear(unknowns: usize, what: &str) -> Condensation {
        let why = format!("the bodies are not linear ({what})");
        watch::note(&format!("bodies not condensed: {why}"));
        Condensation {
            unknowns: (unknowns, 0),
            refused: Some(why),
            reused: false,
            again: None,
            dense_factors: 0,
            steps: 0,
        }
    }
}

/// The condensed bodies of the last solve, for the next with the same matrix and contact nodes (D6). Clones share them. It
/// holds no choice, so any two are equal.
#[derive(Debug, Clone, Default)]
pub struct KeptBodies {
    last: Arc<Mutex<Option<Kept>>>,
    /// Unknowns to keep beside those that a contact can touch, as node and component.
    also: Arc<Mutex<Vec<(usize, usize)>>>,
    /// A dense factor to make again before the next solve (F-1817, ADR 1873 B5).
    again: Arc<Mutex<Option<FactorOf>>>,
}

/// What a dense factor was made of beside the condensed bodies. With it the factor is made again with the same bits.
#[derive(Debug, Clone, PartialEq)]
pub struct FactorOf {
    /// The contact entries.
    of: Entries,
    /// The rows of its further columns, in the order in which they came.
    columns: Vec<usize>,
    /// The number of the [`View`] of its solve.
    view: u64,
}
stored!(FactorOf { of, columns, view });

impl KeptBodies {
    /// Names the unknowns, as node and component, in which the next solves differ though no contact touches them: the
    /// lengths of the sections of a preload, [`crate::preload::CutModel::lengths`] (ADR 1754 D1).
    pub fn keep_also(&self, unknowns: Vec<(usize, usize)>) {
        *self.also.lock().unwrap_or_else(PoisonError::into_inner) = unknowns;
    }

    /// What the dense factor was made of that the last solve left; `None` without one.
    pub fn factor_of(&self) -> Option<FactorOf> {
        let last = self.last.lock().unwrap_or_else(PoisonError::into_inner);
        let (f, view) = last.as_ref()?.factor.as_ref()?;
        Some(FactorOf {
            of: f.of.clone(),
            columns: f.units.rows().to_vec(),
            view: keep::print(view),
        })
    }

    /// Lets the next solve begin with the dense factor made of `of`, in the place of that of the last solve.
    pub fn make_again(&self, of: FactorOf) {
        *self.again.lock().unwrap_or_else(PoisonError::into_inner) = Some(of);
    }
}

impl KeptBodies {
    /// The bytes of the factor of the bodies kept now in its file, the seconds of reading it so far, and the bytes of its small
    /// parts in memory; `None` when all is in memory (ADR 1866 D5, D8).
    pub fn in_file(&self) -> Option<(u64, f64, usize)> {
        let last = self.last.lock().unwrap_or_else(PoisonError::into_inner);
        let factor = &last.as_ref()?.bodies.factor;
        factor.in_file().map(|(bytes, s)| (bytes, s, factor.bytes_in_memory()))
    }
}

impl PartialEq for KeptBodies {
    fn eq(&self, _: &KeptBodies) -> bool {
        true
    }
}

/// What the last solve leaves for the next one with the same bodies (ADR 1751 D4).
#[derive(Debug)]
struct Kept {
    bodies: Arc<Bodies>,
    /// The dense factor, and how its solve saw the bodies.
    factor: Option<(Factored, Option<View>)>,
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
    /// Of all unknowns, before the constraints.
    stiffness: CsrMatrix,
    held: Held,
    /// Of the independent unknowns, ascending.
    kept: Vec<usize>,
    factor: CondensedLdlt,
}

/// The constraints of a solve without their values: `x = T q`.
#[derive(Debug, PartialEq)]
struct Held {
    /// The rows of `T`, each ascending.
    rows: Places,
    /// The unknowns that are the `q`.
    independent: Vec<usize>,
}

/// How a solve sees bodies that were condensed under other constraints (ADR 1754 D2): `T2 = T1 B`.
#[derive(Debug, PartialEq)]
struct View {
    /// The kept unknowns of this solve, ascending.
    kept: Vec<usize>,
    /// The rows of `B` at the kept unknowns of the bodies, by the places in `kept`.
    basis: Places,
    /// The place of each eliminated unknown in the bodies and in this solve.
    inner: Vec<(usize, usize)>,
}

const OTHER_HELD: &str = "other unknowns are held or tied than in the solve before";

impl View {
    /// The bodies `b` seen by a solve with `stiffness` and `held` whose contacts can touch the unknowns `touched`; `None`
    /// when it sees them as they were condensed, and the reason when it cannot use them.
    fn of(
        b: &Bodies,
        stiffness: &CsrMatrix,
        held: &Held,
        touched: &[usize],
    ) -> std::result::Result<Option<View>, &'static str> {
        const TOUCHED: &str = "a contact can touch other nodes than in the solve before";
        let (k, l) = (&b.stiffness, stiffness);
        let same = k.row_ptr == l.row_ptr
            && k.col == l.col
            && k.val.iter().zip(&l.val).all(|(x, y)| x.to_bits() == y.to_bits());
        if !same {
            return Err("the stiffness of the bodies is another than in the solve before");
        }
        let within = |kept: &[usize]| touched.iter().all(|t| kept.binary_search(t).is_ok());
        if b.held == *held {
            return if within(&b.kept) { Ok(None) } else { Err(TOUCHED) };
        }
        let whole = |i: usize| &held.rows[b.held.independent[i]];
        let mut row: Vec<(usize, f64)> = Vec::new();
        for (then, now) in b.held.rows.iter().zip(&held.rows) {
            row.clear();
            for &(i, ti) in then {
                for &(j, bj) in whole(i) {
                    match row.iter_mut().find(|e| e.0 == j) {
                        Some(e) => e.1 += ti * bj,
                        None => row.push((j, ti * bj)),
                    }
                }
            }
            row.retain(|e| e.1 != 0.0);
            row.sort_unstable_by_key(|e| e.0);
            if !row.iter().eq(now.iter().filter(|e| e.1 != 0.0)) {
                return Err(OTHER_HELD);
            }
        }
        let mut eliminated = vec![false; held.independent.len()];
        let mut inner = Vec::with_capacity(b.held.independent.len() - b.kept.len());
        for i in (0..b.held.independent.len()).filter(|i| b.kept.binary_search(i).is_err()) {
            match whole(i)[..] {
                [(j, 1.0)] if !eliminated[j] => {
                    eliminated[j] = true;
                    inner.push((i, j));
                }
                _ => return Err(OTHER_HELD),
            }
        }
        let kept: Vec<usize> = (0..eliminated.len()).filter(|&j| !eliminated[j]).collect();
        if !within(&kept) {
            return Err(TOUCHED);
        }
        let place = |&(j, v): &(usize, f64)| kept.binary_search(&j).ok().map(|j| (j, v));
        let basis: Option<Places> = b.kept.iter().map(|&i| whole(i).iter().map(place).collect()).collect();
        let basis = basis.ok_or(OTHER_HELD)?;
        Ok(Some(View { kept, basis, inner }))
    }

    /// `Bc x`.
    fn spread(&self, x: &[f64]) -> Vec<f64> {
        let of = |row: &Vec<(usize, f64)>| row.iter().map(|&(j, v)| v * x[j]).sum();
        self.basis.iter().map(of).collect()
    }

    /// `y <- y + Bc^T x`.
    fn gather(&self, x: &[f64], y: &mut [f64]) {
        for (row, x) in self.basis.iter().zip(x) {
            row.iter().for_each(|&(j, v)| y[j] += v * x);
        }
    }

    /// `Bc^T S Bc`, packed as `S` is.
    fn dense(&self, schur: &[f64]) -> Vec<f64> {
        let (m1, m) = (self.basis.len(), self.kept.len());
        let mut a = vec![0.0; m * (m + 1) / 2];
        for c in 0..m1 {
            for r in c..m1 {
                let s = schur[packed_place(r, c, m1)];
                for &(i, vi) in &self.basis[r] {
                    for &(j, vj) in &self.basis[c] {
                        // both places of the entry in the full matrix, of which the lower triangle is held
                        if i >= j {
                            a[packed_place(i, j, m)] += vi * s * vj;
                        }
                        if r != c && j >= i {
                            a[packed_place(j, i, m)] += vi * s * vj;
                        }
                    }
                }
            }
        }
        a
    }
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
    /// Seconds of the solves at the contact unknowns (ADR 1911 D1).
    pub dense: f64,
    /// Seconds of the passes through the factor of the bodies before and after them.
    pub passes: f64,
    /// Seconds of the contact search and of the forces and entries of the contacts.
    pub search: f64,
    /// The part of `dense` after the residual had passed the share that would do for an iteration.
    pub beyond: f64,
    /// Iterations that solved a linear system although the residual was at its limit and no contact point had changed.
    pub begun_below: usize,
    /// Seconds of these iterations.
    pub below: f64,
}

thread_local! {
    static WORK: Cell<Work> = const { Cell::new(Work {
        seconds: 0.0, condensing: 0.0, solves: 0, sparse_factors: 0, condensations: 0, dense_factors: 0, steps: 0,
        updates: 0, dense: 0.0, passes: 0.0, search: 0.0, beyond: 0.0, begun_below: 0, below: 0.0,
    }) };
}

/// The work since the last call on this thread.
pub fn take_work() -> Work {
    WORK.take()
}

/// The same without beginning anew.
pub fn work() -> Work {
    WORK.get()
}

pub(super) fn count(add: impl FnOnce(&mut Work)) {
    let mut w = WORK.get();
    add(&mut w);
    WORK.set(w);
}

/// Counts the seconds until it goes, for the part that `add` names (ADR 1911 D1).
pub(super) struct Clock {
    begun: Instant,
    add: fn(&mut Work, f64),
}

impl Clock {
    pub(super) fn since(begun: Instant, add: fn(&mut Work, f64)) -> Clock {
        Clock { begun, add }
    }

    pub(super) fn search() -> Clock {
        Clock::since(Instant::now(), |w, s| w.search += s)
    }
}

impl Drop for Clock {
    fn drop(&mut self) {
        let seconds = self.begun.elapsed().as_secs_f64();
        count(|w| (self.add)(w, seconds));
    }
}

/// The share of the right-hand side that an iteration may leave, by the residual over its first value (ADR 1827 D13).
pub(super) fn enough(residual: f64) -> f64 {
    if residual < 1e-6 {
        3e-4
    } else {
        3e-2
    }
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
/// With more than a quarter of the rows changed: the most steps, and after how many it shows whether they will do.
const TRIED: usize = 30;
const JUDGED: usize = 8;

/// The place of a full unknown among the contact unknowns, with its share: through the ties, or itself.
type Places = Vec<Vec<(usize, f64)>>;

/// The condensed bodies in one contact solve.
pub(super) struct Condensed {
    bodies: Arc<Bodies>,
    /// `None` when the constraints are those under which the bodies were condensed.
    view: Option<View>,
    places: Places,
    /// The factor of `S + C` of an earlier iteration, or of the solve before.
    earlier: Option<Factored>,
    home: KeptBodies,
    steps: DenseSteps,
    pub(super) told: Condensation,
}

/// The most unknowns that a condensation of `model` keeps: those of the nodes that a contact can touch. 0 when they are more
/// than it takes. For an estimate of its memory.
pub fn most_kept(model: &SolidModel, pairs: &[ContactPair], options: &ContactOptions) -> Result<usize> {
    let m = touched(&ContactSet::new(model, pairs, options)?).len();
    Ok(if m > MOST { 0 } else { m })
}

/// Every equation that a contact of `model` can touch, as [`most_kept`] counts them. Empty when they are more than a
/// condensation takes.
pub fn kept_equations(model: &SolidModel, pairs: &[ContactPair], options: &ContactOptions) -> Result<Vec<usize>> {
    let own = touched(&ContactSet::new(model, pairs, options)?);
    Ok(if own.len() > MOST { Vec::new() } else { own })
}

/// Why [`Condense::Auto`] does not condense: the multiply-adds of `analysis`, which keeps `m` unknowns of `matrix`, with those
/// of its dense factors, and those of the iterations without it. `None` where it condenses (D4).
pub fn dearer(
    matrix: &CsrMatrix,
    analysis: &CondensedAnalysis,
    m: usize,
) -> std::result::Result<Option<[f64; 2]>, SkylineError> {
    let once = analysis.multiply_adds() + DENSE_FACTORS * (m as f64).powi(3) / 3.0;
    let whole = ITERATIONS * SupernodalAnalysis::nested_dissection(matrix)?.multiply_adds();
    Ok((once >= whole).then_some([once, whole]))
}

/// The most bytes that the iterations of a condensed solve with `m` contact unknowns hold in dense matrices: the bodies seen
/// from the contacts, the factor of that with the contact entries, and for an update of it the columns it keeps for half of
/// its rows, with three squares of a quarter of them (ADR 1866 D6).
pub fn dense_bytes(m: usize) -> usize {
    let rows = m / 4;
    8 * (m * (m + 1) + 3 * rows * rows) + UnitColumns::most_bytes(m)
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
    let independent = match ties {
        None => {
            let mut free = vec![true; k.n];
            fixed.iter().for_each(|&(eq, _)| free[eq] = false);
            (0..k.n).filter(|&eq| free[eq]).collect()
        }
        Some(tr) => tr.independent().to_vec(),
    };
    let n = independent.len();
    let mut held = Held { rows: of, independent };
    let among = |equations: Vec<usize>| {
        let mut own: Vec<usize> = equations
            .into_iter()
            .flat_map(|eq| held.rows[eq].iter().map(|e| e.0))
            .collect();
        own.sort_unstable();
        own.dedup();
        own
    };
    let touched = among(touched(set));
    let also = options
        .kept_bodies
        .also
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone();
    let also = also.into_iter().filter_map(|(v, c)| set.dofs.equation(v, c)).collect();
    let mut kept = [touched.clone(), among(also)].concat();
    kept.sort_unstable();
    kept.dedup();
    let m = kept.len();
    let mut told = Condensation {
        unknowns: (n, m),
        refused: None,
        reused: false,
        again: None,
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
    if touched.is_empty() || m > MOST {
        return refuse(
            told,
            format!("{m} unknowns at the contacts, and 1 to {MOST} are possible"),
        );
    }
    let kept_bodies = &options.kept_bodies.last;
    let last = kept_bodies.lock().unwrap_or_else(PoisonError::into_inner).take();
    let seen = last.map(|l| View::of(&l.bodies, k, &held, &touched).map(|view| (l, view)));
    let seen = match seen {
        Some(Err(why)) => {
            told.again = Some(why.to_string());
            None
        }
        Some(Ok(s)) => Some(s),
        None => None,
    };
    let (last, view) = match seen {
        Some(s) => {
            told.reused = true;
            watch::note(&format!(
                "condensed bodies of the solve before used again: {m} of {n} unknowns are at the contacts"
            ));
            s
        }
        None => {
            let place = |e: SkylineError| FemError::Solver {
                solver: SOLVER_NAME,
                reason: format!("condensing the bodies: {e}"),
            };
            let zero = vec![0.0; k.n];
            let matrix = match ties {
                None => reduce(k, &zero, &fixed.iter().map(|&(eq, _)| (eq, 0.0)).collect::<Vec<_>>())?.matrix,
                Some(tr) => tr.reduce(k, &vec![0.0; tr.n_unknowns()])?.0,
            };
            let analysis = CondensedAnalysis::new(&matrix, &kept).map_err(place)?;
            if options.condense == Condense::Auto {
                if let Some([once, whole]) = dearer(&matrix, &analysis, m).map_err(place)? {
                    return refuse(
                        told,
                        format!("it would take about {once:.1e} multiply-adds, and {whole:.1e} without ({m} of {n} unknowns are at the contacts)"),
                    );
                }
            }
            drop(matrix);
            let why = told
                .again
                .as_ref()
                .map_or(String::new(), |w| format!(" again, since {w}"));
            watch::note(&format!(
                "condensing the bodies{why}: {m} of {n} unknowns are at the contacts"
            ));
            let factor = match CondensedLdlt::factor_in(analysis, &options.condensed_factor) {
                Ok(f) => f,
                Err(e @ SkylineError::FactorFile { .. }) => return Err(place(e)),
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
            if let Some((bytes, _)) = factor.in_file() {
                watch::note(&format!(
                    "their factor is in a file of {:.3} GB, and {:.3} GB of it in memory",
                    bytes as f64 * 1e-9,
                    factor.bytes_in_memory() as f64 * 1e-9
                ));
            }
            let bodies = Bodies {
                stiffness: k.clone(),
                held: Held {
                    rows: held.rows.clone(),
                    independent: std::mem::take(&mut held.independent),
                },
                kept,
                factor,
            };
            let last = Kept {
                bodies: Arc::new(bodies),
                factor: None,
            };
            (last, None)
        }
    };
    let Kept { bodies, factor } = last;
    // ADR 1754 D3: a factor of a solve that saw the bodies otherwise is no start
    let mut earlier = factor.filter(|f| f.1 == view).map(|f| f.0);
    let asked = (options.kept_bodies.again.lock())
        .unwrap_or_else(PoisonError::into_inner)
        .take();
    if let Some(of) = asked.filter(|a| a.view == keep::print(&view)) {
        // one at a time in the memory
        drop(earlier.take());
        earlier = Factored::again(of, &bodies, view.as_ref());
    }
    // the bodies stay for the next solve even if this one fails
    *kept_bodies.lock().unwrap_or_else(PoisonError::into_inner) = Some(Kept {
        bodies: bodies.clone(),
        factor: None,
    });
    let mut places = held.rows;
    let own = view.as_ref().map_or(&bodies.kept, |v| &v.kept);
    places.iter_mut().flatten().for_each(|e| {
        // an unknown away from the contacts gets a place that no entry may use
        e.0 = own.binary_search(&e.0).unwrap_or(usize::MAX);
    });
    Ok(Ok(Condensed {
        bodies,
        view,
        places,
        earlier,
        home: options.kept_bodies.clone(),
        steps: options.dense_steps,
        told,
    }))
}

/// `S + C` of `bodies` as `view` sees them, packed, with the contact entries `c`.
fn with_contact(bodies: &Bodies, view: Option<&View>, c: &Entries) -> Vec<f64> {
    let schur = bodies.factor.schur();
    let m = view.map_or(bodies.kept.len(), |v| v.kept.len());
    let mut a = view.map_or_else(|| schur.to_vec(), |v| v.dense(schur));
    c.iter().for_each(|&(i, j, v)| a[packed_place(i, j, m)] += v);
    a
}

impl Factored {
    /// The factor that `of` says; `None` when it does not fit the bodies.
    fn again(of: FactorOf, bodies: &Bodies, view: Option<&View>) -> Option<Factored> {
        let m = view.map_or(bodies.kept.len(), |v| v.kept.len());
        if of.of.iter().any(|&(i, j, _)| i >= m || j > i) {
            return None;
        }
        count(|w| w.dense_factors += 1);
        let factor = PackedLdlt::factor(m, with_contact(bodies, view, &of.of)).ok()?;
        let units = UnitColumns::again(&factor, &of.columns)?;
        Some(Factored {
            of: of.of,
            factor,
            units,
        })
    }
}

impl Condensed {
    /// Leaves the factor to the next solve with these bodies.
    pub(super) fn leave(self) -> Condensation {
        *self.home.last.lock().unwrap_or_else(PoisonError::into_inner) = Some(Kept {
            bodies: self.bodies,
            factor: self.earlier.map(|f| (f, self.view)),
        });
        self.told
    }

    /// The number of the contact unknowns.
    fn kept(&self) -> usize {
        self.view.as_ref().map_or(self.bodies.kept.len(), |v| v.kept.len())
    }

    /// `contact`, of the full unknowns, at the contact unknowns.
    fn entries(&self, contact: &[(usize, usize, f64)]) -> Entries {
        let m = self.kept();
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
        enough: f64,
    ) -> std::result::Result<Vec<f64>, SkylineError> {
        let m = self.kept();
        let c = self.entries(contact);
        let begun = Instant::now();
        let (g, inner) = match &self.view {
            None => self.bodies.factor.try_condense(rhs)?,
            Some(v) => {
                let mut of_bodies = vec![0.0; v.inner.len() + v.basis.len()];
                v.inner.iter().for_each(|&(i, j)| of_bodies[i] = rhs[j]);
                let (left, inner) = self.bodies.factor.try_condense(&of_bodies)?;
                let mut g: Vec<f64> = v.kept.iter().map(|&j| rhs[j]).collect();
                v.gather(&left, &mut g);
                (g, inner)
            }
        };
        let condensed = Instant::now();
        let mut enough = Enough {
            share: enough,
            ends: self.steps == DenseSteps::Enough,
            at: None,
        };
        let schur = self.bodies.factor.schur();
        let times = |x: &[f64]| {
            let mut y = match &self.view {
                None => packed_times(schur, x),
                Some(v) => {
                    let mut y = vec![0.0; m];
                    v.gather(&packed_times(schur, &v.spread(x)), &mut y);
                    y
                }
            };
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
                gradients(times, |r| l.factor.solve(r), &g, STEPS, &mut enough)
            } else if rows.len() <= m / 4 {
                count(|w| w.updates += 1);
                match UpdatedLdlt::new(&l.factor, &mut l.units, &rows, change) {
                    Some(near) => gradients(times, |r| near.solve(r), &g, STEPS, &mut enough),
                    None => (0, None),
                }
            } else {
                gradients(times, |r| l.factor.solve(r), &g, TRIED, &mut enough)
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
                let l = PackedLdlt::factor(m, with_contact(&self.bodies, self.view.as_ref(), &c))?;
                let x = l.solve(&g);
                self.earlier = Some(Factored {
                    of: c,
                    factor: l,
                    units: UnitColumns::default(),
                });
                x
            }
        };
        let solved = Instant::now();
        let du = match &self.view {
            None => self.bodies.factor.try_expand(inner, &x)?,
            Some(v) => {
                let of_bodies = self.bodies.factor.try_expand(inner, &v.spread(&x))?;
                let mut du = vec![0.0; rhs.len()];
                v.inner.iter().for_each(|&(i, j)| du[j] = of_bodies[i]);
                v.kept.iter().zip(&x).for_each(|(&j, x)| du[j] = *x);
                du
            }
        };
        count(|w| {
            w.dense += (solved - condensed).as_secs_f64();
            w.passes += (condensed - begun + solved.elapsed()).as_secs_f64();
            w.beyond += enough.at.map_or(0.0, |at| (solved - at).as_secs_f64());
        });
        Ok(du)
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

/// When conjugate gradients first had a residual of at most `share` of the right-hand side (ADR 1911 D1). Only counted,
/// unless they end there.
struct Enough {
    share: f64,
    ends: bool,
    at: Option<Instant>,
}

/// Conjugate gradients on the matrix of `times` with the inverse `near` of a matrix near it: the steps taken, and the
/// solution unless it takes more than `most` or a direction has no positive curvature. With few steps
/// allowed they end at once when the first [`JUDGED`] show that they will not do (ADR 1751, amendment 2).
fn gradients(
    times: impl Fn(&[f64]) -> Vec<f64>,
    near: impl Fn(&[f64]) -> Vec<f64>,
    b: &[f64],
    most: usize,
    enough: &mut Enough,
) -> (usize, Option<Vec<f64>>) {
    let dot = |x: &[f64], y: &[f64]| x.iter().zip(y).map(|(a, b)| a * b).sum::<f64>();
    let first = dot(b, b).sqrt();
    let settled = if enough.ends { enough.share } else { SETTLED };
    let goal = settled * first;
    let mut x = vec![0.0; b.len()];
    let mut r = b.to_vec();
    let mut z = near(&r);
    let mut p = z.clone();
    let mut rz = dot(&r, &z);
    for step in 0..=most {
        let left = dot(&r, &r).sqrt();
        if left <= enough.share * first && enough.at.is_none() {
            enough.at = Some(Instant::now());
        }
        if left <= goal {
            return (step, Some(x));
        }
        let fallen = (left / first).ln() * most as f64 / JUDGED as f64;
        if step == most || (most == TRIED && step == JUDGED && fallen > settled.ln()) {
            return (step, None);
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
    (most, None)
}
