//! Coulomb friction of the contact solve (F-1615, ADR 1698), small displacements.
//!
//! Each contactor point keeps a tangential multiplier `l_T` from load step to load step. With the slip `g_T` since the start
//! of the step, the area `A` and the tangential penalty `e_T`, the trial force `t* = l_T - e_T A g_T` holds while
//! `|t*| <= b`, and is `b t*/|t*|` beyond. The bound `b` is `mu` times the normal multiplier, held during a Newton solve, so
//! the tangent is symmetric; the updates after each solve carry the current normal force into it. With
//! [`ContactOptions::coupled_friction`] the bound follows the normal force inside the Newton solve, and the tangent is not
//! symmetric.
//!
//! With the bound held the Newton method is the primal-dual one (F-1673, ADR 1755): the tangent of a sliding point takes the
//! friction force from [`Dual`], which follows the steps taken, in the place of the direction of the present trial force. The
//! two agree at the end. Before, the points of a fine mesh took many iterations to find their directions.

use super::*;

/// The model with those of its loads that `loads` keeps, by their index, and with 0 for the prescribed values that `values`
/// drops, by node set and component: the end of a [`Stage`] on which only a part of the loading acts. Linear constraints
/// keep their values.
pub fn part_of(model: &SolidModel, loads: impl Fn(usize) -> bool, values: impl Fn(&str, usize) -> bool) -> SolidModel {
    let constraints = model.constraints().iter().map(|c| match c {
        Constraint::Displacement { set, component, .. } if !values(set, *component) => {
            Constraint::displacement(set, *component, 0.0)
        }
        c => c.clone(),
    });
    let kept = model.loads().iter().enumerate().filter(|(i, _)| loads(*i));
    model.on_mesh(
        model.mesh().clone(),
        constraints.collect(),
        kept.map(|(_, l)| l.clone()).collect(),
    )
}

/// The bound of a point agrees with `mu` times its normal force within this share of the pair's largest normal force.
const BOUND_TOLERANCE: f64 = 1e-10;

/// The largest relative residual that a solve may end with when rounding keeps it from falling further (ADR 1698, ADR 1734).
pub(super) const ROUNDED: f64 = 1e-8;

/// A Newton step cut below this share of its length leaves the solve where it is (F-1678, ADR 1762).
pub(super) const STANDS: f64 = 1e-6;

/// A stage of a loading ([`solve_stages`]): in `steps` equal steps the loads and the prescribed values go linearly from
/// those of the stage before to those of `model`, `prescribed` and `forces`.
#[derive(Debug, Clone)]
pub struct Stage<'a> {
    /// The body with its loads and constraints at the end of the stage. All stages of a call have the same mesh, materials
    /// and constrained unknowns.
    pub model: &'a SolidModel,
    /// Prescribed values at the end of the stage, besides those of the model.
    pub prescribed: Vec<Prescribed>,
    /// Nodal forces at the end of the stage, besides those of the model.
    pub forces: Vec<NodalForceAt>,
    /// The load steps of the stage, at least 1.
    pub steps: usize,
    /// The springs that hold a body that does not touch yet (F-1660, ADR 1742); those of the first stage are in the stiffness.
    pub(super) hold: Option<super::approach::Hold>,
}

impl<'a> Stage<'a> {
    /// A stage to the loads and constraints of `model`.
    pub fn new(model: &'a SolidModel, steps: usize) -> Stage<'a> {
        Stage {
            model,
            prescribed: Vec::new(),
            forces: Vec::new(),
            steps,
            hold: None,
        }
    }
    /// The same stage with prescribed values besides those of the model.
    pub fn prescribed(mut self, prescribed: Vec<Prescribed>) -> Stage<'a> {
        self.prescribed = prescribed;
        self
    }
    /// The same stage with nodal forces besides those of the model.
    pub fn forces(mut self, forces: Vec<NodalForceAt>) -> Stage<'a> {
        self.forces = forces;
        self
    }
    /// The loads `f` with those of the springs.
    pub(super) fn held_loads(&self, mut f: Vec<f64>) -> Vec<f64> {
        if let Some(h) = &self.hold {
            h.add_loads(&mut f);
        }
        f
    }
}

/// Where a contact solve ends, and where another one can start.
#[derive(Debug, Clone, PartialEq)]
pub struct ContactState {
    /// The displacement of every unknown.
    pub displacement: Vec<f64>,
    /// The nodal loads that the state bears, one per unknown. A stage that starts here goes from these to its own.
    pub load: Vec<f64>,
    /// The normal multipliers, pair by pair in the order of [`ContactSet::nodes`], N.
    pub normal: Vec<Vec<f64>>,
    /// The tangential forces on the contactor in the same order, N; zero for a pair without friction.
    pub tangential: Vec<Vec<Vec3>>,
    /// The target face held for each contactor point, by its place in the target set (ADR 1720 D2), pair by pair; empty
    /// when no solve on the way went round in a circle.
    pub faces: Vec<Vec<Option<usize>>>,
}

