//! F-1632 (ADR 1713): what a built solid case will cost before it runs: the factorisations of its analysis, their memory from
//! the pattern of the matrix alone, and their time from a short trial of the solver's own loops.

use super::states_contact::StatePath;
use super::*;
use rcfd_fem::assemble::pattern;
use rcfd_fem::conduction::Conduction;
use rcfd_fem::constraint::{prescribed_equations, reduce as eliminate, Prescribed};
use rcfd_fem::contact::condense::{dearer, dense_bytes, kept_equations, Condense};
use rcfd_fem::contact::fields::closed_entries_and_parts;
use rcfd_fem::contact::{ContactOptions, ContactPair};
use rcfd_fem::mesh::ElementKind;
use rcfd_fem::mpc::wide::{row_blocks, wide_unknowns, Border};
use rcfd_fem::mpc::{transformation, uses_transformation};
use rcfd_fem::nonlinear::add_triplets;
use rcfd_fem::solve::{node_blocks, CgPreconditioner, IcOrdering};
use rcfd_fem::thermal::temperature_field;
use rcfd_linalg::factor_file::FactorStore;
use rcfd_linalg::precond::ic_fill_count;
use rcfd_linalg::skyline::rcm_envelope;
use rcfd_linalg::sparse_chol::{nested_dissection_order_with_points, CondensedAnalysis, FrontWork, SupernodalAnalysis};
use std::cell::{Cell, RefCell};
use std::sync::atomic::{AtomicBool, Ordering};

/// The memory of a run beside its matrices, bytes: the base of the runner's rule.
const BASE: u64 = 64 << 20;
/// A reply names the cost from this memory on, bytes (D5).
pub const TELL_BYTES: u64 = 1_000_000_000;
/// A reply names the cost when the upper end of its time is at least this, s (D5).
pub const TELL_SECONDS: f64 = 60.0;
/// Why an estimate made on the way of a start has no free memory.
const NOT_ASKED: &str = "not asked before a start; solid_check or rcfd project estimate tells it";
/// The range of the time goes from the value over this to the value times this.
pub const RANGE: f64 = 2.0;
/// Below this work, multiply-adds, a case with little memory gets no trial.
const TRIAL_WORK: f64 = 2e9;
/// The longest trial of one kind of factor, s (D3).
const TRIAL_S: f64 = 0.3;
/// The trial of a supernodal factor, s (amendment 4).
const FRONT_TRIAL_S: f64 = 0.9;

/// How often a contact solve factors its matrix in a load step, as a rule, least and most (ADR 1713, amendment 3).
const CONTACT_SOLVES: [usize; 2] = [10, 40];
/// How often a contact solve with metal that yields factors its matrix without friction: for each stage and for each load step,
/// counted in runs with 4-node cells and with cells that have nodes on their edges (F-1771, ADR 1827 D1).
const YIELDING_SOLVES: [[usize; 2]; 2] = [[6, 1], [16, 4]];
/// The same with friction, for each load step.
const YIELDING_ROUGH: usize = 35;
/// The time of such a run goes from the product of count and speed over this to the product times this: two independent
/// factors of 2, `2^sqrt(2)` (D2).
const YIELDING_RANGE: f64 = 2.7;
/// The copies of the matrix beside the factor in such a run (D3).
const YIELDING_MATRICES: u64 = 5;
/// The memory of such a run over the sum with open contacts, least, and over that with closed ones, most (D4).
const YIELDING_MEMORY: [f64; 2] = [0.8, 1.25];
/// The bytes that an iteration with condensed bodies holds for the contacts (ADR 1827 D12): for each part of an entry its place in
/// a list of 24 bytes with the room to grow, its second derivative, and its place in the rows by which the parts are added up;
/// for each entry its place in the lower triangle, now and for the last factor.
const CONTACT_ENTRY: [u64; 2] = [56, 24];
/// The usual passes through a cycle of states until it repeats (ADR 1737 D15).
const CYCLE_PASSES: [usize; 2] = [2, 4];
/// The same with `repeat_judges = "change_and_missing"`: six at least, and twice that as a guess (ADR 1872, amendment 5); a
/// cycle that creeps needs many more.
const JUDGED_PASSES: [usize; 2] = [6, 12];

/// The usual passes of a cycle.
fn cycle_passes(judges_missing: bool) -> [usize; 2] {
    if judges_missing {
        JUDGED_PASSES
    } else {
        CYCLE_PASSES
    }
}

/// The kind of a factor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// The envelope after reverse Cuthill-McKee, real.
    Envelope,
    /// The envelope after reverse Cuthill-McKee, complex.
    ComplexEnvelope,
    /// The supernodal factor after nested dissection.
    Supernodal,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Kind::Envelope => "envelope",
            Kind::ComplexEnvelope => "complex envelope",
            Kind::Supernodal => "supernodal",
        }
    }
}

/// The bytes of an envelope factor with `entries` below the diagonal of `unknowns` rows: its values and its three lists of
/// indices.
pub fn envelope_bytes(unknowns: usize, entries: usize, complex: bool) -> u64 {
    let value = if complex { 16 } else { 8 };
    value * (unknowns + entries) as u64 + 8 * (3 * unknowns as u64 + 1)
}

/// One factorisation of an analysis (D1).
#[derive(Debug, Clone, PartialEq)]
pub struct Factorisation {
    /// What is factorised.
    pub what: &'static str,
    /// The kind of the factor.
    pub kind: Kind,
    /// Rows of the matrix.
    pub unknowns: usize,
    /// Entries of the factor below the diagonal.
    pub entries: usize,
    /// Multiply-adds of one factorisation.
    pub operations: f64,
    /// How often it is made; `None` when the run decides.
    pub times: Option<usize>,
    /// How many of these factors are held at once.
    pub held: usize,
    /// Bytes of one factor, with the largest fronts of the supernodal one.
    pub bytes: u64,
    /// Bytes of the matrices beside it.
    pub matrices: u64,
    /// What the numbers of a supernodal factor take, for the trial of its kernel.
    pub fronts: Option<FrontWork>,
    /// How often a run makes it as a rule, least and most, where `times` is `None` and there is such a rule.
    pub usual: Option<[usize; 2]>,
    /// What could change it.
    pub note: Option<&'static str>,
}

/// The preconditioner of a solve by conjugate gradients (amendment 6).
#[derive(Debug, Clone, PartialEq)]
pub struct Preconditioned {
    /// Its name in the case file.
    pub name: &'static str,
    /// Rows of the matrix.
    pub unknowns: usize,
    /// Entries of an incomplete factor below the diagonal; 0 for the others.
    pub entries: usize,
    /// The most memory of the solve, bytes: the matrices, the preconditioner while it is made, the vectors.
    pub bytes: u64,
    /// Whether the preconditioner is in `bytes`.
    pub counted: bool,
}

/// The cost of a case (D1, D2).
#[derive(Debug, Clone, PartialEq)]
pub struct Cost {
    /// The factorisations, in the order of the run.
    pub factorisations: Vec<Factorisation>,
    /// A solve by iteration is part of the analysis: it has no factor.
    pub iterative: bool,
    /// What that solve holds.
    pub preconditioned: Option<Preconditioned>,
    /// The factor of a conduction solved before; made once, or in every step with a conductivity over temperature.
    pub conduction: Option<Factorisation>,
    /// The pattern is not that of the solver.
    pub approximate: bool,
    /// The most memory at once, bytes.
    pub memory_bytes: u64,
    /// The conduction takes the most memory.
    conduction_most: bool,
    /// A layout: it solves by levels, without a factor, and says the time of its rounds when they begin (ADR 1745 D13).
    layout: bool,
    /// What makes the largest factorisation smaller, for this case.
    help: Option<&'static str>,
    /// The case has contacts or preloads: its check says the memory at every size (F-1680, ADR 1764 D2).
    joint: bool,
    /// How often a run with `condense` condenses the bodies, least and most, where it is known (ADR 1764 D4).
    pub condensations: Option<[usize; 2]>,
    /// The case has states that follow each other.
    states: bool,
    /// The usual factorisations of a run with metal that yields (ADR 1827 D1).
    yielding: Option<usize>,
    /// The memory of such a run, least and most, bytes (ADR 1827 D4).
    yielding_memory: Option<[u64; 2]>,
    /// The bytes of the factor of condensed bodies that a file can hold, and whether it does (ADR 1866 D5).
    factor_file: Option<(u64, bool)>,
    /// The range of [`measured_range`], for a solve with contacts whose memory is that of its bodies.
    measured: Option<[f64; 2]>,
}