/// The friction at one contactor point at the end of a load step.
#[derive(Debug, Clone, PartialEq)]
pub struct FrictionNode {
    /// The pair index.
    pub pair: usize,
    /// The node, or the id of the Gauss point ([`ContactNode::node`]).
    pub node: usize,
    /// The tangential force on the contactor, N; the target bears the opposite one.
    pub force: Vec3,
    /// The largest force the point can bear: the coefficient times the normal force, N.
    pub limit: f64,
    /// Whether the point slides.
    pub sliding: bool,
    /// The slip of the contactor over the target in this load step, m.
    pub step_slip: Vec3,
    /// The slip over the whole call while the point was closed, the vector sum of the steps, m.
    pub slip: Vec3,
    /// The work that friction has taken up over the whole call, J.
    pub dissipated: f64,
    /// The point closed in this load step and bears no friction in it, since nothing lay opposite within the search
    /// distance at its start. Smaller load steps or a larger search distance avoid this.
    pub skipped: bool,
}

/// The nodes and weights that give the relative displacement of a point, from the state at the start of the step. A point
/// with nothing opposite within the search distance there has none: if it closes during the step it bears no friction until
/// the next one ([`FrictionNode::skipped`]).
struct Anchor {
    nodes: Vec<usize>,
    weights: Vec<f64>,
    normal: Vec3,
    /// The directions in which constraints hold the point on both sides alike ([`ContactSet::still`]): it can not slip
    /// there, and friction leaves them out.
    still: [bool; 3],
}

impl Anchor {
    /// The part of `v` along the surface in the directions in which the point can slip.
    fn along(&self, v: Vec3) -> Vec3 {
        tangential(self.free(v), self.normal)
    }

    /// `v` without the directions in which the point is held.
    fn free(&self, v: Vec3) -> Vec3 {
        std::array::from_fn(|j| if self.still[j] { 0.0 } else { v[j] })
    }

    /// The point with the directions `still` left out. The normal too is taken in those that remain, so that what is left of
    /// a slip lies along the surface.
    fn held_in(mut self, still: [bool; 3]) -> Anchor {
        self.still = still;
        if still.contains(&true) {
            let n = self.free(self.normal);
            let size = norm(n);
            self.normal = if size > SEARCHED { n.map(|a| a / size) } else { [0.0; 3] };
        }
        self
    }
}

/// The tangential state of a contact set.
pub(super) struct Track {
    /// Per pair and point, within a Newton solve with the bound held: the friction force of the tangent.
    dual: Vec<Vec<Option<Dual>>>,
    coupled: bool,
    start: Vec<f64>,
    anchors: Vec<Vec<Option<Anchor>>>,
    tangential: Vec<Vec<Vec3>>,
    slip: Vec<Vec<Vec3>>,
    work: Vec<Vec<f64>>,
    /// Per pair: no normal force is known yet, so the closed points stick in the first solve of the step.
    unknown: Vec<bool>,
    /// Per pair: at some evaluation of the Newton solve every closed point slid.
    adrift: Vec<bool>,
    /// The values that the stages prescribe, by equation.
    prescribed: BTreeMap<usize, Vec<f64>>,
}

/// The updates of the forces in one load step, to go faster to their end (ADR 1698 amendment 4). While no point opens,
/// closes, sticks or slides anew, an update is close to a linear map of the forces, and one after the other they shrink the
/// error by the same share. The next forces are therefore the mix of the last ones whose change would be the least
/// (Anderson 1965). Only the start of the next solve comes from here: what a step must meet to be done stays as it is.
#[derive(Debug, Clone, Default)]
pub(super) struct Updates {
    states: Vec<(bool, bool)>,
    /// The forces found and their change, by update.
    past: Vec<(Vec<f64>, Vec<f64>)>,
    /// Whether an update of this load step was a mix of several.
    mixed: bool,
    /// Whether the load step takes every update as it is found.
    plain: bool,
    /// Whether every point sticks in the first solve of the load step.
    sticks: bool,
}

stored!(Updates {
    states,
    past,
    mixed,
    plain,
    sticks
});

/// What the tangential state carries besides what [`ContactSet::begin_step`] finds again from the start of the step.
#[derive(Debug, Clone)]
pub(super) struct TrackState {
    tangential: Vec<Vec<Vec3>>,
    slip: Vec<Vec<Vec3>>,
    work: Vec<Vec<f64>>,
    unknown: Vec<bool>,
    adrift: Vec<bool>,
    dual: Vec<Vec<Option<Dual>>>,
}
stored!(TrackState {
    tangential,
    slip,
    work,
    unknown,
    adrift,
    dual
});

/// What a load step starts from beside the displacement, for a second try without the mix.
pub(super) struct Before {
    normal: Vec<Vec<f64>>,
    tangential: Vec<Vec<Vec3>>,
    unknown: Vec<bool>,
    held: Choice,
}

/// The updates that a mix takes at most.
const MIXED: usize = 15;