/// Why the bodies are condensed `times` and not once (ADR 1764 D4).
fn again(times: [usize; 2], states: bool) -> Option<&'static str> {
    match (times, states) {
        ([_, 1], _) => None,
        (_, false) => Some(TWICE),
        (_, true) => Some(AGAIN),
    }
}

/// What a run says before the bodies are condensed another time; `None` where once does (ADR 1764 D4).
pub(super) fn condensed_again(setup: &SolidSetup) -> Option<String> {
    let n = condensations(setup)?;
    let why = again(n, setup.time_random.is_some())?;
    Some(format!("the bodies are condensed more than once: {why}"))
}

/// The value of `r`, or `None` with the reason in `why` (ADR 1764 D1).
fn noted<T, E: std::fmt::Display>(r: Result<T, E>, what: &str, why: &RefCell<String>) -> Option<T> {
    r.map_err(|e| *why.borrow_mut() = format!("{what}: {e}")).ok()
}

/// The time of a cost (D3).
#[derive(Debug, Clone, PartialEq)]
pub enum Time {
    /// All factorisations, s.
    Known(f64),
    /// Not known: the longest single factorisation, s, if there is one, and why.
    Unknown(Option<f64>, String),
}

impl Time {
    /// The time that is known at least, s.
    fn least(&self) -> Option<f64> {
        match self {
            Time::Known(s) => Some(*s),
            Time::Unknown(one, _) => *one,
        }
    }
}

/// The pattern of the free equations of a model, with the counts made of it so far.
struct Matrix {
    a: CsrMatrix,
    /// Where the rows of each node start.
    blocks: Vec<usize>,
    /// Two coupled copies of the matrix stand for the real one: a sector at an index between the ends (D2).
    pair: bool,
    envelope: Option<(usize, f64)>,
    /// The matrix without the border of its wide unknowns, and the entries of the border: what `cg` makes its preconditioner
    /// from with linear equations (ADR 1756 D9); `None` where that is `a`.
    rest: Option<(CsrMatrix, usize)>,
    /// The parts that the contacts of `bodies` add when they are closed, and the entries that come of them.
    closed: [u64; 2],
}

impl Matrix {
    /// The free equations of `model`, also without those of the node set `held`; through the transformation of the solver
    /// where it takes that. The contacts of `bodies` join the surfaces that may meet (amendment 5).
    fn of(
        model: &SolidModel,
        held: Option<&str>,
        bodies: Option<&BodiesSetup>,
        why: &RefCell<String>,
    ) -> Option<Matrix> {
        let closed = Cell::new([0; 2]);
        let closed_entries = |m: &SolidModel, p: &[ContactPair], o: &ContactOptions| {
            let (entries, parts) =
                closed_entries_and_parts(m, p, o).map_err(|e| *why.borrow_mut() = format!("the contacts: {e}"))?;
            closed.set([parts, entries.len()].map(|n| n as u64));
            Ok::<_, ()>(entries)
        };
        let dofs = model.dof_map();
        let mut k = pattern(model.mesh(), &dofs);
        if let Some(b) = bodies.filter(|b| !b.contacts.is_empty()) {
            let entries = closed_entries(model, &b.pairs(), &b.options).ok()?;
            add_triplets(&mut k, &entries);
        }
        let mut extra = Vec::new();
        for &node in held.and_then(|s| model.mesh().node_set(s)).unwrap_or_default() {
            extra.extend((0..dofs.components(node)).map(|component| Prescribed {
                node,
                component,
                value: 0.0,
            }));
        }
        let mut rest = None;
        let (a, blocks) = if uses_transformation(model) {
            k.val.fill(1.0);
            let t = noted(transformation(model, &extra), EQUATIONS, why)?;
            let a = noted(t.reduce(&k, &vec![0.0; t.n_unknowns()]), EQUATIONS, why)?.0;
            // before there is a copy
            drop(k);
            let wide = wide_unknowns(&t);
            if !wide.is_empty() {
                let mut own = a.clone();
                let border = Border::take(&mut own, &wide);
                rest = Some((own, border.entries()));
            }
            let blocks = row_blocks(rest.as_ref().map_or(&a, |r| &r.0), &t, model);
            (a, blocks)
        } else {
            let fixed = noted(prescribed_equations(model, &extra), EQUATIONS, why)?;
            let system = noted(eliminate(&k, &vec![0.0; k.n], &fixed), EQUATIONS, why)?;
            let blocks = node_blocks(system.free(), &dofs);
            (system.matrix, blocks)
        };
        Some(Matrix {
            a,
            blocks,
            pair: false,
            envelope: None,
            rest,
            closed: closed.get(),
        })
    }

    /// `matrices`: how many real and complex matrices lie beside the factor.
    fn factor(
        &mut self,
        what: &'static str,
        kind: Kind,
        times: Option<usize>,
        held: usize,
        matrices: [u64; 2],
    ) -> Factorisation {
        let (mut unknowns, mut stored) = (self.a.n, self.a.col.len() as u64);
        let (mut entries, mut operations, mut supernodal, mut fronts) = (0, 0.0, 0, None);
        match kind {
            Kind::Envelope | Kind::ComplexEnvelope => {
                (entries, operations) = *self.envelope.get_or_insert_with(|| rcm_envelope(&self.a));
            }
            Kind::Supernodal => {
                if let Ok(s) = SupernodalAnalysis::nested_dissection(&self.a) {
                    (entries, operations) = (s.factor_entries(), s.operations());
                    fronts = Some(s.front_work());
                    supernodal = (s.storage_bytes() + s.peak_front_bytes(8)) as u64;
                }
            }
        }
        if self.pair {
            unknowns *= 2;
            stored *= 4;
            entries *= 4;
            operations *= 8.0;
        }
        Factorisation {
            what,
            kind,
            unknowns,
            entries,
            operations,
            times,
            held,
            bytes: match kind {
                Kind::Supernodal => supernodal,
                _ => envelope_bytes(unknowns, entries, kind == Kind::ComplexEnvelope),
            },
            matrices: stored * (16 * matrices[0] + 24 * matrices[1]),
            fronts,
            usual: None,
            note: None,
        }
    }

    /// The solve by conjugate gradients with `p` (amendment 6).
    fn preconditioned(&self, p: &CgPreconditioner) -> Preconditioned {
        // an entry of the border takes as much as one of the matrix
        let (a, beside) = self.rest.as_ref().map_or((&self.a, 0), |r| (&r.0, r.1));
        let (n, nz) = (a.n as u64, (a.col.len() + beside) as u64);
        let count = |level, rcm| ic_fill_count(a, &self.blocks, level, rcm);
        let (name, entries, made, counted) = match p {
            CgPreconditioner::BlockJacobi => ("block_jacobi", 0, 24 * n, true),
            CgPreconditioner::IncompleteCholesky(_) => {
                let entries = count(0, false).entries;
                ("ic0", entries, 12 * entries as u64, true)
            }
            CgPreconditioner::IncompleteCholeskyFill { level, ordering, .. } => {
                let rcm = *ordering == IcOrdering::NodeReverseCuthillMcKee;
                let c = count(*level, rcm);
                // above level 1 the lists with the levels beside the columns; then columns and values (F-1671, ADR 1753 D6)
                let lists = if *level > 1 { 8 * c.room } else { 0 };
                let mut made = (4 * c.entries + lists).max(12 * c.entries) as u64;
                if rcm {
                    // the permuted matrix, and its entries as a list with the room to sort them
                    made = (16 * nz + made).max(40 * nz);
                }
                ("ic_fill", c.entries, made, true)
            }
            _ => ("amg", 0, 0, false),
        };
        Preconditioned {
            name,
            unknowns: self.a.n,
            entries,
            // the whole matrix goes once the free one is taken from it
            bytes: (32 * nz).max(16 * nz + VECTORS * 8 * n + made),
            counted,
        }
    }

    /// The solve for eigenvalues: the shifted matrix and the Sturm count, both held at the end, more when a shift or a
    /// count is refused.
    fn eigen(&mut self, what: &'static str) -> Factorisation {
        self.factor(what, Kind::Envelope, None, 2, [6, 0])
    }
}

/// The vectors of the unknowns that a solve by conjugate gradients holds.
const VECTORS: u64 = 12;

/// The nodes and the elements of a mesh, bytes.
fn mesh_bytes(model: &SolidModel) -> u64 {
    let mesh = model.mesh();
    let of: usize = (0..mesh.n_elements()).map(|e| mesh.element_nodes(e).len()).sum();
    (24 * mesh.nodes().len() + 8 * of) as u64
}

/// The factorisation of a conduction (amendment 6). `None` when it cannot be prepared; the run then says why.
fn conduction((heat, tolerances): (&Conduction, &[Option<f64>]), mesh: &SolidMesh) -> Option<Factorisation> {
    let (a, free, summed) = heat.pattern_within(mesh, tolerances).ok()?;
    let points: Vec<Vec3> = free.iter().map(|&n| mesh.nodes()[n]).collect();
    let s = SupernodalAnalysis::with_order(&a, nested_dissection_order_with_points(&a, &points)).ok()?;
    let bytes = (s.storage_bytes() + s.peak_front_bytes(8)) as u64;
    // the list of the element entries with the room to sort it, before there is a factor
    let list = 36 * summed as u64;
    Some(Factorisation {
        what: "the conduction",
        kind: Kind::Supernodal,
        unknowns: a.n,
        entries: s.factor_entries(),
        operations: s.operations(),
        times: heat.is_linear().then_some(1),
        held: 1,
        bytes,
        matrices: (16 * a.col.len() as u64).max(list.saturating_sub(bytes)),
        fronts: Some(s.front_work()),
        usual: None,
        note: (!heat.is_linear()).then_some(EACH_STEP),
    })
}

const EQUATIONS: &str = "the equations";
/// The least and the most memory that measured runs with contacts took, over the estimate, rounded outwards:
/// without and with `condense` (ADR 1764, addendum 1).
const MEASURED: [f64; 2] = [1.0, 1.5];
const MEASURED_CONDENSED: [f64; 2] = [0.6, 1.0];
/// With `condense` and cells with nodes on their edges (ADR 1764, amendment 1).
const MEASURED_CONDENSED_EDGES: [f64; 2] = [0.5, 1.0];
/// The unknowns of the largest of these runs.
const MEASURED_TO: usize = 78_000;
/// What the system library of Linux keeps of the memory that an iteration of a contact gives back, over the bytes of a
/// factor: measured in one case (ADR 1764, addendum 2). Windows takes it back.
const KEPT: f64 = if cfg!(target_os = "linux") { 0.4 } else { 0.0 };
/// Where the runs of the range were measured.
const WHERE: &str = if cfg!(target_os = "linux") {
    "on Windows, and two small ones on Linux"
} else {
    "on Windows"
};
/// ADR 1764 D4.
const TWICE: &str =
    "the temperature changes the stiffness, and the sections are tightened at the reference temperature";
const AGAIN: &str = "the temperature changes the stiffness, and it is another from one solve to the next";
const SMALL: &str = "one factorisation takes less than half a minute";
const EACH_STEP: &str = "made in every step of the conduction";
const LESS_FILL: &str =
    "[solver] fill_level = 0 or preconditioner = \"block_jacobi\" needs less memory and more iterations";
const ABOVE: &str = "above the first natural frequency a complex factor is made in its place, with twice the memory";
/// ADR 1742: 5 to 8 solves with springs and one without, in its tests.
const OPEN: &str = "a body that starts open is brought to touch by a row of contact solves, which is not counted";
const WHOLE: &str = "the stiffness of one contact iteration";
/// ADR 1827 D7, D8.
const CONDENSED: &str =
    "with condense the bodies are factorised once and not in every iteration, and the iterations are not counted; a body that \
     its contact nodes do not hold is only found in the run, which then takes the whole factor and more memory";
const BOTH: &str =
    "the row of contact solves of a body that starts open, and that condense factorises the bodies less often, \
                    are not counted";
/// ADR 1827 D1, D2.
const YIELDING_WORDS: &str =
    "; the count is a rule from a few counted runs with metal that yields, and the range is a guess: a run can lie outside";
const STEPS: &str = "the time of the steps is not counted";
const CG: &str = "[solver] method = \"cg\" makes no factor";
const STATES: &str = "[fatigue.states] with [solver] method = \"cg\" makes no factor";
const SUPERNODAL: &str = "[nonlinear] factor = \"supernodal\" is smaller on most large meshes";

/// The number of states of a fatigue check with contacts or preloads, and its bodies.
fn states_of(setup: &SolidSetup) -> Option<(usize, &BodiesSetup)> {
    let Some(Part2Analysis::FatigueStates { states, .. }) = &setup.time_random else {
        return None;
    };
    let b = setup.bodies.as_ref()?;
    (!(b.contacts.is_empty() && b.preloads.is_empty())).then_some((states.len(), b))
}

/// The least and the most memory over the estimate in the measured runs of the kind of `setup` (ADR 1764 D5, D9); `None` with
/// bodies that start open, of which none was measured.
fn measured_range(setup: &SolidSetup, b: &BodiesSetup, condensed: bool) -> Option<[f64; 2]> {
    let on_edges = |k: ElementKind| k.is_solid() && k.nodes_per_element() > k.corners();
    (!b.open_start).then(|| match condensed {
        true if setup.model.mesh().blocks().iter().any(|b| on_edges(b.kind())) => MEASURED_CONDENSED_EDGES,
        true => MEASURED_CONDENSED,
        false => MEASURED,
    })
}

/// The elimination with which a run condenses the bodies (F-1771, ADR 1827 D7).
struct Condensed {
    factor: Factorisation,
    /// The most bytes beside the factor: the fronts with one dense matrix, or the dense matrices of the iterations.
    beside: u64,
    /// The bytes that a file can hold, and whether it does.
    file: (u64, bool),
}