impl Updates {
    /// The mix after an update that found `found`, by `change` away from what it started with.
    fn mix(&mut self, found: Vec<f64>, change: Vec<f64>, states: Vec<(bool, bool)>) -> Vec<f64> {
        let size = |v: &[f64]| v.iter().map(|a| a * a).sum::<f64>().sqrt();
        let least = self.past.iter().map(|(_, c)| size(c)).fold(f64::INFINITY, f64::min);
        if states != self.states || size(&change) > 2.0 * least {
            self.past.clear();
        }
        self.states = states;
        self.past.push((found.clone(), change.clone()));
        if self.past.len() > MIXED + 1 {
            self.past.remove(0);
        }
        let minus = |a: &[f64], b: &[f64]| -> Vec<f64> { a.iter().zip(b).map(|(x, y)| x - y).collect() };
        let take = |a: &mut [f64], w: f64, b: &[f64]| a.iter_mut().zip(b).for_each(|(x, y)| *x -= w * y);
        let along = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(x, y)| x * y).sum::<f64>();
        // the differences of the changes, the newest first, made orthogonal, with the same sums of the forces
        let mut basis: Vec<(Vec<f64>, Vec<f64>)> = Vec::new();
        let (mut mixed, mut left) = (found, change);
        for pair in self.past.windows(2).rev() {
            let (mut q, mut g) = (minus(&pair[1].1, &pair[0].1), minus(&pair[1].0, &pair[0].0));
            let whole = size(&q);
            for (a, b) in &basis {
                let w = along(a, &q);
                take(&mut q, w, a);
                take(&mut g, w, b);
            }
            let own = size(&q);
            if own.is_nan() || own <= 1e-6 * whole {
                continue;
            }
            q.iter_mut().chain(&mut g).for_each(|v| *v /= own);
            self.mixed = true;
            let w = along(&q, &left);
            take(&mut left, w, &q);
            take(&mut mixed, w, &g);
            basis.push((q, g));
        }
        mixed
    }
}

/// The tangential state of a point at one displacement.
pub(super) struct Slide {
    force: Vec3,
    slip: Vec3,
    /// `t*/|t*|`.
    direction: Vec3,
    /// 1 while the point sticks, `b/|t*|` while it slides.
    share: f64,
    sliding: bool,
    /// `t*`, the force of a point that sticks, and `b`, the most that it bears.
    trial: Vec3,
    bound: f64,
}

/// The friction force of a point in the tangent, and the trial force of the iterate it belongs to.
#[derive(Debug, Clone)]
struct Dual {
    force: Vec3,
    trial: Vec3,
    sliding: bool,
}
stored!(Dual { force, trial, sliding });

fn tangential(v: Vec3, n: Vec3) -> Vec3 {
    let a = dot(v, n);
    [v[0] - a * n[0], v[1] - a * n[1], v[2] - a * n[2]]
}

/// The gradient of the gap without the normal: one weight for each node, +1 in sum over the contactor and -1 over the target.
pub(super) fn weights(kin: &Kin) -> impl Iterator<Item = (usize, f64)> + '_ {
    let blocks = kin.grad.chunks_exact(3);
    kin.nodes
        .iter()
        .zip(blocks)
        .map(|(&v, g)| (v, dot([g[0], g[1], g[2]], kin.normal)))
}

fn sorted(slot: BTreeMap<usize, f64>, normal: Vec3) -> Anchor {
    Anchor {
        nodes: slot.keys().copied().collect(),
        weights: slot.values().copied().collect(),
        normal,
        still: [false; 3],
    }
}

impl Track {
    /// The state without any slip; `None` when no pair has friction.
    pub(super) fn new(pairs: &[PairData], unknowns: usize, coupled: bool) -> Option<Track> {
        pairs.iter().any(|p| p.friction > 0.0).then(|| Track {
            dual: pairs.iter().map(|p| vec![None; p.nodes.len()]).collect(),
            coupled,
            start: vec![0.0; unknowns],
            anchors: pairs.iter().map(|p| p.nodes.iter().map(|_| None).collect()).collect(),
            tangential: pairs.iter().map(|p| vec![[0.0; 3]; p.nodes.len()]).collect(),
            slip: pairs.iter().map(|p| vec![[0.0; 3]; p.nodes.len()]).collect(),
            work: pairs.iter().map(|p| vec![0.0; p.nodes.len()]).collect(),
            unknown: vec![false; pairs.len()],
            adrift: vec![false; pairs.len()],
            prescribed: BTreeMap::new(),
        })
    }
}

/// Refuses a coefficient or a tangential penalty that is no number of its kind, and friction where it does not exist.
pub(super) fn check_pair(k: usize, pair: &ContactPair, options: &ContactOptions) -> Result<()> {
    let refuse = |key: &'static str, reason: String| {
        Err(FemError::InvalidValue {
            key,
            reason: format!("pair {k}: {reason}"),
        })
    };
    if !(pair.friction >= 0.0 && pair.friction.is_finite()) {
        return refuse(
            "friction",
            format!("{:e}: must be finite and not negative", pair.friction),
        );
    }
    if let Some(e) = pair.tangential_penalty {
        if !(e > 0.0 && e.is_finite()) {
            return refuse("tangential_penalty", format!("{e:e}: must be positive and finite"));
        }
    }
    if pair.friction == 0.0 {
        return Ok(());
    }
    if !matches!(pair.target, Target::Surface(_)) {
        return refuse(
            "friction",
            "a rigid target has no friction; give the target as a surface".into(),
        );
    }
    if options.kinematics != Kinematics::Linear {
        return refuse(
            "friction",
            "friction needs the linear body (small displacements)".into(),
        );
    }
    if options.max_augmentations == 0 {
        return refuse("max_augmentations", "0: friction needs updates of its forces".into());
    }
    Ok(())
}

impl ContactSet {
    /// Whether a pair has friction and its Newton steps have an energy to search along.
    pub(super) fn searches(&self) -> bool {
        self.friction.as_ref().is_some_and(|t| !t.borrow().coupled)
    }