/// What a run of `model` counts that condenses its bodies as `b` asks; `None` where it factors them whole (D8).
fn condensed(model: &SolidModel, b: &BodiesSetup, why: &RefCell<String>) -> Option<Condensed> {
    let o = &b.options;
    if o.condense == Condense::Off || o.coupled_friction {
        return None;
    }
    let equations = kept_equations(model, &b.pairs(), o).ok().filter(|e| !e.is_empty())?;
    let m = Matrix::of(model, None, None, why)?;
    let mut kept: Vec<usize> = if uses_transformation(model) {
        let t = transformation(model, &[]).ok()?;
        let t = t.t();
        let of = |&eq: &usize| t.col[t.row_ptr[eq]..t.row_ptr[eq + 1]].iter().copied();
        equations.iter().flat_map(of).collect()
    } else {
        let mut place = vec![Some(0); model.dof_map().n_equations()];
        for (eq, _) in prescribed_equations(model, &[]).ok()? {
            place[eq] = None;
        }
        (place.iter_mut().flatten().enumerate()).for_each(|(k, p)| *p = k);
        equations.iter().filter_map(|&eq| place[eq]).collect()
    };
    kept.sort_unstable();
    kept.dedup();
    let analysis = CondensedAnalysis::new(&m.a, &kept).ok()?;
    if kept.is_empty() || (o.condense == Condense::Auto && dearer(&m.a, &analysis, kept.len()).ok()?.is_some()) {
        return None;
    }
    // and the two unknowns of each section (ADR 1754)
    let dense = kept.len() + 2 * b.preloads.len();
    let (fronts, one) = (analysis.peak_front_bytes(), 4 * dense * (dense + 1));
    let (file, used) = (
        analysis.file_bytes(),
        matches!(o.condensed_factor, FactorStore::File(_)),
    );
    Some(Condensed {
        factor: Factorisation {
            what: "the bodies away from their contacts",
            kind: Kind::Supernodal,
            unknowns: m.a.n - kept.len(),
            entries: analysis.factor_entries(),
            operations: analysis.multiply_adds(),
            times: None,
            held: 1,
            bytes: (analysis.storage_bytes() - if used { file } else { 0 }) as u64,
            matrices: 0,
            fronts: Some(analysis.front_work()),
            usual: None,
            note: Some(CONDENSED),
        },
        beside: (fronts + one).max(dense_bytes(dense)) as u64,
        file: (file as u64, used),
    })
}

/// How often the run of `setup` condenses its bodies, least and most (ADR 1764 D4): once, and again for each solve whose
/// stiffness is not that of the solve before. `None` without `condense = "on"`, and with bodies that start open, whose
/// approach has springs.
fn condensations(setup: &SolidSetup) -> Option<[usize; 2]> {
    let b = setup.bodies.as_ref()?;
    if b.options.condense != Condense::On || b.contacts.is_empty() || b.open_start {
        return None;
    }
    // the reference, the field of the case, or that of a state of its own
    const REFERENCE: usize = 0;
    let stiff = ["e", "nu"];
    let table = |m: &Material| {
        matches!(m, Material::Tabulated { columns, .. } if columns.iter().any(|(name, v)| {
            stiff.contains(&name.as_str()) && v.windows(2).any(|w| w[0] != w[1])
        }))
    };
    let changes = setup.model.materials().iter().any(|(_, m)| table(m));
    let field = temperature_field(&setup.model).ok().flatten();
    let cold = |f: &[f64], reference: f64| f.iter().all(|t| *t == reference);
    let heat = setup.temperature.as_ref().filter(|_| changes);
    let common = match (heat, &field) {
        (Some(t), Some((f, _))) if cold(f, t.reference) => REFERENCE,
        (Some(_), _) => 1,
        (None, _) => REFERENCE,
    };
    let first = (!b.preloads.is_empty()).then_some(REFERENCE);
    let made = |solves: &[usize]| 1 + solves.windows(2).filter(|w| w[0] != w[1]).count();
    let Some(Part2Analysis::FatigueStates { states, .. }) = &setup.time_random else {
        let n = made(&first.into_iter().chain([common]).collect::<Vec<_>>());
        return Some([n, n]);
    };
    let of = |k: usize| match (&states[k].field, heat) {
        (Some(f), Some(t)) if !cold(f, t.reference) => 2 + k,
        (None, Some(_)) if states[k].loads.iter().any(|l| l == "temperature") => common,
        _ => REFERENCE,
    };
    let (order, passes): (Vec<usize>, _) = match &b.path {
        StatePath::Separate => ((0..states.len()).collect(), [1, 1]),
        StatePath::Cycle {
            order, judges_missing, ..
        } => {
            let place = |name: &String| states.iter().position(|s| s.name == *name);
            (order.iter().filter_map(place).collect(), cycle_passes(*judges_missing))
        }
    };
    Some(passes.map(|p| {
        let all = (0..p).flat_map(|_| order.iter().map(|&k| of(k)));
        made(&first.into_iter().chain(all).collect::<Vec<_>>())
    }))
}

impl Cost {
    /// The cost of a built case. `None` when its equations cannot be counted; [`Cost::counted`] says why.
    pub fn of(setup: &SolidSetup) -> Option<Cost> {
        Cost::counted(setup).ok()
    }

    /// The cost of a built case, or why there is none (F-1680, ADR 1764 D1).
    pub fn counted(setup: &SolidSetup) -> Result<Cost, String> {
        let why = RefCell::new("the matrix of the heat solution cannot be counted".to_string());
        Cost::count(setup, &why).ok_or_else(|| why.into_inner())
    }

    fn count(setup: &SolidSetup, why: &RefCell<String>) -> Option<Cost> {
        let mut c = Cost {
            factorisations: Vec::new(),
            iterative: false,
            preconditioned: None,
            conduction: None,
            conduction_most: false,
            layout: false,
            approximate: false,
            memory_bytes: 0,
            help: None,
            joint: (setup.bodies.iter()).any(|b| !(b.contacts.is_empty() && b.preloads.is_empty())),
            condensations: condensations(setup),
            states: setup.time_random.is_some(),
            yielding: None,
            yielding_memory: None,
            factor_file: None,
            measured: None,
        };
        if let Some(l) = &setup.layout {
            c.layout = true;
            c.memory_bytes = BASE + mesh_bytes(&setup.model) + noted(l.layout.bytes(), "the block", why)? as u64;
            return Some(c);
        }
        let held = setup.reduction.as_ref().map(|r| r.interface.as_str());
        let mut m = Matrix::of(&setup.model, held, setup.bodies.as_ref(), why)?;
        let mut dense = 0;
        if let Some(r) = &setup.reduction {
            let interior = m.a.n;
            let interface = Matrix::of(&setup.model, None, None, why)?.a.n.saturating_sub(interior);
            // the coupling blocks of the stiffness and the mass, both ways, and the constraint modes
            dense = 5 * 8 * (interior * interface) as u64;
            c.push(m.factor("the interior stiffness", Kind::Envelope, Some(1), 1, [4, 0]));
            if (r.options.modes > 0 || r.options.cutoff.is_some()) && interior > r.options.dense_limit {
                let mut f = m.eigen("the modes with the interface held");
                f.held = 3;
                c.push(f);
            }
        } else if !setup.superelements.is_empty() {
            c.approximate = true;
            match &setup.analysis {
                SolidAnalysis::Static(o) => c.solve(&mut m, "the combined stiffness", o),
                SolidAnalysis::Modal(_) => c.push(m.eigen("the modes of the combined model")),
            }
        } else if let Some((n, b)) = states_of(setup) {
            // ADR 1737 D15: tightened once, then each state; a cycle goes through them again until it repeats
            let first = usize::from(!b.preloads.is_empty());
            let passes = match b.path {
                StatePath::Cycle { judges_missing, .. } => cycle_passes(judges_missing),
                StatePath::Separate => [1, 1],
            };
            if b.contacts.is_empty() {
                // the states have one factor, unless their temperatures change the stiffness
                c.cut_sections(&mut m, first + if setup.temperature.is_some() { n } else { 1 });
            } else {
                let steps = passes.map(|p| (first + p * n) * b.options.steps);
                dense = c.contact(&mut m, steps, b, Some(setup), why);
            }
        } else if let Some(a) = &setup.time_random {
            c.part2(a, &mut m);
        } else if let Some(AdvancedAnalysis::DirectHarmonic { frequencies, .. }) = &setup.advanced {
            let n = Some(frequencies.len());
            c.push(m.factor("the matrix of one frequency", Kind::ComplexEnvelope, n, 1, [2, 1]));
        } else if let Some(a) = &setup.dynamic {
            c.dynamic(a, &mut m);
        } else if let Some(a) = &setup.intermediate {
            match a {
                IntermediateAnalysis::Buckling { static_options, .. } => {
                    c.solve(&mut m, "the static solve before", static_options);
                    c.push(m.eigen("the load factors"));
                }
                IntermediateAnalysis::PrestressedModal { static_options, .. } => {
                    c.solve(&mut m, "the static solve before", static_options);
                    c.push(m.eigen("the modes"));
                }
                IntermediateAnalysis::Rotating { options, .. } => c.rotating(&mut m, options),
            }
        } else if let Some(n) = &setup.nl_transient {
            c.push(m.factor("the mass matrix", Kind::Envelope, Some(1), 1, [2, 0]));
            c.newton(&mut m, "the tangent of one iteration", n.options.newton.factor);
        } else if let Some(n) = &setup.nonlinear {
            c.newton(&mut m, "the tangent of one iteration", n.options.factor);
            if n.options.factor == DirectFactor::Envelope {
                c.help = Some(SUPERNODAL);
            }
        } else if let (Some(b), Some(y)) = (&setup.bodies, &setup.yielding) {
            c.contact(&mut m, [y.load_steps(b); 2], b, None, why);
            c.yields(y.load_steps(b), b, &setup.model, &m, why)?;
        } else if let Some(b) = setup.bodies.as_ref().filter(|b| !b.contacts.is_empty()) {
            // a preload is tightened first and then loaded
            let stages = if b.preloads.is_empty() { 1 } else { 2 };
            dense = c.contact(&mut m, [stages * b.options.steps; 2], b, Some(setup), why);
        } else if setup.bodies.as_ref().is_some_and(|b| !b.preloads.is_empty()) {
            // tightened, then under load, each on its own cut model
            c.cut_sections(&mut m, 2);
        } else {
            match &setup.analysis {
                SolidAnalysis::Static(o) => {
                    c.solve(&mut m, "the stiffness", o);
                    if !c.iterative {
                        c.help = Some(CG);
                    }
                }
                SolidAnalysis::Modal(_) => c.push(m.eigen("the modes")),
            }
        }
        if setup.bodies.as_ref().is_some_and(|b| !b.contacts.is_empty()) {
            dense += (KEPT * c.largest().map_or(0, |f| f.bytes) as f64) as u64;
        }
        let largest = c.factorisations.iter().map(|f| f.held as u64 * f.bytes + f.matrices);
        let matrices = 16 * 2 * m.a.col.len() as u64;
        c.memory_bytes = BASE + dense + largest.max().unwrap_or(0).max(matrices);
        if let Some(range) = &mut c.yielding_memory {
            // until here the sum beside the factor with open contacts, and that factor
            let [beside, open] = *range;
            c.memory_bytes += beside;
            let closed = c.factorisations.iter().map(|f| f.bytes).max().unwrap_or(0);
            let all_open = c.memory_bytes - closed + open.min(closed);
            *range = [
                (YIELDING_MEMORY[0] * all_open as f64) as u64,
                (YIELDING_MEMORY[1] * c.memory_bytes as f64) as u64,
            ];
        }
        if let Some(p) = &c.preconditioned {
            c.memory_bytes = c.memory_bytes.max(BASE + mesh_bytes(&setup.model) + p.bytes);
        }
        let heat = setup
            .temperature
            .as_ref()
            .and_then(|t| Some((t.heat.as_ref()?, &t.tolerances[..])));
        if let Some(heat) = heat {
            let f = conduction(heat, setup.model.mesh())?;
            let most = BASE + mesh_bytes(&setup.model) + f.bytes + f.matrices;
            c.conduction_most = most > c.memory_bytes;
            c.memory_bytes = c.memory_bytes.max(most);
            c.conduction = Some(f);
        }
        Some(c)
    }

    fn push(&mut self, f: Factorisation) {
        self.factorisations.push(f);
    }

    /// A static solve by the options of `[solver]`.
    fn solve(&mut self, m: &mut Matrix, what: &'static str, o: &StaticOptions) {
        match o.solver {
            StaticSolver::Direct => self.push(m.factor(what, Kind::Envelope, Some(1), 1, [2, 0])),
            StaticSolver::SupernodalDirect => self.push(m.factor(what, Kind::Supernodal, Some(1), 1, [2, 0])),
            _ => {
                self.iterative = true;
                self.help = Some(LESS_FILL);
                if let StaticSolver::PreconditionedCg { preconditioner, .. } = &o.solver {
                    self.preconditioned = Some(m.preconditioned(preconditioner));
                    if self.preconditioned.as_ref().is_some_and(|p| p.entries == 0) {
                        self.help = None;
                    }
                }
            }
        }
    }

    fn newton(&mut self, m: &mut Matrix, what: &'static str, factor: DirectFactor) {
        let kind = match factor {
            DirectFactor::SupernodalNestedDissection => Kind::Supernodal,
            _ => Kind::Envelope,
        };
        self.push(m.factor(what, kind, None, 1, [2, 0]));
    }

    /// `times` linear solves of a model with cut sections.
    fn cut_sections(&mut self, m: &mut Matrix, times: usize) {
        self.approximate = true;
        let what = "the stiffness with the cut sections";
        self.push(m.factor(what, Kind::Supernodal, Some(times), 1, [2, 0]));
    }

    /// The Newton iterations of a contact, each with a factor of the whole stiffness, or once with one of the bodies alone;
    /// `steps`: the load steps of the run, least and most; `setup`: the case, unless its metal yields. The bytes beside the
    /// factor and the matrices.
    fn contact(
        &mut self,
        m: &mut Matrix,
        steps: [usize; 2],
        b: &BodiesSetup,
        setup: Option<&SolidSetup>,
        why: &RefCell<String>,
    ) -> u64 {
        // a contact that stays open has fewer entries than the pattern
        self.approximate = true;
        let apart = setup.and_then(|s| condensed(&s.model, b, why));
        self.measured = setup.and_then(|s| measured_range(s, b, apart.is_some()));
        if let Some(mut c) = apart {
            c.factor.matrices = 2 * 16 * m.a.col.len() as u64;
            let beside = c.beside + m.closed[0] * CONTACT_ENTRY[0] + m.closed[1] * CONTACT_ENTRY[1];
            if !b.open_start {
                if c.file.1 {
                    // none of the measured runs had its factor in a file
                    self.measured = None;
                }
                self.factor_file = Some(c.file);
                self.push(c.factor);
                return beside;
            }
            // the approach with its springs takes the whole factor
            let mut f = m.factor(WHOLE, Kind::Supernodal, None, 1, [2, 0]);
            let more = (c.factor.bytes + beside).saturating_sub(f.bytes);
            f.note = Some(BOTH);
            self.push(f);
            return more;
        }
        let mut f = m.factor(WHOLE, Kind::Supernodal, None, 1, [2, 0]);
        f.note = b.open_start.then_some(OPEN);
        f.usual = f.note.is_none().then(|| [0, 1].map(|k| CONTACT_SOLVES[k] * steps[k]));
        self.push(f);
        0
    }