    /// Takes the prescribed values at the end of each stage, for [`ContactSet::still`].
    pub(super) fn prescribe<'a>(&self, stages: impl Iterator<Item = &'a Vec<(usize, f64)>>) {
        let Some(track) = &self.friction else { return };
        let values = &mut track.borrow_mut().prescribed;
        for &(equation, value) in stages.flatten() {
            values.entry(equation).or_default().push(value);
        }
    }

    /// The directions in which node `v` of the contactor and all that lies opposite have the same prescribed values in every
    /// stage (ADR 1698 amendment 4). Nothing slips there, so friction has no part in it: the constraints bear what comes.
    fn still(
        &self,
        p: &PairData,
        v: usize,
        u: &[f64],
        grid: Option<&Grid>,
        values: &BTreeMap<usize, Vec<f64>>,
    ) -> [bool; 3] {
        let own: [Option<&Vec<f64>>; 3] =
            std::array::from_fn(|j| self.dofs.equation(v, 0).and_then(|e| values.get(&(e + j))));
        if own.iter().all(Option::is_none) {
            return [false; 3];
        }
        let Some(kin) = self.kin(p, u, At::Node(v), grid, None, false) else {
            return [false; 3];
        };
        let opposite: Vec<usize> = weights(&kin)
            .filter(|&(n, w)| n != v && w.abs() > SEARCHED)
            .filter_map(|(n, _)| self.dofs.equation(n, 0))
            .collect();
        std::array::from_fn(|j| own[j].is_some() && opposite.iter().all(|e| values.get(&(e + j)) == own[j]))
    }

    /// Starts a load step at the converged displacement `u`: the slip counts from here, over the faces opposite here.
    pub(super) fn begin_step(&self, u: &[f64]) {
        let Some(track) = &self.friction else { return };
        let track = &mut *track.borrow_mut();
        let normal = self.multipliers.borrow();
        // the slip is measured over the faces that a circle has fixed (ADR 1720 D2), as the gap is
        let held = self.held.borrow();
        let hold = |k: usize, i: usize| held.get(k).and_then(|h: &Vec<Option<usize>>| h[i]);
        track.start = u.to_vec();
        for (k, p) in self.pairs.iter().enumerate().filter(|(_, p)| p.friction > 0.0) {
            track.unknown[k] = !track.coupled && normal[k].iter().all(|&l| l == 0.0);
            let grid = self.grid(p, u);
            let points: Vec<Option<Kin>> = match &p.points {
                Some(points) => points
                    .iter()
                    .enumerate()
                    .map(|(i, g)| self.kin(p, u, At::Point(g), grid.as_ref(), hold(k, i), false))
                    .collect(),
                None => p
                    .nodes
                    .iter()
                    .enumerate()
                    .map(|(i, &v)| self.kin(p, u, At::Node(v), grid.as_ref(), hold(k, i), false))
                    .collect(),
            };
            for i in 0..p.nodes.len() {
                let mut slot = BTreeMap::new();
                let anchor = match &p.mortar {
                    None => points[i].as_ref().map(|kin| {
                        for (v, w) in weights(kin) {
                            *slot.entry(v).or_insert(0.0) += w;
                        }
                        sorted(slot, kin.normal)
                    }),
                    Some(coefficients) => mortar_kin(&points, &coefficients[i]).map(|mean| {
                        for &(g, c) in &coefficients[i] {
                            for (v, w) in points[g].iter().flat_map(weights) {
                                *slot.entry(v).or_insert(0.0) += c * w;
                            }
                        }
                        sorted(slot, mean.normal)
                    }),
                };
                let anchor = anchor.map(|a| a.held_in(self.still(p, p.nodes[i], u, grid.as_ref(), &track.prescribed)));
                let l = &mut track.tangential[k][i];
                *l = anchor.as_ref().map_or([0.0; 3], |a| a.along(*l));
                track.anchors[k][i] = anchor;
            }
        }
    }

    /// The tangential state of point `i` of pair `k` at `u`, with the normal state `active` and `force`. `None` where the
    /// point bears nothing along the surface.
    pub(super) fn slide(&self, k: usize, i: usize, u: &[f64], active: bool, force: f64) -> Option<Slide> {
        let p = &self.pairs[k];
        if p.friction == 0.0 {
            return None;
        }
        let track = self.friction.as_ref()?.borrow();
        let anchor = track.anchors[k][i].as_ref()?;
        let bound = if track.coupled {
            if !active {
                return None;
            }
            p.friction * force
        } else if track.unknown[k] {
            f64::INFINITY
        } else {
            p.friction * self.multipliers.borrow()[k][i]
        };
        if bound == 0.0 && !track.coupled {
            return None;
        }
        let mut d = [0.0; 3];
        for (&v, &w) in anchor.nodes.iter().zip(&anchor.weights) {
            let change = sub(self.displacement(u, v), self.displacement(&track.start, v));
            for (a, b) in d.iter_mut().zip(change) {
                *a += w * b;
            }
        }
        let slip = anchor.along(d);
        let stiffness = p.tangential_penalty * p.areas[i];
        let l = track.tangential[k][i];
        let trial: Vec3 = std::array::from_fn(|j| l[j] - stiffness * slip[j]);
        let size = norm(trial);
        let sliding = size > bound;
        let share = if sliding { bound / size } else { 1.0 };
        Some(Slide {
            force: trial.map(|t| share * t),
            slip,
            direction: if size > 0.0 { trial.map(|t| t / size) } else { [0.0; 3] },
            share,
            sliding,
            trial,
            bound,
        })
    }

    /// Takes the friction force of the tangent to the iterate with the state `all`: where the tangent of the iterate before
    /// puts it for the step taken, no longer than the bound (ADR 1755 D2).
    pub(super) fn follow(&self, all: &[Vec<Eval>]) {
        let Some(track) = &self.friction else { return };
        let track = &mut *track.borrow_mut();
        if track.coupled {
            return;
        }
        for (k, states) in all.iter().enumerate() {
            for (i, e) in states.iter().enumerate() {
                let dual = &mut track.dual[k][i];
                let Some(s) = &e.slide else {
                    *dual = None;
                    continue;
                };
                let force = match &*dual {
                    None => track.tangential[k][i],
                    Some(d) if !d.sliding => s.trial,
                    Some(d) => {
                        let size = norm(d.trial);
                        let along = d.trial.map(|t| t / size);
                        let change = sub(s.trial, d.trial);
                        let part = dot(along, change);
                        std::array::from_fn(|j| {
                            s.bound * along[j] + s.bound / size * (change[j] - d.force[j] / s.bound * part)
                        })
                    }
                };
                let size = norm(force);
                *dual = Some(Dual {
                    force: if size > s.bound {
                        force.map(|f| f * s.bound / size)
                    } else {
                        force
                    },
                    trial: s.trial,
                    sliding: s.sliding,
                });
            }
        }
    }

    /// Adds the friction of the state `all` to the force and the triplets, by the sign rule of the normal force.
    pub(super) fn friction_force(
        &self,
        all: &[Vec<Eval>],
        force: &mut [f64],
        mut tangent: Option<&mut Vec<(usize, usize, f64)>>,
    ) {
        let Some(track) = &self.friction else { return };
        let track = track.borrow();
        for (k, (p, states)) in self.pairs.iter().zip(all).enumerate() {
            let mut sum = covered::Sum::begin(p, tangent.as_ref().map_or(0, |t| t.len()));
            for (i, state) in states.iter().enumerate() {
                let (Some(slide), Some(anchor)) = (&state.slide, &track.anchors[k][i]) else {
                    continue;
                };
                let first = |v: usize| self.dofs.equation(v, 0).expect("checked node");
                for (&v, &w) in anchor.nodes.iter().zip(&anchor.weights) {
                    for j in 0..3 {
                        force[first(v) + j] -= w * slide.force[j];
                    }
                }
                let Some(out) = tangent.as_deref_mut() else { continue };
                sum.step(out);
                let mut push = |r: usize, c: usize, v: f64| {
                    if v != 0.0 {
                        out.push((r, c, v));
                    }
                };
                let (n, s) = (anchor.normal, slide.direction);
                let stiffness = p.tangential_penalty * p.areas[i] * slide.share;
                // `l/b`, which is `s` at the end of the solve; `s` where the bound follows the normal force
                let l = match &track.dual[k][i] {
                    Some(d) if slide.sliding => d.force.map(|f| f / slide.bound),
                    _ => s,
                };
                let block: [[f64; 3]; 3] = std::array::from_fn(|a| {
                    std::array::from_fn(|b| {
                        let unit = if a == b { 1.0 } else { 0.0 };
                        let along = if slide.sliding {
                            0.5 * (l[a] * s[b] + s[a] * l[b])
                        } else {
                            0.0
                        };
                        if anchor.still[a] || anchor.still[b] {
                            return 0.0;
                        }
                        stiffness * (unit - n[a] * n[b] - along)
                    })
                });
                for (&va, &wa) in anchor.nodes.iter().zip(&anchor.weights) {
                    for (&vb, &wb) in anchor.nodes.iter().zip(&anchor.weights) {
                        for (a, row) in block.iter().enumerate() {
                            for (b, value) in row.iter().enumerate() {
                                push(first(va) + a, first(vb) + b, (wa * wb) * value);
                            }
                        }
                    }
                }
                // The bound follows the normal force: `d t = mu s d t_N`, and `d t_N = -eps grad(g) . du`.
                let Some(kin) = state.kin.as_ref().filter(|_| track.coupled && slide.sliding) else {
                    continue;
                };
                for (&va, &wa) in anchor.nodes.iter().zip(&anchor.weights) {
                    for (a, sa) in s.iter().enumerate().filter(|(a, _)| !anchor.still[*a]) {
                        for (b, g) in kin.grad.iter().enumerate() {
                            let column = first(kin.nodes[b / 3]) + b % 3;
                            push(first(va) + a, column, wa * p.friction * sa * p.eps[i] * g);
                        }
                    }
                }
            }
            if let Some(out) = tangent.as_deref_mut() {
                sum.end(out);
            }
        }
    }

    /// Forgets which pairs slid as a whole, and the friction forces of the tangent: a new Newton solve.
    pub(super) fn forget_sliding(&self) {
        if let Some(track) = &self.friction {
            let track = &mut *track.borrow_mut();
            track.adrift.fill(false);
            track.dual.iter_mut().flatten().for_each(|d| *d = None);
        }
    }

    /// Notes for each pair whether all its closed points slide.
    pub(super) fn note_sliding(&self, all: &[Vec<Eval>]) {
        let Some(track) = &self.friction else { return };
        let adrift = &mut track.borrow_mut().adrift;
        for (flag, states) in adrift.iter_mut().zip(all) {
            let mut closed = states.iter().filter(|e| e.active && e.force > 0.0).peekable();
            *flag |= closed.peek().is_some() && closed.all(|e| e.slide.as_ref().is_some_and(|s| s.sliding));
        }
    }

    /// What to add to the error of a failed solve: the pairs that slid as a whole.
    pub(super) fn sliding_pairs(&self) -> String {
        let Some(track) = &self.friction else {
            return String::new();
        };
        let track = track.borrow();
        let told = |(k, _)| format!("; pair {k}: all its closed points slide, so friction may not stop the body");
        track
            .adrift
            .iter()
            .enumerate()
            .filter(|(_, &slid)| slid)
            .map(told)
            .collect()
    }

    /// With friction: whether `u` is larger than the model, as it becomes when nothing stops a body.
    pub(super) fn runs_away(&self, u: &[f64]) -> bool {
        if self.friction.is_none() {
            return false;
        }
        let span = |c: usize| {
            let ends = self.reference.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |e, x| {
                (e.0.min(x[c]), e.1.max(x[c]))
            });
            ends.1 - ends.0
        };
        let size = norm([span(0), span(1), span(2)]);
        (0..self.reference.len()).any(|v| {
            let e = self.dofs.equation(v, 0);
            e.is_some_and(|e| self.dofs.components(v) >= 3 && norm([u[e], u[e + 1], u[e + 2]]) > size)
        })
    }

    /// The points whose friction is not settled at the state `all`, each with what it misses by: the slip of a point that
    /// sticks, m, or the change of the force of one that slides, as a slip, m, or the bound against the normal force, N. The forces are known no better than to `unbalanced`, the residual
    /// of the solve, N.
    pub(super) fn unsettled(&self, all: &[Vec<Eval>], slip_tolerance: f64, unbalanced: f64) -> Vec<(usize, f64)> {
        let Some(track) = &self.friction else {
            return Vec::new();
        };
        let track = track.borrow();
        let normal = self.multipliers.borrow();
        let mut out = Vec::new();
        for (k, (p, states)) in self.pairs.iter().zip(all).enumerate() {
            if p.friction == 0.0 {
                continue;
            }
            let largest = states.iter().map(|e| e.force).fold(0.0, f64::max);
            for (i, e) in states.iter().enumerate() {
                if track.anchors[k][i].is_none() {
                    // it bears no friction in this step: told by `FrictionNode::skipped`
                    continue;
                }
                let off = p.friction * (normal[k][i] - e.force).abs();
                // the slip of a point that sticks; for one that slides, the slip that the change of its force stands for
                let missed = e.slide.as_ref().map_or(0.0, |s| {
                    let change = norm(sub(s.force, track.tangential[k][i]));
                    change / (p.tangential_penalty * p.areas[i])
                });
                let known = (p.friction * unbalanced).max(BOUND_TOLERANCE * largest);
                if (track.unknown[k] && e.active) || (!track.coupled && off > known) {
                    out.push((p.nodes[i], off));
                } else if missed > slip_tolerance {
                    out.push((p.nodes[i], missed));
                }
            }
        }
        out
    }

    /// Takes the tangential forces of the state `all` as the multipliers, inside the bound of the current normal force
    /// where the solve had none.
    pub(super) fn update_friction(&self, all: &[Vec<Eval>]) {
        let Some(track) = &self.friction else { return };
        let track = &mut *track.borrow_mut();
        for (k, (p, states)) in self.pairs.iter().zip(all).enumerate() {
            for (l, e) in track.tangential[k].iter_mut().zip(states) {
                *l = e.slide.as_ref().map_or([0.0; 3], |s| {
                    let (size, limit) = (norm(s.force), p.friction * e.force);
                    if track.unknown[k] && size > limit {
                        s.force.map(|t| t * limit / size)
                    } else {
                        s.force
                    }
                });
            }
            track.unknown[k] = false;
        }
    }

    /// The normal and the tangential multipliers in one row.
    fn forces_in_a_row(&self, track: &Track) -> Vec<f64> {
        let normal = self.multipliers.borrow();
        let tangential = track.tangential.iter().flatten().flatten();
        normal.iter().flatten().chain(tangential).copied().collect()
    }

    /// [`ContactSet::update`] and, with friction, the mix with the updates before it in this load step.
    pub(super) fn update_faster(&self, all: &[Vec<Eval>], updates: &mut Updates) {
        let before = self.friction.as_ref().map(|t| {
            let t = t.borrow();
            // the first solve of a contact that was open has no bound, so it is no update like the others
            (!t.unknown.contains(&true)).then(|| self.forces_in_a_row(&t))
        });
        self.update(all);
        if updates.plain {
            return;
        }
        let (Some(track), Some(Some(before))) = (&self.friction, before) else {
            return;
        };
        let mut track = track.borrow_mut();
        let found = self.forces_in_a_row(&track);
        let change = found.iter().zip(&before).map(|(a, b)| a - b).collect();
        let slides = |e: &Eval| e.slide.as_ref().is_some_and(|s| s.sliding);
        let states = all.iter().flatten().map(|e| (e.active, slides(e))).collect();
        let mut mixed = updates.mix(found, change, states).into_iter();
        let mut normal = self.multipliers.borrow_mut();
        for (l, e) in normal.iter_mut().flatten().zip(all.iter().flatten()) {
            let v = mixed.next().expect("as long as made");
            *l = if e.active { v.max(0.0) } else { 0.0 };
        }
        // inside the bound, as every force of friction
        for ((p, normal), tangential) in self.pairs.iter().zip(normal.iter()).zip(&mut track.tangential) {
            for (n, t) in normal.iter().zip(tangential) {
                let v: Vec3 = std::array::from_fn(|_| mixed.next().expect("as long as made"));
                let (size, limit) = (norm(v), p.friction * n);
                *t = if size > limit { v.map(|a| a * limit / size) } else { v };
            }
        }
    }

    /// The forces and faces at the start of a load step, with friction.
    pub(super) fn before_step(&self) -> Option<Before> {
        let track = self.friction.as_ref()?.borrow();
        Some(Before {
            normal: self.multipliers(),
            tangential: track.tangential.clone(),
            unknown: track.unknown.clone(),
            held: self.held.borrow().clone(),
        })
    }

    fn put_back(&self, track: &mut Track, b: &Before) {
        self.multipliers.borrow_mut().clone_from(&b.normal);
        track.tangential.clone_from(&b.tangential);
        track.unknown.clone_from(&b.unknown);
        self.held.borrow_mut().clone_from(&b.held);
    }

    /// The load step from its start, with the kind of updates that it has (ADR 1836 D4).
    pub(super) fn start_again(&self, updates: &mut Updates, before: &Option<Before>) {
        let (Some(b), Some(track)) = (before, &self.friction) else {
            return;
        };
        let mut track = track.borrow_mut();
        self.put_back(&mut track, b);
        if updates.sticks {
            for (unknown, p) in track.unknown.iter_mut().zip(&self.pairs) {
                *unknown = p.friction > 0.0;
            }
        }
        *updates = Updates {
            plain: updates.plain,
            sticks: updates.sticks,
            ..Updates::default()
        };
    }

    /// After a load step that failed: puts the state `before` back for another try, if one is left. A mix that had a part in
    /// it is left out first, so that it never makes a step fail. Then the points stick in the first solve, as they do in a
    /// contact without a normal force: the bound from the step before can be too low for the load of this one, and the body
    /// would slide away before the normal force has grown.
    pub(super) fn try_again(&self, updates: &mut Updates, before: &Option<Before>) -> bool {
        let (Some(b), Some(track)) = (before, &self.friction) else {
            return false;
        };
        let mut track = track.borrow_mut();
        let plain = updates.plain || updates.mixed;
        let sticks = updates.sticks || plain == updates.plain;
        if track.coupled && plain == updates.plain || (plain, sticks) == (updates.plain, updates.sticks) {
            return false;
        }
        self.put_back(&mut track, b);
        if sticks {
            for (unknown, p) in track.unknown.iter_mut().zip(&self.pairs) {
                *unknown = p.friction > 0.0;
            }
        }
        *updates = Updates {
            plain,
            sticks,
            ..Updates::default()
        };
        true
    }

    /// Ends a load step at the accepted state `all`: adds its slip and work and gives the friction of every point of the
    /// pairs that have it.
    pub(super) fn commit_friction(&self, all: &[Vec<Eval>]) -> Vec<FrictionNode> {
        let Some(track) = &self.friction else {
            return Vec::new();
        };
        let track = &mut *track.borrow_mut();
        let mut out = Vec::new();
        for (k, (p, states)) in self.pairs.iter().zip(all).enumerate() {
            if p.friction == 0.0 {
                continue;
            }
            for (i, e) in states.iter().enumerate() {
                let (force, step_slip, sliding) = match &e.slide {
                    Some(s) => (s.force, s.slip, s.sliding),
                    None => ([0.0; 3], [0.0; 3], false),
                };
                track.slip[k][i] = add(track.slip[k][i], step_slip);
                if sliding {
                    track.work[k][i] -= dot(force, step_slip);
                }
                out.push(FrictionNode {
                    pair: k,
                    node: p.nodes[i],
                    force,
                    limit: p.friction * e.force,
                    sliding,
                    step_slip,
                    slip: track.slip[k][i],
                    dissipated: track.work[k][i],
                    skipped: track.anchors[k][i].is_none() && e.force > 0.0,
                });
            }
        }
        out
    }

    /// The tangential state for [`keep`](super::keep); `None` without friction.
    pub(super) fn track_state(&self) -> Option<TrackState> {
        let t = self.friction.as_ref()?.borrow();
        Some(TrackState {
            tangential: t.tangential.clone(),
            slip: t.slip.clone(),
            work: t.work.clone(),
            unknown: t.unknown.clone(),
            adrift: t.adrift.clone(),
            dual: t.dual.clone(),
        })
    }

    /// Puts back a tangential state of the same pairs.
    pub(super) fn set_track_state(&self, s: &TrackState) {
        if let Some(track) = &self.friction {
            let t = &mut *track.borrow_mut();
            t.tangential.clone_from(&s.tangential);
            t.slip.clone_from(&s.slip);
            t.work.clone_from(&s.work);
            t.unknown.clone_from(&s.unknown);
            t.adrift.clone_from(&s.adrift);
            t.dual.clone_from(&s.dual);
        }
    }

    /// The multipliers of the set with the displacement and the load they balance.
    pub(super) fn state(&self, displacement: Vec<f64>, load: Vec<f64>) -> ContactState {
        ContactState {
            displacement,
            load,
            normal: self.multipliers(),
            tangential: match &self.friction {
                Some(track) => track.borrow().tangential.clone(),
                None => self.pairs.iter().map(|p| vec![[0.0; 3]; p.nodes.len()]).collect(),
            },
            faces: self.held.borrow().clone(),
        }
    }

    /// Takes the multipliers of `state`; refuses a state of another model or other pairs.
    pub(super) fn resume(&self, state: &ContactState) -> Result<()> {
        let length = |key: &'static str, expected: usize, found: usize| {
            if expected == found {
                Ok(())
            } else {
                Err(FemError::FieldLength { key, expected, found })
            }
        };
        let unknowns = self.dofs.n_equations();
        length("start displacement", unknowns, state.displacement.len())?;
        length("start load", unknowns, state.load.len())?;
        length("start multipliers", self.pairs.len(), state.normal.len())?;
        length("start tangential forces", self.pairs.len(), state.tangential.len())?;
        let numbers = state.displacement.iter().chain(&state.load);
        if !numbers
            .chain(state.tangential.iter().flatten().flatten())
            .all(|v| v.is_finite())
        {
            return Err(FemError::InvalidValue {
                key: "start",
                reason: "the start state holds a value that is not finite".to_string(),
            });
        }
        for (k, p) in self.pairs.iter().enumerate() {
            self.set_multipliers(k, &state.normal[k])?;
            length("start tangential forces", p.nodes.len(), state.tangential[k].len())?;
        }
        if !state.faces.is_empty() {
            length("start faces", self.pairs.len(), state.faces.len())?;
            for (p, faces) in self.pairs.iter().zip(&state.faces) {
                let points = p.points.as_ref().map_or(p.nodes.len(), Vec::len);
                length("start faces", points, faces.len())?;
                let known = match &p.target {
                    TargetData::Faces(f) => f.len(),
                    _ => 0,
                };
                if faces.iter().flatten().any(|&f| f >= known) {
                    return Err(FemError::InvalidValue {
                        key: "start",
                        reason: "the start state holds a face that its target does not have".to_string(),
                    });
                }
            }
        }
        self.held.borrow_mut().clone_from(&state.faces);
        if let Some(track) = &self.friction {
            track.borrow_mut().tangential.clone_from(&state.tangential);
        }
        Ok(())
    }
}

/// The share of a Newton step to take, from the slope of the energy along it: `at_start` at the start of the step and
/// `slope(s)` at the share `s`, both positive while the energy still falls. With the bound held the energy is convex. A
/// whole step that ends well beyond the lowest point is cut back to near it.
pub(super) fn step_share(at_start: f64, mut slope: impl FnMut(f64) -> Result<f64>) -> Result<f64> {
    if at_start <= 0.0 || at_start.is_nan() {
        return Ok(1.0);
    }
    let (mut low, mut high) = ((0.0, at_start), (1.0, slope(1.0)?));
    if high.1 >= -0.5 * at_start || high.1.is_nan() {
        return Ok(1.0);
    }
    for _ in 0..40 {
        let part = (low.1 / (low.1 - high.1)).clamp(0.1, 0.9);
        let s = low.0 + part * (high.0 - low.0);
        let g = slope(s)?;
        if g.abs() <= 0.1 * at_start {
            return Ok(s);
        }
        if g > 0.0 {
            low = (s, g);
        } else {
            high = (s, g);
        }
    }
    Ok(if low.0 > 0.0 { low.0 } else { high.0 })
}

/// The first of the shares `from`, 4 `from`, 16 `from`, ... of a step after which the energy rises, at most 1. For a step so
/// long that the body would pass through the other one: the lowest point is the first on the way (F-1681, ADR 1765).
pub(super) fn first_rise(from: f64, mut slope: impl FnMut(f64) -> Result<f64>) -> Result<f64> {
    let mut s = from;
    while s < 1.0 && slope(s)? > 0.0 {
        s *= 4.0;
    }
    Ok(s.min(1.0))
}