    /// What a run with metal that yields needs beside [`Cost::contact`] (ADR 1827 D1, D3, D4): the count, and for now the
    /// bytes beside the factor and those of a factor with open contacts.
    fn yields(
        &mut self,
        steps: usize,
        b: &BodiesSetup,
        model: &SolidModel,
        closed: &Matrix,
        why: &RefCell<String>,
    ) -> Option<()> {
        let mesh = model.mesh();
        let on_edges = mesh
            .blocks()
            .iter()
            .any(|b| b.kind().nodes_per_element() > b.kind().corners());
        let [of_stage, of_step] = YIELDING_SOLVES[usize::from(on_edges)];
        let rough = b.pairs().iter().any(|p| p.friction > 0.0);
        let times = if rough {
            YIELDING_ROUGH * steps
        } else {
            of_stage * (steps / b.options.steps.max(1)) + of_step * steps
        };
        if let Some(f) = self.factorisations.last_mut().filter(|f| f.usual.is_some()) {
            f.usual = Some([times.div_ceil(2), 2 * times]);
            self.yielding = Some(times);
        }
        // the gradients of the nodes at each integration point, and some 50 numbers of its state
        let state: usize = (mesh.blocks().iter())
            .map(|b| {
                let (nodes, points) = match b.kind() {
                    ElementKind::Tet4 => (4, 1),
                    ElementKind::Tet10 => (10, 4),
                    ElementKind::Hex8 => (8, 8),
                    k => (k.nodes_per_element(), 27),
                };
                b.connectivity().len() / b.kind().nodes_per_element() * (24 * nodes + points * (24 * nodes + 400))
            })
            .sum();
        // two copies are counted with the factor
        let beside = (YIELDING_MATRICES - 2) * 16 * closed.a.col.len() as u64 + state as u64;
        let mut open = Matrix::of(model, None, None, why)?;
        let open = open
            .factor("with open contacts", Kind::Supernodal, None, 1, [2, 0])
            .bytes;
        self.yielding_memory = Some([beside, open]);
        Some(())
    }

    fn rotating(&mut self, m: &mut Matrix, o: &RotatingOptions) {
        if o.stress_stiffening {
            self.solve(m, "the static solve of the speed", &o.static_options);
        }
        self.push(m.eigen("the modes of one speed"));
    }

    fn dynamic(&mut self, a: &DynamicAnalysis, m: &mut Matrix) {
        match a {
            DynamicAnalysis::CyclicModal { harmonics, .. } => {
                m.pair = harmonics.iter().any(|&k| k > 0);
                self.approximate = m.pair;
                self.push(m.eigen("the modes of one harmonic index"));
            }
            DynamicAnalysis::Harmonic { static_correction, .. } => {
                self.push(m.eigen("the modes"));
                if *static_correction {
                    self.push(m.factor("the static correction", Kind::Envelope, Some(1), 1, [2, 0]));
                }
            }
            DynamicAnalysis::Transient { modal, .. } => {
                if modal.is_some() {
                    self.push(m.eigen("the modes of the start"));
                }
                let what = "the matrix of a step and the mass matrix";
                let mut f = m.factor(what, Kind::Envelope, Some(2), 2, [5, 0]);
                f.note = Some(STEPS);
                self.push(f);
            }
        }
    }

    fn part2(&mut self, a: &Part2Analysis, m: &mut Matrix) {
        match a {
            Part2Analysis::TimeStepping { options, .. } => {
                self.newton(m, "the tangent of one iteration", options.newton.factor);
            }
            Part2Analysis::Fatigue { alternating, .. } => {
                self.push(m.factor("the mean case", Kind::Envelope, Some(1), 1, [2, 0]));
                let lossy = |(_, x): &(String, Material)| matches!(x, Material::Viscoelastic { .. });
                let mut f = if alternating.materials().iter().any(lossy) {
                    m.factor("the alternating case", Kind::ComplexEnvelope, Some(1), 1, [2, 1])
                } else {
                    m.factor("the alternating case", Kind::Envelope, Some(1), 1, [3, 1])
                };
                f.note = (f.kind == Kind::Envelope).then_some(ABOVE);
                self.push(f);
                self.help = Some(STATES);
            }
            Part2Analysis::FatigueStates { solver, .. } => {
                self.solve(m, "the states", solver);
                if !self.iterative {
                    self.help = Some(CG);
                }
            }
            Part2Analysis::Coriolis { options, sector, .. } => {
                m.pair = *sector;
                self.approximate = *sector;
                self.rotating(m, options);
            }
            Part2Analysis::Random { harmonic, .. } => {
                self.push(m.eigen("the modes"));
                if harmonic.static_correction {
                    self.push(m.factor("the static correction", Kind::Envelope, Some(1), 1, [2, 0]));
                }
            }
        }
    }

    /// The factorisation with the most memory.
    fn largest(&self) -> Option<&Factorisation> {
        self.factorisations.iter().max_by_key(|f| f.held as u64 * f.bytes)
    }

    /// The time by the rates of this machine, from a trial of the loops of each kind (D3).
    pub fn time(&self) -> Time {
        if self.layout {
            return Time::Unknown(None, "a layout says the time of its rounds when they begin".into());
        }
        let each = self.factorisations.iter().map(seconds);
        let each: Vec<f64> = each.collect();
        let longest = each.iter().copied().reduce(f64::max);
        if self.iterative {
            return Time::Unknown(longest, "the number of iterations of cg is not known before".into());
        }
        let mut sum = self.conduction.as_ref().map_or(0.0, seconds);
        for (f, s) in self.factorisations.iter().zip(&each) {
            match f.times {
                Some(_) if f.note == Some(STEPS) => return Time::Unknown(longest, STEPS.into()),
                Some(n) => sum += n as f64 * s,
                None => {
                    let mut why = format!("how often {} is factorised is not known before", f.what);
                    if let (Some([a, b]), Some([from, to])) = (f.usual, self.usual_seconds(*s)) {
                        why += &format!(", as a rule {a} to {b} times, {from:.0} s to {to:.0} s for the run");
                    }
                    if self.yielding.is_some() {
                        why += YIELDING_WORDS;
                    }
                    if let Some(n) = f.note {
                        why += &format!("; {n}");
                    }
                    return Time::Unknown(longest, why);
                }
            }
        }
        Time::Known(sum)
    }

    /// The time of the run, s, least and most, from that of its only factorisation, `one`, and how often it is made as a rule.
    pub fn usual_seconds(&self, one: f64) -> Option<[f64; 2]> {
        match &self.factorisations[..] {
            [_] if self.yielding.is_some() => self.yielding.map(|n| {
                let run = n as f64 * one;
                [run / YIELDING_RANGE, run * YIELDING_RANGE]
            }),
            [f] => f.usual.map(|[a, b]| [a as f64 * one / RANGE, b as f64 * one * RANGE]),
            _ => None,
        }
    }

    /// The memory that a run with contacts takes by the measured ones, least and most, bytes (ADR 1764 D5).
    pub fn memory_range(&self) -> Option<[u64; 2]> {
        if self.yielding_memory.is_some() {
            return self.yielding_memory.filter(|_| !self.conduction_most);
        }
        let of = |x: f64| (x * self.memory_bytes as f64) as u64;
        self.measured.filter(|_| !self.conduction_most).map(|r| r.map(of))
    }

    /// One sentence when `free` bytes are less than the case needs (D6).
    pub fn warning(&self, free: Option<u64>) -> Option<String> {
        let free = free.filter(|&f| f < self.memory_bytes)?;
        let first = self.conduction.as_ref().filter(|_| self.conduction_most);
        let what = match first.or(self.largest()) {
            Some(f) => format!(
                "the largest factorisation is that of {} with {} unknowns, {} a factor",
                f.what,
                f.unknowns,
                gb(f.bytes)
            ),
            None => match &self.preconditioned {
                Some(p) if p.entries > 0 => format!(
                    "the preconditioner {} has {} entries beside a matrix of {} unknowns",
                    p.name, p.entries, p.unknowns
                ),
                _ if self.layout => "the matrices and the fields of the block take that".into(),
                _ => "the matrix alone takes that".into(),
            },
        };
        let help = self.help.filter(|_| !self.conduction_most);
        let help = help.map(|h| format!("{h}; ")).unwrap_or_default();
        Some(format!(
            "this run needs about {} of memory and {} are free: {what}; {help}a coarser mesh needs less",
            gb(self.memory_bytes),
            gb(free)
        ))
    }

    /// Why a run may not start under the memory limit `limit`, bytes, if it may not (F-1668, ADR 1750 D2).
    pub fn refusal(&self, limit: u64) -> Option<String> {
        let help = self.help.map(|h| format!("{h}; ")).unwrap_or_default();
        (self.memory_bytes > limit).then(|| {
            format!(
                "this run needs about {} of memory, more than its limit of {}: it does not start; {help}a coarser mesh needs \
                 less",
                gb(self.memory_bytes),
                gb(limit)
            )
        })
        .filter(|_| !self.may_fit(limit))
        .map(|m| match self.memory_range() {
            // the limit rounded up, so that the number in the message is enough
            Some([least, most]) => format!(
                "{m}; {}; a memory limit of {:.1} GB or more lets it start, and it still ends itself before it passes that limit",
                self.took(least, most),
                (least as f64 / 1e8).ceil() / 10.0
            ),
            None => m,
        })
    }

    /// The memory with the factor of condensed bodies in a file, and with it in memory, bytes (ADR 1866 D5).
    pub fn with_file_and_without(&self) -> Option<[u64; 2]> {
        let (file, used) = self.factor_file.filter(|_| !self.conduction_most)?;
        let more = ((1.0 + KEPT) * file as f64) as u64;
        Some(if used {
            [self.memory_bytes, self.memory_bytes + more]
        } else {
            [self.memory_bytes.saturating_sub(more), self.memory_bytes]
        })
    }

    /// The memory range in words.
    fn took(&self, least: u64, most: u64) -> String {
        if self.yielding_memory.is_some() {
            return with_yielding(least, most);
        }
        measured(least, most)
    }

    /// Whether a run with this estimate can keep to `limit` by the measured ones, though the estimate is above it.
    fn may_fit(&self, limit: u64) -> bool {
        self.memory_bytes > limit && self.memory_range().is_some_and(|r| r[0] <= limit)
    }

    /// What a run says that starts though its estimate is above the memory limit `limit` (ADR 1764 D6).
    pub fn close(&self, limit: u64) -> Option<String> {
        let [least, most] = self.memory_range().filter(|_| self.may_fit(limit))?;
        Some(format!(
            "this run needs about {} of memory, more than its limit of {}, but {}: it may fit, so it is not refused; it ends itself before it passes the limit",
            gb(self.memory_bytes),
            gb(limit),
            self.took(least, most)
        ))
    }

    /// The free memory, asked only for a case that needs [`TELL_BYTES`].
    pub fn free_memory(&self) -> Option<u64> {
        (self.memory_bytes >= TELL_BYTES).then(memory::free_memory).flatten()
    }

    /// The memory, the factorisations and the warning, as every reply holds them (D5).
    pub fn to_json(&self, free: Option<u64>) -> Value {
        let of = |f: &Factorisation| {
            let mut v = json!({"what": f.what, "kind": f.kind.name(), "unknowns": f.unknowns, "entries": f.entries,
                "bytes": f.bytes, "times": f.times});
            if let Some(n) = f.note {
                v["note"] = json!(n);
            }
            if let Some(n) = f.usual {
                v["usual_times"] = json!(n);
            }
            v
        };
        let mut v = json!({"memory_bytes": self.memory_bytes, "free_memory_bytes": free,
            "factorisations": self.factorisations.iter().map(of).collect::<Vec<_>>(),
            "warning": self.warning(free)});
        if self.approximate {
            v["approximate"] = json!(true);
        }
        if self.iterative {
            v["iterative"] = json!(match &self.preconditioned {
                Some(p) if p.counted => "cg makes no factor: the matrices and its preconditioner are counted",
                _ => "cg makes no factor: the matrices alone are counted, its preconditioner is not",
            });
        }
        if let Some(p) = &self.preconditioned {
            v["preconditioner"] = json!({"name": p.name, "unknowns": p.unknowns, "entries": p.entries,
                "bytes": p.bytes, "counted": p.counted});
        }
        if let Some(f) = &self.conduction {
            v["conduction"] = of(f);
        }
        if let Some(range) = self.memory_range() {
            v["memory_range_bytes"] = json!(range);
            if self.yielding_memory.is_some() {
                v["memory_range_why"] = json!("by the count with all contacts open and with all closed");
            }
        }
        if let (Some((file, used)), Some([with, without])) = (self.factor_file, self.with_file_and_without()) {
            v["condensed_factor"] = json!({"in": if used { "file" } else { "memory" }, "file_bytes": file,
                "memory_bytes_with_file": with, "memory_bytes_without": without});
        }
        if let Some([least, most]) = self.condensations {
            v["condensations"] = if least == most {
                json!(least)
            } else {
                json!([least, most])
            };
        }
        if let Some(again) = self.condensations.and_then(|n| again(n, self.states)) {
            v["condensed_again"] = json!(again);
        }
        v
    }

    /// [`Cost::to_json`] on the way of a start, where the free memory is not asked (amendment 8): it says so for a case that
    /// would have been told it.
    pub fn to_json_before_start(&self) -> Value {
        let mut v = self.to_json(None);
        if self.memory_bytes >= TELL_BYTES {
            v["free_memory_why"] = json!(NOT_ASKED);
        }
        v
    }

    /// `estimate` of a check: [`Cost::reply`], and for contacts and preloads the memory at every size (ADR 1764 D2).
    pub fn check(&self) -> Option<Value> {
        self.reply().or_else(|| {
            let small = Time::Unknown(None, SMALL.into());
            self.joint.then(|| {
                let mut v = self.to_json(None);
                add_time(&mut v, &small);
                v
            })
        })
    }

    /// `estimate` of a reply, for a case above the limits of D5.
    pub fn reply(&self) -> Option<Value> {
        let mut v = self.reply_without_free()?;
        self.tell_free(&mut v);
        Some(v)
    }

    /// Asks for the free memory and puts it, with its warning, into the reply `v`.
    pub fn tell_free(&self, v: &mut Value) {
        let free = self.free_memory();
        v["free_memory_bytes"] = json!(free);
        v["warning"] = json!(self.warning(free));
    }

    /// [`Cost::reply`] as far as it can be made before a start; [`Cost::tell_free`] completes it.
    pub fn reply_without_free(&self) -> Option<Value> {
        let much = self.memory_bytes >= TELL_BYTES;
        let work: f64 = self.factorisations.iter().map(|f| f.operations).sum();
        if !much && work < TRIAL_WORK {
            return None;
        }
        let time = self.time();
        if !much && time.least().unwrap_or(0.0) * RANGE < TELL_SECONDS {
            return None;
        }
        let mut v = self.to_json(None);
        add_time(&mut v, &time);
        if let Time::Unknown(Some(one), _) = time {
            if let Some(range) = self.usual_seconds(one) {
                v["usual_seconds_range"] = json!(range);
            }
        }
        Some(v)
    }
}

/// `seconds` and its range, or why there is none and the time of one factorisation.
fn add_time(v: &mut Value, time: &Time) {
    let range = |s: f64| json!([s / RANGE, s * RANGE]);
    match time {
        Time::Known(s) => {
            v["seconds"] = json!(s);
            v["seconds_range"] = range(*s);
        }
        Time::Unknown(one, why) => {
            v["seconds"] = Value::Null;
            v["why"] = json!(why);
            if let Some(s) = one {
                v["one_factorisation_seconds_range"] = range(*s);
            }
        }
    }
}