/// The largest share 1, 1/2, 1/4, ... of a Newton step after which the residual is below `at_start`; the smallest tried if
/// none is.
pub(super) fn falling_share(at_start: f64, mut residual: impl FnMut(f64) -> Result<f64>) -> Result<f64> {
    let mut s = 1.0;
    for _ in 0..12 {
        if residual(s)? < (1.0 - 1e-4 * s) * at_start {
            break;
        }
        s *= 0.5;
    }
    Ok(s)
}

/// The contact solve over a path of loads: the stages in order, each in its own load steps, from `start` or from the body
/// without load. With friction the result depends on the path. The linear body alone. Refuses no stage at all, a stage
/// without a step, stages that differ in more than their loads and values, and a `start` of another model.
pub fn solve_stages(
    stages: &[Stage],
    pairs: &[ContactPair],
    options: &ContactOptions,
    start: Option<&ContactState>,
) -> Result<ContactResult> {
    check_stages(stages, options)?;
    drive(stages, pairs, options, start, &[])
}

/// The refusals of [`solve_stages`] but those of the start.
pub(super) fn check_stages(stages: &[Stage], options: &ContactOptions) -> Result<()> {
    let refuse = |reason: String| Err(FemError::InvalidValue { key: "stages", reason });
    let Some(first) = stages.first() else {
        return refuse("no stage: at least 1".to_string());
    };
    if options.kinematics != Kinematics::Linear {
        return refuse("stages need the linear body (small displacements)".to_string());
    }
    for (i, s) in stages.iter().enumerate() {
        if s.steps == 0 {
            return refuse(format!("stage {}: 0 load steps: at least 1", i + 1));
        }
        s.model.validate()?;
        if i > 0 && (s.model.mesh() != first.model.mesh() || s.model.materials() != first.model.materials()) {
            return refuse(format!("stage {}: another mesh or other materials than stage 1", i + 1));
        }
    }
    Ok(())
}