/// `estimate` of a check from [`Cost::counted`], with the reason in the place of a count that failed (ADR 1764 D1).
pub fn checked(cost: &Result<Cost, String>) -> Option<Value> {
    match cost {
        Ok(c) => c.check(),
        Err(why) => Some(json!({"memory_bytes": null, "why_not": why})),
    }
}

/// What a run expects of itself before its solve, at every size: an `estimate` without the free memory (F-1771, ADR 1827
/// D10).
pub fn expected(cost: &Result<Cost, String>) -> Value {
    let c = match cost {
        Ok(c) => c,
        Err(why) => return json!({"memory_bytes": null, "why_not": why}),
    };
    let mut v = c.reply_without_free().unwrap_or_else(|| {
        let mut v = c.to_json(None);
        add_time(&mut v, &Time::Unknown(None, SMALL.into()));
        v
    });
    if let Some(v) = v.as_object_mut() {
        v.remove("free_memory_bytes");
        v.remove("warning");
    }
    v
}

/// What a run took, beside `expected`, for its reply: `seconds` in all, and the most memory it held, which on Windows is only
/// asked for from 10 s on (D10).
pub fn took(expected: Value, seconds: f64) -> Value {
    let short = cfg!(windows) && seconds < 10.0;
    let most = if short { None } else { memory::peak() };
    let mut v = json!({"expected": expected, "took": {"seconds": seconds, "memory_bytes": most}});
    if most.is_none() {
        v["took"]["why"] = json!(if short {
            "on Windows the memory is asked for only after a run of 10 s or more"
        } else {
            "this system does not tell it"
        });
    }
    // ADR 1911 D2
    let passes = spent::take();
    if !passes.is_empty() {
        v["took"]["passes"] = json!(passes);
    }
    v
}

/// [`took`] as one line. Below 10 s it has no number of the run, so that two short runs of one case say the same (ADR 1827
/// D17).
pub fn say_took(cost: &Value) -> String {
    let (e, t) = (&cost["expected"], &cost["took"]);
    let memory = match t["memory_bytes"].as_u64() {
        Some(n) => format!("{} of memory at most", gb(n)),
        None => format!("memory not known ({})", t["why"].as_str().unwrap_or_default()),
    };
    let range = &e["memory_range_bytes"];
    let told = match (e["memory_bytes"].as_u64(), range[0].as_u64(), range[1].as_u64()) {
        (Some(n), Some(a), Some(b)) => format!("about {} ({} to {})", gb(n), gb(a), gb(b)),
        (Some(n), ..) => format!("about {}", gb(n)),
        _ => "not known".into(),
    };
    let seconds = t["seconds"].as_f64().unwrap_or_default();
    if seconds < 10.0 {
        return format!("less than 10 s in all; expected before: {told}");
    }
    format!("{memory} and {seconds:.1} s in all; expected before: {told}")
}

/// The `estimate` of a reply as one line.
pub fn say(e: &Value) -> String {
    if let Some(why) = e["why_not"].as_str() {
        return format!("memory and time are not known before the run: {why}");
    }
    let span = |v: &Value| -> Option<String> {
        let [a, b] = [v[0].as_f64()?, v[1].as_f64()?];
        Some(format!("{a:.0} s to {b:.0} s"))
    };
    let time = match (span(&e["seconds_range"]), span(&e["one_factorisation_seconds_range"])) {
        (Some(s), _) => s,
        (None, Some(s)) => format!("{s} for one factorisation, {}", e["why"].as_str().unwrap_or_default()),
        _ => format!("time not known, {}", e["why"].as_str().unwrap_or_default()),
    };
    let about = if e["approximate"] == true {
        "approximately"
    } else {
        "about"
    };
    let again = match (&e["condensations"], e["condensed_again"].as_str()) {
        (n, Some(why)) if n.is_u64() => format!("; the bodies are condensed {n} times: {why}"),
        (n, Some(why)) => format!("; the bodies are condensed {} to {} times: {why}", n[0], n[1]),
        _ => String::new(),
    };
    let range = &e["memory_range_bytes"];
    let range = match (range[0].as_u64(), range[1].as_u64()) {
        (Some(a), Some(b)) if e["memory_range_why"].is_string() => format!(" ({})", with_yielding(a, b)),
        (Some(a), Some(b)) => format!(" ({})", measured(a, b)),
        _ => String::new(),
    };
    let file = &e["condensed_factor"];
    let [size, with, without] =
        ["file_bytes", "memory_bytes_with_file", "memory_bytes_without"].map(|k| file[k].as_u64());
    let file = match (size, with, without) {
        (Some(size), _, Some(without)) if file["in"] == "file" => format!(
            "; the factor of the bodies lies in a file of {}, and in memory the run needs about {}",
            gb(size),
            gb(without)
        ),
        (Some(size), Some(with), _) => format!(
            "; with condensed_factor = \"file\" about {} and a file of {}",
            gb(with),
            gb(size)
        ),
        _ => String::new(),
    };
    format!(
        "{about} {} of memory{range}, {time}{again}{file}",
        gb(e["memory_bytes"].as_u64().unwrap_or(0))
    )
}

static COUNTING: AtomicBool = AtomicBool::new(false);

/// Says for [`ended`] whether this program is still before the refusal by the estimate: it reads the case and counts.
pub fn counting(yes: bool) {
    COUNTING.store(yes, Ordering::SeqCst);
}

/// What a run says that ends itself, with `held` bytes, before it passes its limit (ADR 1750 D3).
///
/// While the program still counts ([`counting`]) nothing of the run has begun, and it says that the run does not start (ADR
/// 1779, amendment 1).
pub fn ended(held: u64, limit: u64) -> String {
    if COUNTING.load(Ordering::SeqCst) {
        let size = |n: u64| {
            if n < 100_000_000 {
                format!("{} MB", n / 1_000_000)
            } else {
                gb(n)
            }
        };
        return format!(
            "to read the case and count its memory took {} already, which could have passed the limit of {} at the next moment: the run \
             does not start; a coarser mesh needs less",
            size(held),
            size(limit)
        );
    }
    format!(
        "the run held {} of memory and could have passed its limit of {} at the next moment: it has ended itself, and nothing of the solve is \
         kept but what --checkpoint saved, or the state of the last round of a run in rounds; the check of the case says what it needs and what needs less",
        gb(held),
        gb(limit)
    )
}

/// The range of [`Cost::memory_range`] in words.
fn measured(least: u64, most: u64) -> String {
    format!(
        "measured runs of this kind, {WHERE}, up to {MEASURED_TO} unknowns, took {} to {} for such an estimate",
        gb(least),
        gb(most)
    )
}

/// The same for metal that yields (ADR 1827 D4).
fn with_yielding(least: u64, most: u64) -> String {
    format!(
        "{} with open contacts to {} with closed ones, by the count and a guess of what it leaves out",
        gb(least),
        gb(most)
    )
}

/// `3.5 GB`.
fn gb(bytes: u64) -> String {
    format!("{:.1} GB", bytes as f64 / 1e9)
}

/// The time of the factor `f` on this machine, s (D3).
fn seconds(f: &Factorisation) -> f64 {
    let width = f.entries / f.unknowns.max(1);
    match (f.kind, &f.fronts) {
        (Kind::Supernodal, Some(w)) => w.seconds(FRONT_TRIAL_S),
        (Kind::ComplexEnvelope, _) => f.operations / rcfd_linalg::cskyline::row_rate(width, TRIAL_S, f.operations),
        _ => f.operations / rcfd_linalg::skyline::row_rate(width, TRIAL_S, f.operations),
    }
}
