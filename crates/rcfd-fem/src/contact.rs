//! Frictionless contact (node to surface, augmented Lagrangian). Declared by ADR 0440 (F-408, the scaffold of ADR 0311);
//! filled by ADR 0507 (the registration of ADR 0330, F-427).
//!
//! * Gap (ADR 0507 D1): a pair is a contactor surface (Hex8 faces; its corner nodes are the contactor nodes) and a target, a
//!   rigid plane or a deformable surface of Hex8 faces. Against a face the gap is the signed distance to the closest point of
//!   the bilinear face at the current positions `X + u`, plus the node's initial-gap offset; the search over the target faces
//!   is repeated at every evaluation. The gradient and the second derivative of the gap are exact (the closest-point
//!   variation, the normal's variation and the face's twist `x_{,xi eta}`).
//! * Augmented Lagrangian (D2; Simo and Laursen, Comput. Struct. 42 (1992) 97; Wriggers, Computational Contact Mechanics,
//!   2006; from memory, re-derived in ADR 0507): per node a multiplier `lambda`, the force `t = max(0, lambda - eps A g)`,
//!   the energy `t^2/(2 eps A)`, its exact force and tangent; Uzawa updates `lambda <- t` after each converged Newton solve
//!   until the largest penetration and the largest gap at an active node are within the tolerance (amendment 3).
//! * Driver (D3): [`solve`] and [`solve_with`], load control with the augmentation loop per step, a linear body
//!   ([`Kinematics::Linear`], the stiffness of [`crate::assemble::stiffness`], Newton here with a sparse `L D L^T`, by
//!   default after minimum degree, or the supernodal one of `ContactOptions::factor`, ADR 0533) or the total
//!   Lagrangian body of [`crate::nonlinear::solve_from`] ([`Kinematics::TotalLagrangian`], the contact as its first
//!   [`Contribution`]).
//! * Cycling (D6): an active set that comes back after a change more than `max_cycles` times in one Newton solve is an error
//!   naming the nodes that switched.
//! * [`ContactSet`] is the contribution; it can be evaluated on its own.
//! * ADR 0540 (F-601): the search through a uniform grid of buckets ([`SearchMethod::Buckets`], the default; the same
//!   candidates in the same order as the all-faces loop, so the same bits), the rigid sphere and cylinder targets, and faces
//!   of Hex20, Tet4 and Tet10 (targets by the general closest-point projection; Hex20 and Tet10 contactors by the points of
//!   the face's load rule, Gauss-point-to-surface, D3).
//! * ADR 0551 (F-623): the opt-in mortar contactor of Hex20 and Tet10 faces ([`QuadraticContactor::Mortar`]): one weighted
//!   gap per contactor node, `int Phi_a g dA / int Phi_a dA`, with the weighting functions `Phi` a transformed basis of the
//!   face (corner `N_i + (N_e + N_e')/4`, edge `N_e/2`: a partition of unity with positive integrals), integrated by the
//!   face's load rule on the reference face (element-based integration, no segmentation).
//! * ADR 0570 (F-639): the opt-in curvature-free fallback of the total Lagrangian body
//!   (`ContactOptions::curvature_fallback`): an iteration whose exact tangent fails the pivot test of the Newton driver is
//!   taken with `eps G G^T` (the contact set's [`Contribution::add_fallback_tangent`]), as the linear body always does.
//! * ADR 0571 (F-638): [`ContactSet::recovered_tractions`], the traction `sum_a (t_a/A_a) Phi_a` of a mortar pair at the
//!   load-rule points of its contactor faces (the multipliers `t_a/A_a` are the traction's coefficients in the basis `Phi`,
//!   not its values).
//! * ADR 0607 (F-608): with `NewtonOptions::line_search` (opt-in, the total Lagrangian body only) each Newton correction is
//!   damped by a line search on the energy; the contact set's trial forces ([`Contribution::add_trial_force`]) record
//!   nothing. With `curvature_fallback` it converges the punch whose contactor starts lifted (ADR 0607 diagnosis).
//! * F-1615 (ADR 1698): Coulomb friction ([`ContactPair::friction`]) and loads in stages, [`friction`].

use crate::assemble::{stiffness, stiffness_with_materials};
use crate::constraint::{prescribed_equations, reduce, Prescribed};
use crate::element::ElementState;
use crate::error::{FemError, Result, SetKind};
use crate::loads::{face_shape_functions, nodal_load_vector, NodalForceAt};
use crate::mesh::{ElementKind, FaceRef};
use crate::model::{Constraint, DofMap, Material, SolidModel, SolidResult, SolverStats};
use crate::mpc::{transformation, uses_transformation, Transformation};
use crate::nonlinear::{add_triplets, initial_states, solve_from_reusing, Contribution, FactorReuse, NewtonOptions};
use crate::solve::DirectFactor;
use rcfd_core::vec3::{add, cross, dot, norm, sub, Vec3};
use rcfd_linalg::skyline::SkylineError;
use rcfd_linalg::skyline_lu::EnvelopeLu;
use rcfd_linalg::sparse_chol::{SparseLdlt, SupernodalAnalysis, SupernodalLdlt};
use rcfd_linalg::CsrMatrix;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::hash::{Hash, Hasher};

#[macro_use]
pub mod keep;

pub mod approach;
pub mod condense;
mod covered;
pub mod fields;
pub mod friction;
mod normals;
pub mod place;
pub mod points;
pub mod watch;
pub mod yielding;

use friction::{ContactState, FrictionNode, Slide, Stage, Track, Updates};

/// The work package that fills this module; `None` once it has landed.
pub const PENDING: Option<&'static str> = None;

/// The solver name of the contact driver in its errors and [`SolverStats`].
pub const SOLVER_NAME: &str = "contact";

/// The target of a contact pair (ADR 0507 D1).
#[derive(Debug, Clone, PartialEq)]
pub enum Target {
    /// A rigid plane through `point` with the unit `normal` toward the side where the contactor may be.
    RigidPlane {
        /// A point of the plane.
        point: Vec3,
        /// The normal (normalised by the pair).
        normal: Vec3,
    },
    /// A deformable surface: a surface set of Hex8, Hex20, Tet4 or Tet10 faces (outward normals).
    Surface(String),
    /// A rigid sphere (ADR 0540 D2); the contactor lies outside it.
    RigidSphere {
        /// The centre.
        centre: Vec3,
        /// The radius.
        radius: f64,
    },
    /// A rigid infinite cylinder through `point` along `axis` (normalised by the pair; ADR 0540 D2); the contactor lies
    /// outside it.
    RigidCylinder {
        /// A point of the axis.
        point: Vec3,
        /// The axis direction.
        axis: Vec3,
        /// The radius.
        radius: f64,
    },
}

/// How the candidate target faces of a contactor point are found (ADR 0540 D1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SearchMethod {
    /// A uniform grid of buckets over the target faces' boxes grown by their reach: the same candidates, in the same order,
    /// as [`SearchMethod::AllFaces`], so the same bits (the default).
    #[default]
    Buckets,
    /// Every target face for every contactor point (the loop of ADR 0507 D1).
    AllFaces,
}

/// The contactor of Hex20 and Tet10 faces (ADR 0540 D3, ADR 0551 D4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum QuadraticContactor {
    /// The points of the face's load rule, each with its own gap (ADR 0540 D3; the default).
    #[default]
    GaussPoints,
    /// One weighted gap per face node (segment-to-segment mortar, ADR 0551 D1 to D3).
    Mortar,
}

/// A contact pair: the contactor surface set, the target, the penalty per unit area (N/m^3) and the initial-gap offsets.
#[derive(Clone, PartialEq)]
pub struct ContactPair {
    /// The contactor surface set (Hex8 faces).
    pub contactor: String,
    /// The target.
    pub target: Target,
    /// The penalty per unit area, N/m^3; a node's penalty is this times its area.
    pub penalty: f64,
    /// Initial-gap offsets `(node, g0)` added to the gap of contactor nodes (default 0).
    pub initial_gaps: Vec<(usize, f64)>,
    /// Added to every gap of the pair, on every kind of face (F-1576, ADR 1677; default 0): below 0 an interference.
    pub offset: f64,
    /// Added to the gap by the place of the point in the undeformed body (F-1660, ADR 1742); none by default.
    pub place_gap: Option<place::PlaceGap>,
    /// The coefficient of Coulomb friction (F-1615, ADR 1698; default 0: none). Needs a deformable target and the linear body.
    pub friction: f64,
    /// The tangential penalty per unit area, N/m^3 (`None`: [`ContactPair::penalty`]); read with friction only.
    pub tangential_penalty: Option<f64>,
    /// The distance of the two surfaces in the undeformed model counts as 0 (F-1736, ADR 1792; default `false`), so that the
    /// gap is that of the offsets and the displacements alone. Needs [`ContactOptions::small_sliding`].
    pub ignore_drawn: bool,
}

/// As derived, but silent on `ignore_drawn` where it is `false`: a saved state is known again by this text (F-1661), and one
/// from before the field must still fit.
impl std::fmt::Debug for ContactPair {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut s = f.debug_struct("ContactPair");
        s.field("contactor", &self.contactor)
            .field("target", &self.target)
            .field("penalty", &self.penalty)
            .field("initial_gaps", &self.initial_gaps)
            .field("offset", &self.offset)
            .field("place_gap", &self.place_gap)
            .field("friction", &self.friction)
            .field("tangential_penalty", &self.tangential_penalty);
        if self.ignore_drawn {
            s.field("ignore_drawn", &true);
        }
        s.finish()
    }
}

impl ContactPair {
    /// A pair without initial-gap offsets.
    pub fn new(contactor: &str, target: Target, penalty: f64) -> ContactPair {
        ContactPair {
            contactor: contactor.to_string(),
            target,
            penalty,
            initial_gaps: Vec::new(),
            offset: 0.0,
            place_gap: None,
            friction: 0.0,
            tangential_penalty: None,
            ignore_drawn: false,
        }
    }
    /// The same pair, whose surfaces count as lying on each other in the undeformed model (F-1736, ADR 1792).
    pub fn ignore_drawn(mut self, ignore: bool) -> ContactPair {
        self.ignore_drawn = ignore;
        self
    }
    /// The same pair with the coefficient of friction `friction`.
    pub fn friction(mut self, friction: f64) -> ContactPair {
        self.friction = friction;
        self
    }
    /// The same pair with another tangential penalty than the normal one.
    pub fn tangential_penalty(mut self, penalty: f64) -> ContactPair {
        self.tangential_penalty = Some(penalty);
        self
    }
    /// The same pair with `offset` added to all its gaps: an interference `d` is the offset `-d` (ADR 1677).
    pub fn offset(mut self, offset: f64) -> ContactPair {
        self.offset = offset;
        self
    }
    /// The same pair with a gap that depends on the place (F-1660, ADR 1742).
    pub fn place_gap(mut self, gap: place::PlaceGap) -> ContactPair {
        self.place_gap = Some(gap);
        self
    }
    /// The same pair with the initial-gap offset `g0` at the contactor node `node`.
    pub fn initial_gap(mut self, node: usize, g0: f64) -> ContactPair {
        self.initial_gaps.push((node, g0));
        self
    }
}

/// The body of the contact driver (ADR 0507 D3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Kinematics {
    /// The linear body `K u` (small displacements); the gap at `X + u`.
    #[default]
    Linear,
    /// The total Lagrangian body of [`crate::nonlinear`] (F-397).
    TotalLagrangian,
}

/// Options of the contact driver.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ContactOptions {
    /// Load steps of equal size (at least 1).
    pub steps: usize,
    /// The largest penetration, and the largest gap at an active node, accepted after augmentation, m (absolute; ADR 0507
    /// amendment 3).
    pub penetration_tolerance: f64,
    /// Newton solves after the first one of a step (Uzawa updates); 0 is the pure penalty without a tolerance test.
    pub max_augmentations: usize,
    /// Cycle events allowed in one Newton solve (ADR 0507 D6).
    pub max_cycles: usize,
    /// The search distance, m (`None`: the longest current edge of each target face).
    pub search_distance: Option<f64>,
    /// The body.
    pub kinematics: Kinematics,
    /// The Newton iteration and its criteria (`steps` and `max_halvings` are not used).
    pub newton: NewtonOptions,
    /// The factor of the linear body's reduced tangent (ADR 0533): [`DirectFactor::SparseMinimumDegree`] (the default, the
    /// up-looking sparse `L D L^T` after approximate minimum degree) or [`DirectFactor::SupernodalNestedDissection`] (the
    /// supernodal multifrontal `L D L^T` after nested dissection by level structures of the tangent's pattern). The envelope
    /// is refused. With [`Kinematics::TotalLagrangian`] the supernodal choice is passed to
    /// [`solve_from`](crate::nonlinear::solve_from) as [`NewtonOptions::factor`] (ADR 0542 D3); with the linear body
    /// `newton.factor` must be the envelope (key `"solver"`).
    pub factor: DirectFactor,
    /// The search for candidate target faces (ADR 0540 D1): [`SearchMethod::Buckets`] (the default) or
    /// [`SearchMethod::AllFaces`]; both give the same bits.
    pub search_method: SearchMethod,
    /// The contactor of Hex20 and Tet10 faces (ADR 0551 D4): [`QuadraticContactor::GaussPoints`] (the default) or
    /// [`QuadraticContactor::Mortar`]; Hex8 and Tet4 contactor faces keep their node contactors either way.
    pub quadratic_contactor: QuadraticContactor,
    /// Whether the contactor of Tet10 faces is summed at points that treat the three corners alike ([`points::rule`], F-1667);
    /// `false`, the default, takes the load rule.
    pub symmetric_points: bool,
    /// Whether every contactor point keeps the place opposite and the normal that it has in the undeformed model (F-1681, ADR
    /// 1765 amendment 2). Without friction the end state is then a single one, whatever the way to it. For bodies that slide
    /// little against the size of a face; [`ContactSet::slid`] says how far they did. The linear body alone; `false`, the
    /// default, looks for the place in the deformed state.
    pub small_sliding: bool,
    /// With [`Kinematics::TotalLagrangian`]: an iteration whose exact tangent fails the pivot test is taken with the contact
    /// matrix without its curvature part, `eps G G^T` (ADR 0570 D3; `false`, the default, keeps the refusal). The linear
    /// body always does this (ADR 0507 amendment 2) and does not read the option.
    pub curvature_fallback: bool,
    /// With friction: the bound of the tangential force follows the normal force inside a Newton solve (F-1615, ADR 1698;
    /// `false`, the default, holds it during the solve and moves it between solves). The tangent is then not symmetric and
    /// is factored by [`EnvelopeLu`] whatever [`ContactOptions::factor`] says: for a check on small meshes.
    pub coupled_friction: bool,
    /// With friction: the share of its first residual at which a solve ends while the bounds of friction are still to be moved
    /// (F-1780, ADR 1836). The solve that ends a load step is as tight as without it, `None`, the default. Nothing changes
    /// without friction, with [`ContactOptions::coupled_friction`] and with the total Lagrangian body.
    pub loose_passes: Option<f64>,
    /// Whether the linear bodies are condensed to their contact nodes (F-1643, ADR 1724); off by default.
    pub condense: condense::Condense,
    /// The condensed bodies of the last solve with these options or a clone of them.
    pub kept_bodies: condense::KeptBodies,
    /// The states of the solves with these options or a clone of them, to go on from (F-1661, ADR 1743); off by default.
    pub keep: keep::Keep,
}

impl ContactOptions {
    /// `steps` load steps and the penetration tolerance; 20 augmentations, 3 cycle events, the linear body, the Newton
    /// options of `NewtonOptions::new(1)`.
    pub fn new(steps: usize, penetration_tolerance: f64) -> ContactOptions {
        ContactOptions {
            steps,
            penetration_tolerance,
            max_augmentations: 20,
            max_cycles: 3,
            search_distance: None,
            kinematics: Kinematics::Linear,
            newton: NewtonOptions::new(1),
            factor: DirectFactor::SparseMinimumDegree,
            search_method: SearchMethod::Buckets,
            quadratic_contactor: QuadraticContactor::GaussPoints,
            symmetric_points: false,
            small_sliding: false,
            curvature_fallback: false,
            coupled_friction: false,
            loose_passes: None,
            condense: condense::Condense::Off,
            kept_bodies: condense::KeptBodies::default(),
            keep: keep::Keep::default(),
        }
    }
    /// The same options with the linear bodies condensed or not (F-1643, ADR 1724 D4).
    pub fn condense(mut self, c: condense::Condense) -> ContactOptions {
        self.condense = c;
        self
    }
    /// The same options with the points of triangular faces that treat the corners alike, or not (F-1667, ADR 1749).
    pub fn symmetric_points(mut self, on: bool) -> ContactOptions {
        self.symmetric_points = on;
        self
    }
    /// The same options with the places opposite taken from the undeformed model, or not (F-1681, ADR 1765 amendment 2).
    pub fn small_sliding(mut self, on: bool) -> ContactOptions {
        self.small_sliding = on;
        self
    }
    /// The same options with a handle for the states of the solves (F-1661, ADR 1743 D9).
    pub fn keep(mut self, k: keep::Keep) -> ContactOptions {
        self.keep = k;
        self
    }
    /// The same options with the bound of friction coupled to the normal force inside a Newton solve, or not.
    pub fn coupled_friction(mut self, on: bool) -> ContactOptions {
        self.coupled_friction = on;
        self
    }
    /// The same options with solves that end at this share of their first residual, but for the last of a load step, or
    /// without (F-1780, ADR 1836).
    pub fn loose_passes(mut self, share: Option<f64>) -> ContactOptions {
        self.loose_passes = share;
        self
    }
    /// The same options with the curvature-free fallback of the total Lagrangian body on or off (ADR 0570 D3).
    pub fn curvature_fallback(mut self, on: bool) -> ContactOptions {
        self.curvature_fallback = on;
        self
    }
    /// The same options with another contactor of Hex20 and Tet10 faces (ADR 0551 D4).
    pub fn quadratic_contactor(mut self, c: QuadraticContactor) -> ContactOptions {
        self.quadratic_contactor = c;
        self
    }
    /// The same options with another search for the candidate faces (ADR 0540 D1).
    pub fn search_method(mut self, s: SearchMethod) -> ContactOptions {
        self.search_method = s;
        self
    }
    /// The same options with another body.
    pub fn kinematics(mut self, k: Kinematics) -> ContactOptions {
        self.kinematics = k;
        self
    }
    /// The same options with another augmentation count.
    pub fn max_augmentations(mut self, n: usize) -> ContactOptions {
        self.max_augmentations = n;
        self
    }
    /// The same options with another cycle count.
    pub fn max_cycles(mut self, n: usize) -> ContactOptions {
        self.max_cycles = n;
        self
    }
    /// The same options with a search distance.
    pub fn search_distance(mut self, d: f64) -> ContactOptions {
        self.search_distance = Some(d);
        self
    }
    /// The same options with other Newton options.
    pub fn newton(mut self, o: NewtonOptions) -> ContactOptions {
        self.newton = o;
        self
    }
    /// The same options with another factor of the linear body's tangent (ADR 0533).
    pub fn factor(mut self, f: DirectFactor) -> ContactOptions {
        self.factor = f;
        self
    }

    fn check(&self) -> Result<()> {
        if self.steps == 0 {
            return Err(FemError::InvalidValue {
                key: "steps",
                reason: "0 load steps: at least 1".to_string(),
            });
        }
        if !(self.penetration_tolerance >= 0.0 && self.penetration_tolerance.is_finite()) {
            return Err(FemError::InvalidValue {
                key: "penetration_tolerance",
                reason: format!("{:e}: must be finite and not negative", self.penetration_tolerance),
            });
        }
        if let Some(s) = self.loose_passes.filter(|s| !(*s > 0.0 && *s < 1.0)) {
            return Err(FemError::InvalidValue {
                key: "loose_passes",
                reason: format!("{s:e}: must lie between 0 and 1"),
            });
        }
        if let Some(d) = self.search_distance {
            if !(d > 0.0 && d.is_finite()) {
                return Err(FemError::InvalidValue {
                    key: "search_distance",
                    reason: format!("{d:e}: must be positive and finite"),
                });
            }
        }
        match self.factor {
            DirectFactor::SparseMinimumDegree => {}
            DirectFactor::SupernodalNestedDissection => {}
            other => {
                return Err(FemError::InvalidValue {
                    key: "solver",
                    reason: format!(
                        "{other:?}: the contact driver factors by SparseMinimumDegree or SupernodalNestedDissection"
                    ),
                })
            }
        }
        if self.kinematics == Kinematics::Linear && self.newton.factor != DirectFactor::Envelope {
            return Err(FemError::InvalidValue {
                key: "solver",
                reason: format!(
                    "newton.factor {:?}: the linear body's factor is ContactOptions::factor (ADR 0542 D3)",
                    self.newton.factor
                ),
            });
        }
        if self.kinematics == Kinematics::Linear && self.newton.line_search {
            return Err(FemError::InvalidValue {
                key: "line_search",
                reason: "newton.line_search: the linear body's loop takes the full Newton step (ADR 0607 D1)"
                    .to_string(),
            });
        }
        if self.kinematics == Kinematics::Linear && self.newton.unsymmetric {
            return Err(FemError::InvalidValue {
                key: "solver",
                reason: "newton.unsymmetric: the linear body's loop factors the symmetric tangent (ADR 0560 D4)"
                    .to_string(),
            });
        }
        // ADR 0719 D1: the contact driver does not read the retry of the load-stepping driver.
        self.newton.refuse_indefinite_retry("the contact solve")?;
        let mut o = self.newton.clone();
        o.steps = 1;
        o.check()
    }
}

/// The state of one contactor node (or Gauss point of a quadratic contactor face, ADR 0540 D4).
#[derive(Debug, Clone, PartialEq)]
pub struct ContactNode {
    /// The pair index.
    pub pair: usize,
    /// The node; for a Gauss point the point's id `n_nodes + k` (`n_nodes` the mesh's node count, `k` the point's index over
    /// the model's Gauss-point pairs in pair order, faces in set order, points in rule order).
    pub node: usize,
    /// For a Gauss point: its contactor face and local coordinates on it; `None` for a node.
    pub point: Option<(FaceRef, [f64; 2])>,
    /// The node's area (D4), m^2 (a Gauss point's weight on the face).
    pub area: f64,
    /// The gap (with the offset), m; `None` when no target face is in reach.
    pub gap: Option<f64>,
    /// The force `t = max(0, lambda - eps A g)`, N (0 when not active).
    pub force: f64,
    /// `force / area`, Pa.
    pub pressure: f64,
    /// Whether the node is active (`lambda - eps A g >= 0` with a gap).
    pub active: bool,
    /// The target face (deformable targets).
    pub face: Option<FaceRef>,
    /// The local coordinates of the closest point on that face.
    pub local: [f64; 2],
    /// The target's normal there.
    pub normal: Vec3,
}

/// One Newton solve of the driver.
#[derive(Debug, Clone, PartialEq)]
pub struct NewtonSolve {
    /// The relative residuals of the iterations.
    pub residuals: Vec<f64>,
    /// The energies of the corrections.
    pub energies: Vec<f64>,
    /// The active contactor nodes (ascending, all pairs) at every evaluation of the contact set.
    pub active_sets: Vec<Vec<usize>>,
    /// The largest penetration at the converged state, m.
    pub penetration: f64,
    /// Iterations taken with the contact matrix without its curvature part because the exact tangent failed the pivot
    /// test (linear body, ADR 0507 amendment 2; the total Lagrangian body with `ContactOptions::curvature_fallback`, ADR
    /// 0570, else 0).
    pub convex_iterations: usize,
    /// The step lengths of the line search of the total Lagrangian body with `NewtonOptions::line_search` (ADR 0607 D1),
    /// one per correction; and those of a solve of the linear body that began again with steps that end at the lowest energy
    /// (F-1681, ADR 1765). Empty otherwise.
    pub step_lengths: Vec<f64>,
    /// Where faces are held (ADR 1720 D2): how many closed points would have another face opposite, or be open, if they
    /// were free to choose at this state, and the largest change of their gap, m. The state is then one of several near
    /// each other. With friction only with `symmetric_points`; `None` where no face is held.
    pub other_faces: Option<(usize, f64)>,
    /// Of a solve accepted at the rounding of its forces (linear body, ADR 1677 amendment 3): the bound of that rounding
    /// over the reference of the residual. `None` for a solve that met both tolerances.
    pub rounding: Option<f64>,
}

/// One load step of the driver.
#[derive(Debug, Clone, PartialEq)]
pub struct ContactStep {
    /// The load step (1-based).
    pub step: usize,
    /// The load factor.
    pub load_factor: f64,
    /// The Newton solves: the first one and one per augmentation.
    pub solves: Vec<NewtonSolve>,
    /// The displacement at the end of the step.
    pub displacement: Vec<f64>,
    /// The reactions at the end of the step (`f_int + f_c + f_extra - f` at the prescribed equations, 0 elsewhere).
    pub reactions: Vec<f64>,
    /// The contactor nodes at the end of the step, with the forces of the accepted solve.
    pub nodes: Vec<ContactNode>,
    /// The stage of the step (1-based; F-1615).
    pub stage: usize,
    /// The friction of the points of the pairs that have it, at the end of the step (F-1615).
    pub friction: Vec<FrictionNode>,
}

/// The result of [`solve`].
#[derive(Debug, Clone, PartialEq)]
pub struct ContactResult {
    /// Displacement, reactions (`f_int + f_c + f_extra - f` at the prescribed equations) and statistics at load factor 1.
    pub result: SolidResult,
    /// The steps in order.
    pub steps: Vec<ContactStep>,
    /// The contactor nodes at load factor 1 (pair by pair, nodes ascending), with the forces of the accepted solve.
    pub nodes: Vec<ContactNode>,
    /// The committed element states (total Lagrangian; empty states for the linear body).
    pub states: Vec<ElementState>,
    /// The end of the path, from which [`friction::solve_stages`] can go on (F-1615).
    pub end: ContactState,
    /// The force of each pair on its contactor surface at load factor 1, N ([`ContactSet::resultants`] with the faces of the
    /// solve, ADR 1720).
    pub forces: Vec<Vec3>,
    /// What became of [`ContactOptions::condense`]; `None` when it is off.
    pub condensation: Option<condense::Condensation>,
}

/// The part of the mean edge of the opposite faces up to which [`ContactOptions::small_sliding`] serves (F-1681, ADR 1765
/// amendment 2).
pub const SMALL_SLIDE: f64 = 0.2;

/// The mean edges of the opposite faces from which on a body that nothing holds ends the run (F-1763, ADR 1819).
const FAR_SLIDE: f64 = 3.0;

/// What [`ContactSet::slid`] says of a pair.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Slid {
    /// The longest way of a closed point along the opposite surface, m.
    pub length: f64,
    /// The mean edge of the opposite faces, m; 0 for a rigid target.
    pub edge: f64,
    /// The points that lie in the other body by their places in the undeformed model, had no face opposite in the solve, so
    /// that they bear nothing, and slid by at most [`SMALL_SLIDE`] of `edge`.
    pub lost: usize,
    /// The longest way of these, m.
    pub lost_by: f64,
}

/// ADR 0571 (F-638): the traction of a mortar pair recovered at one load-rule point of a contactor face.
#[derive(Debug, Clone, PartialEq)]
pub struct RecoveredTraction {
    /// The pair index.
    pub pair: usize,
    /// The contactor face.
    pub face: FaceRef,
    /// The load-rule point on it (local coordinates).
    pub local: [f64; 2],
    /// The point in the reference configuration, `sum_b N_b X_b`.
    pub position: Vec3,
    /// The point's reference weight `w_g |X_{,u} x X_{,v}|`, m^2.
    pub weight: f64,
    /// The recovered traction `sum_a (t_a/A_a) Phi_a` there, Pa (nominal, per reference area).
    pub pressure: f64,
}

#[derive(Debug, Clone)]
enum TargetData {
    Plane {
        point: Vec3,
        normal: Vec3,
    },
    /// ADR 0540 D2: a sphere (`axis` `None`) or a cylinder (`point` on the axis, the unit `axis`).
    Curved {
        point: Vec3,
        axis: Option<Vec3>,
        radius: f64,
    },
    Faces(Vec<TargetFace>),
}

/// The shape of a face (ADR 0540 D3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Shape {
    /// Hex8: bilinear, 4 nodes.
    Quad4,
    /// Hex20: serendipity, 8 nodes.
    Quad8,
    /// Tet4: linear, 3 nodes.
    Tri3,
    /// Tet10: quadratic, 6 nodes.
    Tri6,
}

impl Shape {
    fn corners(self) -> usize {
        match self {
            Shape::Quad4 | Shape::Quad8 => 4,
            Shape::Tri3 | Shape::Tri6 => 3,
        }
    }
    /// Whether the contactor of such a face is its Gauss points (ADR 0540 D3).
    fn by_points(self) -> bool {
        matches!(self, Shape::Quad8 | Shape::Tri6)
    }
}

#[derive(Debug, Clone)]
struct TargetFace {
    face: FaceRef,
    nodes: Vec<usize>,
    shape: Shape,
}

/// A Gauss point of a quadratic contactor face (ADR 0540 D3): its face, local coordinates, the face's nodes and their
/// shape-function values there.
#[derive(Debug, Clone)]
struct GaussPoint {
    face: FaceRef,
    local: [f64; 2],
    nodes: Vec<usize>,
    weights: Vec<f64>,
    /// The weight of the point in the rule on the reference face.
    share: f64,
}

#[derive(Debug, Clone)]
struct PairData {
    target: TargetData,
    nodes: Vec<usize>,
    areas: Vec<f64>,
    offsets: Vec<f64>,
    eps: Vec<f64>,
    /// The coefficient of friction and the tangential penalty per unit area (F-1615).
    friction: f64,
    tangential_penalty: f64,
    /// [`ContactPair::ignore_drawn`].
    ignore_drawn: bool,
    /// The Gauss points (one per entry of `nodes`, whose entries are then their ids); `None` for node contactors. For a
    /// mortar pair every point of the contactor faces (`nodes` are then mesh nodes).
    points: Option<Vec<GaussPoint>>,
    /// ADR 0551 D2: per entry of `nodes`, the points and coefficients `c_ag` of its weighted gap; `None` unless mortar.
    mortar: Option<Vec<Vec<(usize, f64)>>>,
    /// Of a pair that cuts its faces: what lies opposite each node (F-1699, ADR 1784).
    cover: Option<covered::Cover>,
    /// Of such a pair: the normal of the target at each corner of each face (F-1744, ADR 1800).
    normals: Option<Vec<Vec<Vec3>>>,
}

/// With small sliding: what stays the same in every state, per pair. The gaps are those of the undeformed model.
struct Fixed {
    /// Per entry of the pair.
    kins: Vec<Option<Kin>>,
    /// The target face of each contactor point.
    faces: Vec<Option<usize>>,
}

/// A contactor point: a node or a Gauss point.
#[derive(Clone, Copy)]
enum At<'a> {
    Node(usize),
    Point(&'a GaussPoint),
}

/// The kinematics of one node against its target at one state.
#[derive(Clone)]
struct Kin {
    /// The nodes of the gradient: the contactor node (or the contactor face's nodes), then the face's nodes.
    nodes: Vec<usize>,
    /// The gap without the offset.
    gap: f64,
    normal: Vec3,
    grad: Vec<f64>,
    /// The second derivative (row-major, `3 nodes` square); `None` for a plane.
    hess: Option<Vec<f64>>,
    face: Option<FaceRef>,
    /// The index of `face` in the target's faces.
    index: Option<usize>,
    local: [f64; 2],
}

struct Eval {
    kin: Option<Kin>,
    gap: f64,
    force: f64,
    active: bool,
    /// The tangential state, with friction (F-1615).
    slide: Option<Slide>,
}

#[derive(Default)]
struct History {
    sets: Vec<Vec<bool>>,
    events: usize,
    label: String,
    failure: Option<FemError>,
    /// Calls of the fallback tangent since `begin` (ADR 0570 D3).
    fallbacks: usize,
    /// The target faces of the contactor points at every evaluation since `begin`, as one number each (ADR 1720 D1).
    faces: Vec<u64>,
    /// The faces and the closed points of the last evaluation, and what changed in it (ADR 1720 D4).
    last: Option<(Choice, Vec<bool>)>,
    changes: Vec<watch::Change>,
}

/// The target face of every contactor point of every pair, by its index in the target; `None` without one.
type Choice = Vec<Vec<Option<usize>>>;

/// How far beyond its edges a face is taken, in its own coordinates: when it is searched (ADR 0507 amendment 2) and while it
/// is held (ADR 1720 D2).
const SEARCHED: f64 = 1e-2;
const HELD: f64 = 2.0 * SEARCHED;
/// The part of a face beyond its edge up to which [`ContactSet::beside`] looks for the points that lie beside the target.
const BESIDE: f64 = 5e-2;

/// So many iterations in a row that change faces alone show that points go to and fro over the borders of faces.
const FACES_ALONE: usize = 3;

/// The share of its stiffness that an open point keeps where the matrix is singular without it (F-1681, ADR 1765). It
/// changes the length of a step and not the state in which the solve ends.
const LOOSE: f64 = 1e-6;

/// The contact contribution (ADR 0507 D5): the pairs, their node areas and multipliers, the search and the cycle record.
pub struct ContactSet {
    pairs: Vec<PairData>,
    dofs: DofMap,
    reference: Vec<Vec3>,
    search: Option<f64>,
    method: SearchMethod,
    max_cycles: usize,
    multipliers: RefCell<Vec<Vec<f64>>>,
    history: RefCell<History>,
    /// ADR 1720 D2: the faces held, from the first Newton solve whose points went round in a circle on; empty before.
    held: RefCell<Choice>,
    /// ADR 0570 D3: whether the set offers the driver its tangent without the curvature part.
    fallback: bool,
    symmetric_points: bool,
    /// Zeros, one per unknown, with [`ContactOptions::small_sliding`]: the state in which the places are looked for.
    unmoved: Option<Vec<f64>>,
    /// With [`ContactOptions::small_sliding`], from the first evaluation on.
    fixed: std::cell::OnceCell<Vec<Fixed>>,
    /// [`SEARCHED`], but for a set of [`ContactSet::beside`].
    searched: f64,
    /// The tangential state of the pairs with friction (F-1615); `None` without one.
    friction: Option<RefCell<Track>>,
    /// ADR 1794 D6: how far the points overlap in the undeformed state, pair by pair, and the share of it left out.
    overlaps: Vec<Vec<f64>>,
    left_out: f64,
}

const CORNERS: [[f64; 2]; 4] = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];

/// ADR 0551 D1: the share `alpha` of a mid-edge function given to each corner of its edge.
const MORTAR_ALPHA: f64 = 0.25;

/// ADR 0551 D1: the weighting functions `Phi` of a quadratic face from its shape-function values `n` (corners first, then
/// the mid-edge nodes, the edge `c + i` from corner `i` to corner `i + 1`): `Phi_i = N_i + alpha (N_{c+i} + N_{c+i-1})`,
/// `Phi_e = (1 - 2 alpha) N_e`, a partition of unity.
fn mortar_basis(n: &[f64], corners: usize) -> Vec<f64> {
    if n.len() < 6 {
        // a face of corners only (F-1699)
        return n.to_vec();
    }
    let mut phi = vec![0.0; n.len()];
    for e in corners..n.len() {
        phi[e] = (1.0 - 2.0 * MORTAR_ALPHA) * n[e];
    }
    for i in 0..corners {
        phi[i] = n[i] + MORTAR_ALPHA * (n[corners + i] + n[corners + (i + corners - 1) % corners]);
    }
    phi
}

/// ADR 0551 D2: the weighted gap of a mortar node from its points' kinematics `pk` and its coefficients; `None` when a
/// point has no kinematics.
fn mortar_kin(pk: &[Option<Kin>], coeffs: &[(usize, f64)]) -> Option<Kin> {
    if coeffs.is_empty() {
        return None;
    }
    let mut slot: BTreeMap<usize, usize> = BTreeMap::new();
    let mut nodes = Vec::new();
    for &(g, _) in coeffs {
        let k = pk[g].as_ref()?;
        for &v in &k.nodes {
            if let std::collections::btree_map::Entry::Vacant(e) = slot.entry(v) {
                e.insert(nodes.len());
                nodes.push(v);
            }
        }
    }
    let m = 3 * nodes.len();
    let curved = coeffs
        .iter()
        .any(|&(g, _)| pk[g].as_ref().is_some_and(|k| k.hess.is_some()));
    let mut grad = vec![0.0; m];
    let mut hess = if curved { Some(vec![0.0; m * m]) } else { None };
    let mut gap = 0.0;
    let mut mean = [0.0; 3];
    for &(g, c) in coeffs {
        let k = pk[g].as_ref().expect("checked");
        gap += c * k.gap;
        for i in 0..3 {
            mean[i] += c * k.normal[i];
        }
        let map: Vec<usize> = (0..3 * k.nodes.len())
            .map(|r| 3 * slot[&k.nodes[r / 3]] + r % 3)
            .collect();
        for (r, &rr) in map.iter().enumerate() {
            grad[rr] += c * k.grad[r];
        }
        if let (Some(h), Some(hk)) = (hess.as_mut(), k.hess.as_ref()) {
            let mk = map.len();
            for (r, &rr) in map.iter().enumerate() {
                for (s2, &ss) in map.iter().enumerate() {
                    h[m * rr + ss] += c * hk[mk * r + s2];
                }
            }
        }
    }
    let len = norm(mean);
    let normal = if len > 0.0 && len.is_finite() {
        [mean[0] / len, mean[1] / len, mean[2] / len]
    } else {
        mean
    };
    Some(Kin {
        nodes,
        gap,
        normal,
        grad,
        hess,
        face: None,
        index: None,
        local: [0.0; 2],
    })
}

impl ContactSet {
    /// ADR 0571 D1 and D3 (F-638): the traction `sum_a (t_a/A_a) Phi_a` of every mortar pair at the load-rule points of its
    /// contactor faces (pairs in order, faces in set order, points in rule order), from the contactor-node states `nodes`
    /// (for example [`ContactResult::nodes`] or [`ContactSet::evaluate`]); pairs that are not mortar pairs give no entries.
    /// Refuses a mortar node missing from `nodes` and a force or area that is not finite (key `"contact nodes"`).
    pub fn recovered_tractions(&self, nodes: &[ContactNode]) -> Result<Vec<RecoveredTraction>> {
        let mut out = Vec::new();
        for (k, p) in self.pairs.iter().enumerate() {
            let (Some(_), Some(pts)) = (&p.mortar, &p.points) else {
                continue;
            };
            let mut lambda: BTreeMap<usize, f64> = BTreeMap::new();
            for n in nodes.iter().filter(|n| n.pair == k) {
                if !(n.force.is_finite() && n.area.is_finite()) {
                    return Err(FemError::InvalidValue {
                        key: "contact nodes",
                        reason: format!("pair {k}: node {}: force or area not finite", n.node),
                    });
                }
                lambda.insert(n.node, n.force / n.area);
            }
            if let Some(c) = &p.cover {
                let bearing: Vec<f64> = p.nodes.iter().map(|v| lambda.get(v).copied().unwrap_or(0.0)).collect();
                lambda.extend(p.nodes.iter().copied().zip(c.all(&bearing)));
            }
            for g in pts {
                let corners = if g.nodes.len() == 8 { 4 } else { 3 };
                let phi = mortar_basis(&g.weights, corners);
                let mut pressure = 0.0;
                for (&v, &ph) in g.nodes.iter().zip(&phi) {
                    let l = lambda.get(&v).ok_or_else(|| FemError::InvalidValue {
                        key: "contact nodes",
                        reason: format!("pair {k}: mortar node {v} is missing from the node states"),
                    })?;
                    pressure += l * ph;
                }
                let (_, d) = face_shape_functions(g.nodes.len(), g.local)?;
                let mut a1 = [0.0; 3];
                let mut a2 = [0.0; 3];
                let mut position = [0.0; 3];
                for ((&v, da), &na) in g.nodes.iter().zip(&d).zip(&g.weights) {
                    let xa = self.reference[v];
                    for i in 0..3 {
                        a1[i] += da[0] * xa[i];
                        a2[i] += da[1] * xa[i];
                        position[i] += na * xa[i];
                    }
                }
                out.push(RecoveredTraction {
                    pair: k,
                    face: g.face,
                    local: g.local,
                    position,
                    weight: g.share * norm(cross(a1, a2)),
                    pressure,
                });
            }
        }
        Ok(out)
    }
}

/// The faces of a surface set with their shapes (ADR 0540 D3): Hex8, Hex20, Tet4 and Tet10 faces; any other is refused.
fn surface_faces(model: &SolidModel, set: &str) -> Result<Vec<TargetFace>> {
    let mesh = model.mesh();
    let faces = mesh.surface_set(set).ok_or_else(|| FemError::UnknownSet {
        kind: SetKind::Surface,
        name: set.to_string(),
    })?;
    let mut out = Vec::with_capacity(faces.len());
    for &f in faces {
        let kind = mesh.element_kind(f.element);
        let nodes = mesh.face_nodes(f);
        let shape = match (kind, nodes.len()) {
            (ElementKind::Hex8, 4) => Shape::Quad4,
            (ElementKind::Hex20, 8) => Shape::Quad8,
            (ElementKind::Tet4, 3) => Shape::Tri3,
            (ElementKind::Tet10, 6) => Shape::Tri6,
            _ => {
                return Err(FemError::InvalidValue {
                    key: "contact surface",
                    reason: format!(
                        "face {} of element {} ({kind:?}) in the set '{set}': only Hex8, Hex20, Tet4 and Tet10 faces \
                         (ADR 0540 D3)",
                        f.face, f.element
                    ),
                });
            }
        };
        out.push(TargetFace { face: f, nodes, shape });
    }
    Ok(out)
}

/// The second derivatives `(uu, uv, vv)` of the face's shape functions at `uv` (ADR 0540 D3).
fn second_derivatives(shape: Shape, uv: [f64; 2]) -> Vec<[f64; 3]> {
    let [u, v] = uv;
    match shape {
        Shape::Quad4 => CORNERS.iter().map(|c| [0.0, 0.25 * c[0] * c[1], 0.0]).collect(),
        Shape::Tri3 => vec![[0.0; 3]; 3],
        Shape::Tri6 => {
            let dl = [[-1.0, -1.0], [1.0, 0.0], [0.0, 1.0]];
            let mut out = Vec::with_capacity(6);
            for l in dl {
                out.push([4.0 * l[0] * l[0], 4.0 * l[0] * l[1], 4.0 * l[1] * l[1]]);
            }
            for [i, j] in [[0usize, 1usize], [1, 2], [2, 0]] {
                let (a, b) = (dl[i], dl[j]);
                out.push([8.0 * a[0] * b[0], 4.0 * (a[0] * b[1] + b[0] * a[1]), 8.0 * a[1] * b[1]]);
            }
            out
        }
        Shape::Quad8 => {
            const REF: [[f64; 2]; 8] = [
                [-1.0, -1.0],
                [1.0, -1.0],
                [1.0, 1.0],
                [-1.0, 1.0],
                [0.0, -1.0],
                [1.0, 0.0],
                [0.0, 1.0],
                [-1.0, 0.0],
            ];
            REF.iter()
                .enumerate()
                .map(|(a, r)| {
                    let (fu, fv) = (1.0 + u * r[0], 1.0 + v * r[1]);
                    if a < 4 {
                        let s = u * r[0] + v * r[1];
                        [fv / 2.0, r[0] * r[1] * (2.0 * s + 1.0) / 4.0, fu / 2.0]
                    } else if r[0] == 0.0 {
                        [-fv, -u * r[1], 0.0]
                    } else {
                        [0.0, -v * r[0], -fu]
                    }
                })
                .collect()
        }
    }
}

/// The face geometry of the search (ADR 0507 D1): the current node positions, the reach and the box grown by it, by the
/// expressions of the all-faces loop (ADR 0540 D1).
struct FaceGeo {
    x: Vec<Vec3>,
    reach: f64,
    lo: [f64; 3],
    hi: [f64; 3],
    /// How far the face may lie outside the box of its nodes where the search still finds it.
    margin: f64,
}

impl FaceGeo {
    /// A length that the distance from `x` to the face is not below, with room for rounding.
    fn at_least(&self, x: Vec3) -> f64 {
        let less = self.reach - self.margin;
        let out = [0, 1, 2].map(|i| (self.lo[i] + less - x[i]).max(x[i] - self.hi[i] + less).max(0.0));
        let size = x.iter().fold(self.reach, |a, c| a.max(c.abs()));
        (norm(out) * (1.0 - 1e-9) - 1e-12 * size).max(0.0)
    }
}

/// A face that a point has opposite: its place in the set, the gap, and the foot of the point on it.
struct Opposite {
    index: usize,
    gap: f64,
    foot: Foot,
}

/// The grid of buckets of one pair's target faces at one state (ADR 0540 D1).
struct Grid {
    geo: Vec<FaceGeo>,
    origin: [f64; 3],
    top: [f64; 3],
    size: [f64; 3],
    counts: [usize; 3],
    start: Vec<usize>,
    list: Vec<usize>,
}

impl Grid {
    fn coordinate(&self, x: Vec3, i: usize) -> usize {
        if self.size[i] > 0.0 {
            let c = ((x[i] - self.origin[i]) / self.size[i]).floor();
            let last = (self.counts[i] - 1) as f64;
            if c >= last {
                self.counts[i] - 1
            } else {
                c as usize
            }
        } else {
            0
        }
    }
    fn cell(&self, c: [usize; 3]) -> usize {
        c[0] + self.counts[0] * (c[1] + self.counts[1] * c[2])
    }
    /// The faces listed in the cell of `x`, ascending; none outside the grid.
    fn candidates(&self, x: Vec3) -> &[usize] {
        if !(0..3).all(|i| x[i] >= self.origin[i] && x[i] <= self.top[i]) {
            return &[];
        }
        let k = self.cell([self.coordinate(x, 0), self.coordinate(x, 1), self.coordinate(x, 2)]);
        &self.list[self.start[k]..self.start[k + 1]]
    }
    /// The grid of the faces' geometry; `None` when a value is not finite (the all-faces loop is used).
    fn build(geo: Vec<FaceGeo>) -> Option<Grid> {
        let finite = |v: &[f64]| v.iter().all(|x| x.is_finite());
        if geo.is_empty()
            || !geo
                .iter()
                .all(|g| g.reach.is_finite() && finite(&g.lo) && finite(&g.hi) && g.x.iter().all(|p| finite(p)))
        {
            return None;
        }
        let mut origin = [f64::INFINITY; 3];
        let mut top = [f64::NEG_INFINITY; 3];
        let mut size = [0.0f64; 3];
        for g in &geo {
            for i in 0..3 {
                origin[i] = origin[i].min(g.lo[i]);
                top[i] = top[i].max(g.hi[i]);
                size[i] = size[i].max(g.hi[i] - g.lo[i]);
            }
        }
        let limit = 8 * geo.len() + 64;
        let count = |size: &[f64; 3]| -> [usize; 3] {
            let mut n = [1usize; 3];
            for i in 0..3 {
                if size[i] > 0.0 {
                    n[i] = (((top[i] - origin[i]) / size[i]).floor() as usize).saturating_add(1);
                }
            }
            n
        };
        let mut counts = count(&size);
        while counts.iter().fold(1usize, |a, &b| a.saturating_mul(b)) > limit {
            for s in &mut size {
                *s *= 2.0;
            }
            counts = count(&size);
        }
        let mut grid = Grid {
            geo: Vec::new(),
            origin,
            top,
            size,
            counts,
            start: Vec::new(),
            list: Vec::new(),
        };
        let ncell = counts[0] * counts[1] * counts[2];
        let ranges: Vec<([usize; 3], [usize; 3])> = geo
            .iter()
            .map(|g| {
                (
                    [
                        grid.coordinate(g.lo, 0),
                        grid.coordinate(g.lo, 1),
                        grid.coordinate(g.lo, 2),
                    ],
                    [
                        grid.coordinate(g.hi, 0),
                        grid.coordinate(g.hi, 1),
                        grid.coordinate(g.hi, 2),
                    ],
                )
            })
            .collect();
        let mut start = vec![0usize; ncell + 1];
        for (lo, hi) in &ranges {
            for k in lo[2]..=hi[2] {
                for j in lo[1]..=hi[1] {
                    for i in lo[0]..=hi[0] {
                        start[grid.cell([i, j, k]) + 1] += 1;
                    }
                }
            }
        }
        for c in 0..ncell {
            start[c + 1] += start[c];
        }
        let mut fill = start.clone();
        let mut list = vec![0usize; start[ncell]];
        for (f, (lo, hi)) in ranges.iter().enumerate() {
            for k in lo[2]..=hi[2] {
                for j in lo[1]..=hi[1] {
                    for i in lo[0]..=hi[0] {
                        let c = grid.cell([i, j, k]);
                        list[fill[c]] = f;
                        fill[c] += 1;
                    }
                }
            }
        }
        grid.start = start;
        grid.list = list;
        grid.geo = geo;
        Some(grid)
    }
}

/// The gap, normal and second derivative of a point at `x` outside a rigid sphere (`axis` `None`, centre `point`) or
/// cylinder (ADR 0540 D2).
fn curved(x: Vec3, point: Vec3, axis: Option<Vec3>, radius: f64) -> Option<(f64, Vec3, Vec<f64>)> {
    let mut d = sub(x, point);
    if let Some(e) = axis {
        let s = dot(d, e);
        d = [d[0] - s * e[0], d[1] - s * e[1], d[2] - s * e[2]];
    }
    let len = norm(d);
    if !(len > 0.0 && len.is_finite()) {
        return None;
    }
    let n = [d[0] / len, d[1] / len, d[2] / len];
    let e = axis.unwrap_or([0.0; 3]);
    let mut h = vec![0.0; 9];
    for i in 0..3 {
        for j in 0..3 {
            let delta = if i == j { 1.0 } else { 0.0 };
            h[3 * i + j] = (delta - e[i] * e[j] - n[i] * n[j]) / len;
        }
    }
    Some((len - radius, n, h))
}

/// The gradient and second derivative of a Gauss point's gap over its contactor face's nodes then the target's (ADR 0540
/// D3: the chain through `x_g = sum M_a x_a`), from those over the point and the target's nodes.
fn expand(p: &GaussPoint, grad: &[f64], hess: Option<&[f64]>) -> (Vec<f64>, Option<Vec<f64>>) {
    let kc = p.nodes.len();
    let m0 = grad.len();
    let kt = m0 / 3 - 1;
    let m = 3 * (kc + kt);
    // The full coordinate r: (block, component) -> (point-level index, weight).
    let map = |r: usize| -> (usize, f64) {
        let (b, c) = (r / 3, r % 3);
        if b < kc {
            (c, p.weights[b])
        } else {
            (3 + 3 * (b - kc) + c, 1.0)
        }
    };
    let g: Vec<f64> = (0..m)
        .map(|r| {
            let (i, w) = map(r);
            w * grad[i]
        })
        .collect();
    let h = hess.map(|h0| {
        let mut h = vec![0.0; m * m];
        for r in 0..m {
            let (i, wi) = map(r);
            for s in 0..m {
                let (j, wj) = map(s);
                h[m * r + s] = wi * wj * h0[m0 * i + j];
            }
        }
        h
    });
    (g, h)
}

/// The closest point of a point on a face, with what its derivatives are made from.
struct Foot {
    xi: [f64; 2],
    /// The gap of the projection.
    gap: f64,
    normal: Vec3,
    /// The shape functions, their derivatives and the tangents at `xi`.
    n: Vec<f64>,
    d: Vec<[f64; 2]>,
    a: [Vec3; 2],
    /// The matrices `C` and `A^-1` of the second derivative.
    c: [[f64; 2]; 2],
    ai: [[f64; 2]; 2],
}

impl Foot {
    /// The foot with the normal curvature `h` (ADR 0540 D3); `None` where the face or the foot is degenerate.
    fn of(
        xi: [f64; 2],
        from: Vec3,
        n: Vec<f64>,
        d: Vec<[f64; 2]>,
        a: [Vec3; 2],
        h: impl Fn(Vec3) -> [[f64; 2]; 2],
    ) -> Option<Foot> {
        let nr = cross(a[0], a[1]);
        let len = norm(nr);
        if len <= 0.0 || !len.is_finite() {
            return None;
        }
        let normal = [nr[0] / len, nr[1] / len, nr[2] / len];
        let gap = dot(from, normal);
        let m = [[dot(a[0], a[0]), dot(a[0], a[1])], [dot(a[1], a[0]), dot(a[1], a[1])]];
        let h = h(normal);
        let am = [
            [m[0][0] - gap * h[0][0], m[0][1] - gap * h[0][1]],
            [m[1][0] - gap * h[1][0], m[1][1] - gap * h[1][1]],
        ];
        let mi = inv2(m)?;
        let ai = inv2(am)?;
        let c = mul2(mul2(mi, h), ai);
        Some(Foot {
            xi,
            gap,
            normal,
            n,
            d,
            a,
            c,
            ai,
        })
    }

    /// The gradient of the gap over the point and the nodes of the face: the normal, then `-N_b` times the normal.
    fn gradient(&self) -> Vec<f64> {
        let mut grad = self.normal.to_vec();
        for n in &self.n {
            grad.extend(self.normal.map(|c| -n * c));
        }
        grad
    }

    /// The second derivative over the same coordinates.
    fn hessian(&self) -> Vec<f64> {
        let (k, g, c, ai) = (self.n.len(), self.gap, &self.c, &self.ai);
        let q = 3 * (k + 1);
        // T_alpha (blocks a_alpha, -N_b a_alpha) and P_alpha (blocks 0, N_{b,alpha} n)
        let mut t = [vec![0.0; q], vec![0.0; q]];
        let mut pv = [vec![0.0; q], vec![0.0; q]];
        for al in 0..2 {
            for i in 0..3 {
                t[al][i] = self.a[al][i];
                for b in 0..k {
                    t[al][3 + 3 * b + i] = -self.n[b] * self.a[al][i];
                    pv[al][3 + 3 * b + i] = self.d[b][al] * self.normal[i];
                }
            }
        }
        // d2g = - T^T C T - T^T A^-1 P - P^T A^-1 T - g P^T A^-1 P (ADR 0540 D3).
        let mut hess = vec![0.0; q * q];
        for al in 0..2 {
            for be in 0..2 {
                let (cab, aab) = (c[al][be], ai[al][be]);
                for r in 0..q {
                    let (tr, pr) = (t[al][r], pv[al][r]);
                    for s in 0..q {
                        hess[q * r + s] -=
                            cab * tr * t[be][s] + aab * (tr * pv[be][s] + pr * t[be][s]) + g * aab * pr * pv[be][s];
                    }
                }
            }
        }
        hess
    }
}

/// The closest point of `xs` on a face of any shape (ADR 0540 D3), or `None` when the projection does not converge inside
/// the face grown by `tol`.
#[allow(clippy::type_complexity)]
fn project_general(xs: Vec3, x: &[Vec3], shape: Shape, tol: f64) -> Option<Foot> {
    let k = x.len();
    let tri = shape.corners() == 3;
    let mut xi = if tri { [1.0 / 3.0, 1.0 / 3.0] } else { [0.0; 2] };
    let geom = |xi: [f64; 2]| -> Option<(Vec<f64>, Vec<[f64; 2]>, Vec3, [Vec3; 2], [Vec3; 3])> {
        let (n, d) = face_shape_functions(k, xi).ok()?;
        let dd = second_derivatives(shape, xi);
        let mut p = [0.0; 3];
        let mut a = [[0.0; 3]; 2];
        let mut s = [[0.0; 3]; 3];
        for b in 0..k {
            for i in 0..3 {
                p[i] += n[b] * x[b][i];
                a[0][i] += d[b][0] * x[b][i];
                a[1][i] += d[b][1] * x[b][i];
                for (q, sq) in s.iter_mut().enumerate() {
                    sq[i] += dd[b][q] * x[b][i];
                }
            }
        }
        Some((n, d, p, a, s))
    };
    let mut converged = false;
    let mut last_step = f64::INFINITY;
    for _ in 0..30 {
        let (_, _, p, a, s) = geom(xi)?;
        let dv = sub(xs, p);
        let rhs = [dot(dv, a[0]), dot(dv, a[1])];
        let m = [
            [dot(a[0], a[0]) - dot(dv, s[0]), dot(a[0], a[1]) - dot(dv, s[1])],
            [dot(a[0], a[1]) - dot(dv, s[1]), dot(a[1], a[1]) - dot(dv, s[2])],
        ];
        let mi = inv2(m)?;
        let step = [
            mi[0][0] * rhs[0] + mi[0][1] * rhs[1],
            mi[1][0] * rhs[0] + mi[1][1] * rhs[1],
        ];
        xi[0] += step[0];
        xi[1] += step[1];
        if !(xi[0].is_finite() && xi[1].is_finite()) || xi[0].abs() > 10.0 || xi[1].abs() > 10.0 {
            return None;
        }
        last_step = step[0].abs().max(step[1].abs());
        if last_step <= 1e-14 {
            converged = true;
            break;
        }
    }
    // ADR 0517 amendment 1: the rounding floor.
    if !converged && last_step <= 1e-10 {
        converged = true;
    }
    if !converged {
        return None;
    }
    let inside = if tri {
        xi[0] >= -tol && xi[1] >= -tol && xi[0] + xi[1] <= 1.0 + tol
    } else {
        xi[0].abs() <= 1.0 + tol && xi[1].abs() <= 1.0 + tol
    };
    if !inside {
        return None;
    }
    let (nn, d, p, a, s) = geom(xi)?;
    let curvature = |normal| {
        [
            [dot(normal, s[0]), dot(normal, s[1])],
            [dot(normal, s[1]), dot(normal, s[2])],
        ]
    };
    Foot::of(xi, sub(xs, p), nn, d, a, curvature)
}

/// The bilinear shape functions and their derivatives at `xi`.
fn shape(xi: [f64; 2]) -> ([f64; 4], [[f64; 2]; 4]) {
    let mut n = [0.0; 4];
    let mut d = [[0.0; 2]; 4];
    for (a, c) in CORNERS.iter().enumerate() {
        n[a] = 0.25 * (1.0 + xi[0] * c[0]) * (1.0 + xi[1] * c[1]);
        d[a][0] = 0.25 * c[0] * (1.0 + xi[1] * c[1]);
        d[a][1] = 0.25 * c[1] * (1.0 + xi[0] * c[0]);
    }
    (n, d)
}

fn comb(w: &[f64; 4], x: &[Vec3; 4]) -> Vec3 {
    let mut out = [0.0; 3];
    for a in 0..4 {
        for i in 0..3 {
            out[i] += w[a] * x[a][i];
        }
    }
    out
}

fn inv2(m: [[f64; 2]; 2]) -> Option<[[f64; 2]; 2]> {
    let det = m[0][0] * m[1][1] - m[0][1] * m[1][0];
    if det == 0.0 || !det.is_finite() {
        return None;
    }
    Some([[m[1][1] / det, -m[0][1] / det], [-m[1][0] / det, m[0][0] / det]])
}

fn mul2(a: [[f64; 2]; 2], b: [[f64; 2]; 2]) -> [[f64; 2]; 2] {
    let mut c = [[0.0; 2]; 2];
    for i in 0..2 {
        for j in 0..2 {
            c[i][j] = a[i][0] * b[0][j] + a[i][1] * b[1][j];
        }
    }
    c
}

/// The closest point of `xs` on the bilinear face `x` (ADR 0507 D1), or `None` when the projection does not converge inside
/// the face grown by `tol`.
fn project(xs: Vec3, x: &[Vec3; 4], tol: f64) -> Option<Foot> {
    let twist = [0.25, -0.25, 0.25, -0.25];
    let x12 = comb(&twist, x);
    let mut xi = [0.0f64; 2];
    let mut converged = false;
    let mut last_step = f64::INFINITY;
    for _ in 0..30 {
        let (n, d) = shape(xi);
        let p = comb(&n, x);
        let a1 = comb(&[d[0][0], d[1][0], d[2][0], d[3][0]], x);
        let a2 = comb(&[d[0][1], d[1][1], d[2][1], d[3][1]], x);
        let dv = sub(xs, p);
        let rhs = [dot(dv, a1), dot(dv, a2)];
        let c = dot(dv, x12);
        let m = [[dot(a1, a1), dot(a1, a2) - c], [dot(a1, a2) - c, dot(a2, a2)]];
        let mi = inv2(m)?;
        let step = [
            mi[0][0] * rhs[0] + mi[0][1] * rhs[1],
            mi[1][0] * rhs[0] + mi[1][1] * rhs[1],
        ];
        xi[0] += step[0];
        xi[1] += step[1];
        if !(xi[0].is_finite() && xi[1].is_finite()) || xi[0].abs() > 10.0 || xi[1].abs() > 10.0 {
            return None;
        }
        last_step = step[0].abs().max(step[1].abs());
        if last_step <= 1e-14 {
            converged = true;
            break;
        }
    }
    // ADR 0517 amendment 1: on a face small against its coordinates the steps stay at the rounding floor
    // (about ulp(|x|) over the face's half-size) above 1e-14; a last step at most 1e-10 is that floor.
    if !converged && last_step <= 1e-10 {
        converged = true;
    }
    if !converged {
        return None;
    }
    // ADR 0507 amendment 2: the bilinear face extended beyond its edges by `tol` of its half-width.
    let tol = 1.0 + tol;
    if xi[0].abs() > tol || xi[1].abs() > tol {
        return None;
    }
    let (nn, d) = shape(xi);
    let p = comb(&nn, x);
    let a = [
        comb(&[d[0][0], d[1][0], d[2][0], d[3][0]], x),
        comb(&[d[0][1], d[1][1], d[2][1], d[3][1]], x),
    ];
    let curvature = |normal| {
        let h12 = dot(normal, x12);
        [[0.0, h12], [h12, 0.0]]
    };
    Foot::of(xi, sub(xs, p), nn.to_vec(), d.to_vec(), a, curvature)
}

impl ContactSet {
    /// The contact set of `pairs` on `model` with the search distance, search method and cycle count of `options`; the
    /// multipliers start at zero. Refuses an unknown set, a face that is not a Hex8, Hex20, Tet4 or Tet10 face, a contactor
    /// set that mixes node faces (Hex8, Tet4) and Gauss-point faces (Hex20, Tet10), a penalty that is not positive and
    /// finite, a plane normal or a cylinder axis of zero or not finite length, a sphere or cylinder radius that is not
    /// positive and finite, an offset at a node that is not a contactor node or not finite (or on a Gauss-point pair), and a
    /// node without three translations.
    pub fn new(model: &SolidModel, pairs: &[ContactPair], options: &ContactOptions) -> Result<ContactSet> {
        let mut set = ContactSet::with(model, pairs, options, options.small_sliding)?;
        (0..set.pairs.len()).for_each(|k| set.leave_out_lost_points(k));
        Ok(set)
    }

    /// [`ContactSet::new`]; with `cut` a pair whose first surface has faces of corners only takes the parts of them that lie
    /// opposite a target surface (F-1699, ADR 1784).
    fn with(model: &SolidModel, pairs: &[ContactPair], options: &ContactOptions, cut: bool) -> Result<ContactSet> {
        let mesh = model.mesh();
        let dofs = model.dof_map();
        let reference = mesh.nodes().to_vec();
        let mut out = Vec::with_capacity(pairs.len());
        let mut next_point = reference.len();
        for (k, p) in pairs.iter().enumerate() {
            if !(p.penalty > 0.0 && p.penalty.is_finite()) {
                return Err(FemError::InvalidValue {
                    key: "penalty",
                    reason: format!("pair {k}: {:e}: must be positive and finite", p.penalty),
                });
            }
            friction::check_pair(k, p, options)?;
            if p.ignore_drawn && !options.small_sliding {
                return Err(FemError::InvalidValue {
                    key: "ignore_drawn",
                    reason: format!("pair {k}: needs small sliding, which keeps the places of the undeformed model"),
                });
            }
            let contactor = surface_faces(model, &p.contactor)?;
            let by_points = contactor.first().is_some_and(|f| f.shape.by_points());
            if contactor.iter().any(|f| f.shape.by_points() != by_points) {
                return Err(FemError::InvalidValue {
                    key: "contact surface",
                    reason: format!(
                        "pair {k}: the contactor set '{}' mixes node faces (Hex8, Tet4) and Gauss-point faces (Hex20, \
                         Tet10) (ADR 0540 D3)",
                        p.contactor
                    ),
                });
            }
            let mortar_pair = by_points && options.quadratic_contactor == QuadraticContactor::Mortar;
            let (nodes, areas, points, mortar) = if mortar_pair {
                // ADR 0551 D2: the nodes of the faces, their areas int Phi_a dA and coefficients by the load rule.
                let mut pts = Vec::new();
                let mut acc: BTreeMap<usize, (f64, Vec<(usize, f64)>)> = BTreeMap::new();
                for f in &contactor {
                    let x: Vec<Vec3> = f.nodes.iter().map(|&v| reference[v]).collect();
                    for (uv, wq) in points::rule(f.nodes.len(), options.symmetric_points)? {
                        let (n, d) = face_shape_functions(f.nodes.len(), uv)?;
                        let mut a1 = [0.0; 3];
                        let mut a2 = [0.0; 3];
                        for (xa, da) in x.iter().zip(&d) {
                            for i in 0..3 {
                                a1[i] += da[0] * xa[i];
                                a2[i] += da[1] * xa[i];
                            }
                        }
                        let wg = wq * norm(cross(a1, a2));
                        let phi = mortar_basis(&n, f.shape.corners());
                        let g = pts.len();
                        for (&v, &ph) in f.nodes.iter().zip(&phi) {
                            let e = acc.entry(v).or_insert((0.0, Vec::new()));
                            e.0 += ph * wg;
                            e.1.push((g, ph * wg));
                        }
                        pts.push(GaussPoint {
                            face: f.face,
                            local: uv,
                            nodes: f.nodes.clone(),
                            weights: n,
                            share: wq,
                        });
                    }
                }
                let mut ids = Vec::with_capacity(acc.len());
                let mut w = Vec::with_capacity(acc.len());
                let mut coeffs: Vec<Vec<(usize, f64)>> = Vec::with_capacity(acc.len());
                for (v, (a, list)) in acc {
                    if !(a > 0.0 && a.is_finite()) {
                        return Err(FemError::InvalidValue {
                            key: "contact surface",
                            reason: format!(
                                "pair {k}: node {v} of the contactor set '{}' has the mortar weight {a:e}: must be \
                                 positive (a distorted face, ADR 0551 D4)",
                                p.contactor
                            ),
                        });
                    }
                    ids.push(v);
                    w.push(a);
                    coeffs.push(list.into_iter().map(|(g, c)| (g, c / a)).collect());
                }
                (ids, w, Some(pts), Some(coeffs))
            } else if by_points {
                // ADR 0540 D3: the points of the face's load rule, the weight times the surface Jacobian.
                let mut ids = Vec::new();
                let mut w = Vec::new();
                let mut pts = Vec::new();
                for f in &contactor {
                    let x: Vec<Vec3> = f.nodes.iter().map(|&v| reference[v]).collect();
                    for (uv, wq) in points::rule(f.nodes.len(), options.symmetric_points)? {
                        let (n, d) = face_shape_functions(f.nodes.len(), uv)?;
                        let mut a1 = [0.0; 3];
                        let mut a2 = [0.0; 3];
                        for (xa, da) in x.iter().zip(&d) {
                            for i in 0..3 {
                                a1[i] += da[0] * xa[i];
                                a2[i] += da[1] * xa[i];
                            }
                        }
                        ids.push(next_point);
                        next_point += 1;
                        w.push(wq * norm(cross(a1, a2)));
                        pts.push(GaussPoint {
                            face: f.face,
                            local: uv,
                            nodes: f.nodes.clone(),
                            weights: n,
                            share: wq,
                        });
                    }
                }
                (ids, w, Some(pts), None)
            } else {
                // D4: the consistent share of a unit pressure, 2 x 2 Gauss on the reference face (Hex8); A/3 (Tet4).
                let mut area: BTreeMap<usize, f64> = BTreeMap::new();
                let gp = 1.0 / 3f64.sqrt();
                for f in &contactor {
                    if f.shape == Shape::Tri3 {
                        let x: Vec<Vec3> = f.nodes.iter().map(|&v| reference[v]).collect();
                        let third = 0.5 * norm(cross(sub(x[1], x[0]), sub(x[2], x[0]))) / 3.0;
                        for &v in &f.nodes {
                            *area.entry(v).or_insert(0.0) += third;
                        }
                        continue;
                    }
                    let nodes = [f.nodes[0], f.nodes[1], f.nodes[2], f.nodes[3]];
                    let x = nodes.map(|v| reference[v]);
                    for &(s, r) in &[(-gp, -gp), (gp, -gp), (gp, gp), (-gp, gp)] {
                        let (n, d) = shape([s, r]);
                        let a1 = comb(&[d[0][0], d[1][0], d[2][0], d[3][0]], &x);
                        let a2 = comb(&[d[0][1], d[1][1], d[2][1], d[3][1]], &x);
                        let j = norm(cross(a1, a2));
                        for b in 0..4 {
                            *area.entry(nodes[b]).or_insert(0.0) += n[b] * j;
                        }
                    }
                }
                (
                    area.keys().copied().collect(),
                    area.values().copied().collect(),
                    None,
                    None,
                )
            };
            let nodes: Vec<usize> = nodes;
            let areas: Vec<f64> = areas;
            if !p.offset.is_finite() {
                return Err(FemError::InvalidValue {
                    key: "offset",
                    reason: format!("pair {k}: {:e} is not finite", p.offset),
                });
            }
            let mut offsets = vec![p.offset; nodes.len()];
            if points.is_some() && !p.initial_gaps.is_empty() {
                return Err(FemError::InvalidValue {
                    key: "initial gap",
                    reason: format!(
                        "pair {k}: the contactor set '{}' is of Gauss points (Hex20 or Tet10 faces); initial gaps name \
                         nodes (ADR 0540 D3)",
                        p.contactor
                    ),
                });
            }
            for &(node, g0) in &p.initial_gaps {
                let i = nodes.binary_search(&node).map_err(|_| FemError::InvalidValue {
                    key: "initial gap",
                    reason: format!(
                        "pair {k}: node {node} is not a node of the contactor set '{}'",
                        p.contactor
                    ),
                })?;
                if !g0.is_finite() {
                    return Err(FemError::InvalidValue {
                        key: "initial gap",
                        reason: format!("pair {k}: {g0:e} at node {node} is not finite"),
                    });
                }
                offsets[i] = p.offset + g0;
            }
            if let Some(gap) = &p.place_gap {
                let of = gap.at_entries(k, &reference, &nodes, points.as_deref(), mortar.as_deref())?;
                offsets.iter_mut().zip(of).for_each(|(a, b)| *a += b);
            }
            let target = match &p.target {
                Target::RigidPlane { point, normal } => {
                    let l = norm(*normal);
                    if !(l > 0.0 && l.is_finite()) || point.iter().any(|v| !v.is_finite()) {
                        return Err(FemError::InvalidValue {
                            key: "rigid plane",
                            reason: format!("pair {k}: point {point:?}, normal {normal:?}: a finite point and normal"),
                        });
                    }
                    TargetData::Plane {
                        point: *point,
                        normal: [normal[0] / l, normal[1] / l, normal[2] / l],
                    }
                }
                Target::RigidSphere { centre, radius } => {
                    if !(*radius > 0.0 && radius.is_finite()) || centre.iter().any(|v| !v.is_finite()) {
                        return Err(FemError::InvalidValue {
                            key: "rigid sphere",
                            reason: format!(
                                "pair {k}: centre {centre:?}, radius {radius:e}: a finite centre and a positive finite \
                                 radius"
                            ),
                        });
                    }
                    TargetData::Curved {
                        point: *centre,
                        axis: None,
                        radius: *radius,
                    }
                }
                Target::RigidCylinder { point, axis, radius } => {
                    let l = norm(*axis);
                    if !(l > 0.0 && l.is_finite())
                        || point.iter().any(|v| !v.is_finite())
                        || !(*radius > 0.0 && radius.is_finite())
                    {
                        return Err(FemError::InvalidValue {
                            key: "rigid cylinder",
                            reason: format!(
                                "pair {k}: point {point:?}, axis {axis:?}, radius {radius:e}: a finite point and axis and a \
                                 positive finite radius"
                            ),
                        });
                    }
                    TargetData::Curved {
                        point: *point,
                        axis: Some([axis[0] / l, axis[1] / l, axis[2] / l]),
                        radius: *radius,
                    }
                }
                Target::Surface(set) => TargetData::Faces(surface_faces(model, set)?),
            };
            let mut all: Vec<usize> = match &points {
                Some(pts) => pts.iter().flat_map(|g| g.nodes.iter().copied()).collect(),
                None => nodes.clone(),
            };
            if let TargetData::Faces(f) = &target {
                all.extend(f.iter().flat_map(|t| t.nodes.iter().copied()));
            }
            for &v in &all {
                if dofs.components(v) < 3 {
                    return Err(FemError::InvalidValue {
                        key: "contact node",
                        reason: format!(
                            "pair {k}: node {v} has {} unknowns, three translations needed",
                            dofs.components(v)
                        ),
                    });
                }
            }
            let (mut areas, mut points, mut mortar): (Vec<f64>, _, _) = (areas, points, mortar);
            let (mut cover, mut normals) = (None, None);
            if let (true, false, Target::Surface(set)) = (cut, by_points, &p.target) {
                let opposite = surface_faces(model, set)?;
                let parts = covered::points(&reference, &contactor, &opposite, options.search_distance);
                let (covered, lists, said) =
                    covered::entries(&nodes, &areas, covered::outline(&nodes, &contactor), &parts);
                (areas, cover) = (covered, Some(said));
                points = Some(parts.into_iter().map(|q| q.0).collect());
                mortar = Some(lists);
                normals = Some(normals::of(&reference, &opposite));
            }
            let eps = areas.iter().map(|a| p.penalty * a).collect();
            out.push(PairData {
                target,
                nodes,
                areas,
                offsets,
                eps,
                friction: p.friction,
                tangential_penalty: p.tangential_penalty.unwrap_or(p.penalty),
                ignore_drawn: p.ignore_drawn,
                points,
                mortar,
                cover,
                normals,
            });
        }
        let multipliers = out.iter().map(|p| vec![0.0; p.nodes.len()]).collect();
        let friction = Track::new(&out, dofs.n_equations(), options.coupled_friction).map(RefCell::new);
        Ok(ContactSet {
            overlaps: Vec::new(),
            left_out: 0.0,
            pairs: out,
            friction,
            dofs,
            reference,
            search: options.search_distance,
            method: options.search_method,
            max_cycles: options.max_cycles,
            multipliers: RefCell::new(multipliers),
            history: RefCell::new(History::default()),
            fixed: std::cell::OnceCell::new(),
            held: RefCell::new(Vec::new()),
            fallback: options.curvature_fallback,
            symmetric_points: options.symmetric_points,
            unmoved: options.small_sliding.then(|| vec![0.0; model.dof_map().n_equations()]),
            searched: SEARCHED,
        })
    }

    /// Leaves out the points of a pair that cuts its faces for which the search finds no face, as can be at an outline of faces
    /// that lean against each other.
    fn leave_out_lost_points(&mut self, k: usize) {
        let p = &self.pairs[k];
        let (Some(points), Some(cover), Some(unmoved)) = (&p.points, &p.cover, &self.unmoved) else {
            return;
        };
        let grid = self.grid(p, unmoved);
        let found = |g: &GaussPoint| {
            self.kin_at(p, unmoved, At::Point(g), grid.as_ref(), None, false)
                .is_some()
        };
        let kept: Vec<(GaussPoint, f64)> = points
            .iter()
            .zip(&cover.pieces)
            .filter(|(g, _)| found(g))
            .map(|(g, &a)| (g.clone(), a))
            .collect();
        if kept.len() == points.len() {
            return;
        }
        let (areas, lists, cover) = covered::entries(&p.nodes, &cover.whole, cover.outline.clone(), &kept);
        let p = &mut self.pairs[k];
        for ((e, old), new) in p.eps.iter_mut().zip(&p.areas).zip(&areas) {
            *e *= new / old;
        }
        p.cover = Some(cover);
        p.areas = areas;
        p.points = Some(kept.into_iter().map(|q| q.0).collect());
        p.mortar = Some(lists);
    }

    /// Per node of the first surface of pair `pair`: its area with all of its faces, m^2, and the share of it that lies opposite
    /// the target; `None` for a pair that does not cut its faces (F-1699, ADR 1784).
    pub fn covered(&self, pair: usize) -> Option<Vec<(f64, f64)>> {
        let c = self.pairs[pair].cover.as_ref()?;
        Some(c.whole.iter().zip(&c.part).map(|(w, a)| (*w, a / w)).collect())
    }

    /// How many nodes of pair `pair` take the pressure of their neighbours, since only a sliver of their faces lies opposite.
    pub fn leaning(&self, pair: usize) -> usize {
        self.pairs[pair].cover.as_ref().map_or(0, covered::Cover::leaning)
    }

    /// What stays the same in every state with small sliding.
    fn fixed(&self, unmoved: &[f64]) -> &[Fixed] {
        self.fixed.get_or_init(|| {
            let of = |p: &PairData| {
                let grid = self.grid(p, unmoved);
                let at = |at: At| self.kin(p, unmoved, at, grid.as_ref(), None, false);
                let index = |kins: &[Option<Kin>]| kins.iter().map(|k| k.as_ref().and_then(|k| k.index)).collect();
                let kins: Vec<Option<Kin>> = match &p.points {
                    Some(points) => points.iter().map(|g| at(At::Point(g))).collect(),
                    None => p.nodes.iter().map(|&v| at(At::Node(v))).collect(),
                };
                let faces = index(&kins);
                let kins = match &p.mortar {
                    Some(lists) => lists
                        .iter()
                        .map(|list| mortar_kin(&kins, list).map(covered::trimmed))
                        .collect(),
                    None => kins,
                };
                Fixed { kins, faces }
            };
            self.pairs.iter().map(of).collect()
        })
    }

    /// The kinematics `kin` of the undeformed model at the displacement `u`: the place opposite and the normal stay.
    fn moved(&self, mut kin: Kin, u: &[f64]) -> Kin {
        for (&v, g) in kin.nodes.iter().zip(kin.grad.chunks_exact(3)) {
            kin.gap += dot(self.displacement(u, v), [g[0], g[1], g[2]]);
        }
        kin.hess = None;
        kin
    }

    /// The multipliers, pair by pair, nodes ascending (N).
    pub fn multipliers(&self) -> Vec<Vec<f64>> {
        self.multipliers.borrow().clone()
    }

    /// Sets the multipliers of pair `pair` (one per contactor node, ascending); refuses a wrong length or a negative or not
    /// finite value.
    pub fn set_multipliers(&self, pair: usize, values: &[f64]) -> Result<()> {
        let mut m = self.multipliers.borrow_mut();
        let slot = m.get_mut(pair).ok_or_else(|| FemError::InvalidValue {
            key: "multipliers",
            reason: format!("pair {pair} does not exist"),
        })?;
        if values.len() != slot.len() {
            return Err(FemError::FieldLength {
                key: "multipliers",
                expected: slot.len(),
                found: values.len(),
            });
        }
        if let Some(v) = values.iter().find(|v| !(**v >= 0.0 && v.is_finite())) {
            return Err(FemError::InvalidValue {
                key: "multipliers",
                reason: format!("{v:e}: must be finite and not negative"),
            });
        }
        slot.copy_from_slice(values);
        Ok(())
    }

    /// The contactor nodes of pair `pair`, ascending (Gauss points: their ids, ADR 0540 D4).
    pub fn nodes(&self, pair: usize) -> &[usize] {
        &self.pairs[pair].nodes
    }

    /// The number of nodes of the mesh of this set.
    pub fn n_nodes(&self) -> usize {
        self.reference.len()
    }

    /// Starts a Newton solve: clears the record of active sets (D6); `label` locates its errors.
    pub fn begin(&self, label: &str) {
        let mut h = self.history.borrow_mut();
        *h = History::default();
        h.label = label.to_string();
        self.forget_sliding();
    }

    /// The active sets recorded since [`ContactSet::begin`] (active contactor nodes, ascending, all pairs).
    pub fn active_sets(&self) -> Vec<Vec<usize>> {
        let h = self.history.borrow();
        h.sets.iter().map(|s| self.flag_nodes(s)).collect()
    }

    fn flag_nodes(&self, flags: &[bool]) -> Vec<usize> {
        let mut out: Vec<usize> = self
            .pairs
            .iter()
            .flat_map(|p| p.nodes.iter())
            .zip(flags)
            .filter(|(_, &f)| f)
            .map(|(&n, _)| n)
            .collect();
        out.sort_unstable();
        out.dedup();
        out
    }

    fn take_failure(&self) -> Option<FemError> {
        self.history.borrow_mut().failure.take()
    }

    fn position(&self, u: &[f64], node: usize) -> Vec3 {
        let x = self.reference[node];
        let e = self.dofs.equation(node, 0).expect("checked node");
        [x[0] + u[e], x[1] + u[e + 1], x[2] + u[e + 2]]
    }

    fn displacement(&self, u: &[f64], node: usize) -> Vec3 {
        let e = self.dofs.equation(node, 0).expect("checked node");
        [u[e], u[e + 1], u[e + 2]]
    }

    /// ADR 0507 amendment 3: the gap `n . sum_a N_a ((X_s - X_a) + (u_s - u_a))` from differences.
    fn face_gap(&self, u: &[f64], node: usize, face: &[usize; 4], xi: [f64; 2], n: Vec3) -> f64 {
        let (nn, _) = shape(xi);
        let (xs, us) = (self.reference[node], self.displacement(u, node));
        let mut g = 0.0;
        for (b, &v) in face.iter().enumerate() {
            let d = add(sub(xs, self.reference[v]), sub(us, self.displacement(u, v)));
            g += nn[b] * dot(d, n);
        }
        g
    }

    /// The current position of a contactor point (a Gauss point: `sum M_a x_a`, ADR 0540 D3).
    fn at_position(&self, u: &[f64], at: At) -> Vec3 {
        match at {
            At::Node(node) => self.position(u, node),
            At::Point(p) => {
                let mut x = [0.0; 3];
                for (&v, &w) in p.nodes.iter().zip(&p.weights) {
                    let y = self.position(u, v);
                    for i in 0..3 {
                        x[i] += w * y[i];
                    }
                }
                x
            }
        }
    }

    /// ADR 0540 D3: the gap from differences against a face of any shape, `n . sum_b N_b sum_a M_a ((X_a - X_b) + (u_a -
    /// u_b))` (a node: `M` is 1 at the node).
    fn general_face_gap(&self, u: &[f64], at: At, face: &TargetFace, xi: [f64; 2], n: Vec3) -> f64 {
        let Ok((nn, _)) = face_shape_functions(face.nodes.len(), xi) else {
            return f64::NAN;
        };
        let one = [1.0];
        let slot: [usize; 1];
        let (cn, cw): (&[usize], &[f64]) = match at {
            At::Node(node) => {
                slot = [node];
                (&slot, &one)
            }
            At::Point(p) => (&p.nodes, &p.weights),
        };
        let mut g = 0.0;
        for (b, &v) in face.nodes.iter().enumerate() {
            let (xb, ub) = (self.reference[v], self.displacement(u, v));
            let mut s = 0.0;
            for (&a, &w) in cn.iter().zip(cw) {
                let d = add(sub(self.reference[a], xb), sub(self.displacement(u, a), ub));
                s += w * dot(d, n);
            }
            g += nn[b] * s;
        }
        g
    }

    /// Whether a target face holds the contactor point's node (or a node of its contactor face).
    fn excluded(at: At, face: &[usize]) -> bool {
        match at {
            At::Node(node) => face.contains(&node),
            At::Point(p) => p.nodes.iter().any(|v| face.contains(v)),
        }
    }

    /// The face geometry of the search at `u` (ADR 0540 D1): the expressions of ADR 0507's loop.
    fn face_geo(&self, u: &[f64], face: &TargetFace) -> FaceGeo {
        let x: Vec<Vec3> = face.nodes.iter().map(|&v| self.position(u, v)).collect();
        let k = face.shape.corners();
        let reach = match self.search {
            Some(d) => d,
            None => (0..k).map(|a| norm(sub(x[(a + 1) % k], x[a]))).fold(0.0, f64::max),
        };
        let mut lo = [0.0; 3];
        let mut hi = [0.0; 3];
        for i in 0..3 {
            lo[i] = x.iter().map(|p| p[i]).fold(f64::INFINITY, f64::min) - reach;
            hi[i] = x.iter().map(|p| p[i]).fold(f64::NEG_INFINITY, f64::max) + reach;
        }
        // beyond the box of its nodes a curved face goes by at most twice the largest offset of a middle node, and the part
        // of a face beyond its edge that the search takes by that part of its size; both with room to spare
        let middle = |a: usize| {
            norm(std::array::from_fn(|i| {
                x[a][i] - 0.5 * (x[a - k][i] + x[(a - k + 1) % k][i])
            }))
        };
        let offset = (k..x.len()).map(middle).fold(0.0, f64::max);
        let size: f64 = (0..3).map(|i| hi[i] - lo[i] - 2.0 * reach).sum();
        let margin = 4.0 * (offset + self.searched * size);
        FaceGeo {
            x,
            reach,
            lo,
            hi,
            margin,
        }
    }

    /// The per-face tests of the search (ADR 0507 D1): the box, the projection, the gap within the reach and the smallest
    /// `|g|` (ties to the face that comes first in the set).
    #[allow(clippy::too_many_arguments)]
    fn try_face(
        &self,
        u: &[f64],
        at: At,
        xs: Vec3,
        (index, tf): (usize, &TargetFace),
        geo: &FaceGeo,
        tol: f64,
        best: &mut Option<Opposite>,
    ) {
        let inside = (0..3).all(|i| xs[i] >= geo.lo[i] && xs[i] <= geo.hi[i]);
        if !inside {
            return;
        }
        let foot = if tf.shape == Shape::Quad4 {
            project(xs, &[geo.x[0], geo.x[1], geo.x[2], geo.x[3]], tol)
        } else {
            project_general(xs, &geo.x, tf.shape, tol)
        };
        let Some(foot) = foot else {
            return;
        };
        let gap = match at {
            At::Node(node) if tf.shape == Shape::Quad4 => {
                let nodes = [tf.nodes[0], tf.nodes[1], tf.nodes[2], tf.nodes[3]];
                self.face_gap(u, node, &nodes, foot.xi, foot.normal)
            }
            _ => self.general_face_gap(u, at, tf, foot.xi, foot.normal),
        };
        if gap.abs() > geo.reach {
            return;
        }
        let nearer = |b: &Opposite| gap.abs() < b.gap.abs() || (gap.abs() == b.gap.abs() && index < b.index);
        if best.as_ref().map_or(true, nearer) {
            *best = Some(Opposite { index, gap, foot });
        }
    }

    /// The kinematics of `at` on the face found; the second derivative with `curved` alone.
    fn opposite(at: At, faces: &[TargetFace], found: Opposite, curved: bool) -> Kin {
        let Opposite { index, gap, foot } = found;
        let tf = &faces[index];
        let (grad, hess) = (foot.gradient(), curved.then(|| foot.hessian()));
        let (mut nodes, grad, hess) = match at {
            At::Node(node) => (vec![node], grad, hess),
            At::Point(p) => {
                let (grad, hess) = expand(p, &grad, hess.as_deref());
                (p.nodes.clone(), grad, hess)
            }
        };
        nodes.extend_from_slice(&tf.nodes);
        Kin {
            nodes,
            gap,
            normal: foot.normal,
            grad,
            hess,
            face: Some(tf.face),
            index: Some(index),
            local: foot.xi,
        }
    }

    /// The grid of buckets of a pair at `u` (ADR 0540 D1), or for the undeformed model with small sliding; `None` for the
    /// all-faces loop.
    fn grid(&self, pair: &PairData, u: &[f64]) -> Option<Grid> {
        let u = self.unmoved.as_deref().unwrap_or(u);
        match (&pair.target, self.method) {
            (TargetData::Faces(faces), SearchMethod::Buckets) => {
                Grid::build(faces.iter().map(|f| self.face_geo(u, f)).collect())
            }
            _ => None,
        }
    }

    /// The kinematics of `at` at `u`. With small sliding the face, the place on it and the normal are those of the undeformed
    /// model, so the gap is linear in `u`.
    /// `curved` asks for the second derivative of the gap too.
    fn kin(
        &self,
        pair: &PairData,
        u: &[f64],
        at: At,
        grid: Option<&Grid>,
        held: Option<usize>,
        curved: bool,
    ) -> Option<Kin> {
        let Some(unmoved) = &self.unmoved else {
            return self.kin_at(pair, u, at, grid, held, curved);
        };
        let mut kin = self.kin_at(pair, unmoved, at, grid, None, false)?;
        if let Some(n) = &pair.normals {
            kin = normals::turned(kin, n);
        }
        if pair.ignore_drawn {
            kin.gap = 0.0;
        }
        for (&v, g) in kin.nodes.iter().zip(kin.grad.chunks_exact(3)) {
            kin.gap += dot(self.displacement(u, v), [g[0], g[1], g[2]]);
        }
        kin.hess = None;
        Some(kin)
    }

    /// The set of these pairs with [`ContactOptions::small_sliding`], which takes the places at the nodes, not over the parts of
    /// the faces, and also finds a face for a point that lies beside the target by up to 5 % of a face: with it
    /// [`ContactSet::slid`] counts the points that bear nothing though most of their area lies on the target.
    pub fn beside(model: &SolidModel, pairs: &[ContactPair], options: &ContactOptions) -> Result<ContactSet> {
        let mut set = ContactSet::with(model, pairs, &options.clone().small_sliding(true), false)?;
        set.searched = BESIDE;
        Ok(set)
    }

    /// How far the points of each pair slid along the opposite surface at `u`, against their places in the undeformed model.
    /// `nodes` are those of a solve with these pairs, and the set is one of [`ContactSet::beside`].
    pub fn slid(&self, u: &[f64], nodes: &[ContactNode]) -> Result<Vec<Slid>> {
        let mut out = Vec::with_capacity(self.pairs.len());
        for (k, (p, states)) in self.pairs.iter().zip(self.evaluate_all(u)?).enumerate() {
            let mut slid = Slid::default();
            let mut lost = Vec::new();
            for (e, s) in states.iter().zip(nodes.iter().filter(|s| s.pair == k)) {
                let Some(kin) = &e.kin else { continue };
                let along = self.along(kin, u);
                if s.force > 0.0 {
                    slid.length = slid.length.max(along);
                } else if s.gap.is_none() && kin.gap <= 0.0 {
                    lost.push(along);
                }
            }
            if let TargetData::Faces(faces) = &p.target {
                let edges = |f: &TargetFace| -> f64 {
                    let (x, n) = (&f.nodes, f.shape.corners());
                    let edge = |a: usize| norm(sub(self.reference[x[(a + 1) % n]], self.reference[x[a]]));
                    (0..n).map(edge).sum::<f64>() / n as f64
                };
                slid.edge = faces.iter().map(edges).sum::<f64>() / faces.len().max(1) as f64;
            }
            lost.retain(|&a| a <= SMALL_SLIDE * slid.edge);
            slid.lost = lost.len();
            slid.lost_by = lost.into_iter().fold(0.0, f64::max);
            out.push(slid);
        }
        Ok(out)
    }

    /// With [`ContactOptions::small_sliding`]: of the pairs without friction that slid more than [`FAR_SLIDE`] mean edges at
    /// `u` the one with the shortest edge, and its number.
    fn slid_far(&self, u: &[f64], nodes: &[ContactNode]) -> Result<Option<(usize, Slid)>> {
        if self.unmoved.is_none() || self.pairs.iter().all(|p| p.friction > 0.0) {
            return Ok(None);
        }
        let far =
            |(k, s): &(usize, Slid)| self.pairs[*k].friction == 0.0 && s.edge > 0.0 && s.length > FAR_SLIDE * s.edge;
        let slid = self.slid(u, nodes)?.into_iter().enumerate().filter(far);
        Ok(slid.min_by(|(_, a), (_, b)| a.edge.total_cmp(&b.edge)))
    }

    /// The length by which a point moved along the opposite surface, against its place there.
    fn along(&self, kin: &Kin, u: &[f64]) -> f64 {
        // the gradient of the gap is the normal times the share of each node; the mean normal of a mortar node is no unit one
        let square = dot(kin.normal, kin.normal);
        let mut moved = [0.0; 3];
        for (&v, g) in kin.nodes.iter().zip(kin.grad.chunks_exact(3)) {
            let share = dot([g[0], g[1], g[2]], kin.normal) / square;
            for (m, d) in moved.iter_mut().zip(self.displacement(u, v)) {
                *m += share * d;
            }
        }
        let across = dot(moved, kin.normal) / square;
        norm(std::array::from_fn(|i| moved[i] - across * kin.normal[i]))
    }

    /// The face opposite, the place on it and the gap of `at` at `u`.
    fn kin_at(
        &self,
        pair: &PairData,
        u: &[f64],
        at: At,
        grid: Option<&Grid>,
        held: Option<usize>,
        curved: bool,
    ) -> Option<Kin> {
        match (&pair.target, at) {
            (TargetData::Plane { point, normal }, At::Node(node)) => Some(Kin {
                nodes: vec![node],
                // ADR 0507 amendment 3: from differences.
                gap: dot(sub(self.reference[node], *point), *normal) + dot(self.displacement(u, node), *normal),
                normal: *normal,
                grad: normal.to_vec(),
                hess: None,
                face: None,
                index: None,
                local: [0.0; 2],
            }),
            (TargetData::Plane { point, normal }, At::Point(p)) => {
                let mut gap = 0.0;
                for (&v, &w) in p.nodes.iter().zip(&p.weights) {
                    gap += w * (dot(sub(self.reference[v], *point), *normal) + dot(self.displacement(u, v), *normal));
                }
                let (grad, _) = expand(p, normal, None);
                Some(Kin {
                    nodes: p.nodes.clone(),
                    gap,
                    normal: *normal,
                    grad,
                    hess: None,
                    face: None,
                    index: None,
                    local: [0.0; 2],
                })
            }
            (TargetData::Curved { point, axis, radius }, _) => {
                let xs = self.at_position(u, at);
                let (gap, n, h) = self::curved(xs, *point, *axis, *radius)?;
                let (nodes, grad, hess) = match at {
                    At::Node(node) => (vec![node], n.to_vec(), h),
                    At::Point(p) => {
                        let (g2, h2) = expand(p, &n, Some(&h));
                        (p.nodes.clone(), g2, h2.expect("given"))
                    }
                };
                Some(Kin {
                    nodes,
                    gap,
                    normal: n,
                    grad,
                    hess: curved.then_some(hess),
                    face: None,
                    index: None,
                    local: [0.0; 2],
                })
            }
            (TargetData::Faces(faces), _) => {
                let xs = self.at_position(u, at);
                let mut best: Option<Opposite> = None;
                // ADR 1720 D2: the face held, while the point stays on it.
                if let Some(f) = held {
                    let geo = self.face_geo(u, &faces[f]);
                    self.try_face(u, at, xs, (f, &faces[f]), &geo, HELD, &mut best);
                    if let Some(found) = best {
                        return Some(Self::opposite(at, faces, found, curved));
                    }
                }
                match grid {
                    Some(gr) => {
                        // ADR 1788: the nearest boxes first; a face that is farther than the gap found cannot win
                        let mut near: Vec<(f64, usize)> =
                            gr.candidates(xs).iter().map(|&f| (gr.geo[f].at_least(xs), f)).collect();
                        near.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
                        for (least, f) in near {
                            if best.as_ref().is_some_and(|b| least > b.gap.abs()) {
                                break;
                            }
                            let tf = &faces[f];
                            if Self::excluded(at, &tf.nodes) {
                                continue;
                            }
                            self.try_face(u, at, xs, (f, tf), &gr.geo[f], self.searched, &mut best);
                        }
                    }
                    None => {
                        for (f, tf) in faces.iter().enumerate() {
                            if Self::excluded(at, &tf.nodes) {
                                continue;
                            }
                            let geo = self.face_geo(u, tf);
                            self.try_face(u, at, xs, (f, tf), &geo, self.searched, &mut best);
                        }
                    }
                }
                best.map(|found| Self::opposite(at, faces, found, curved))
            }
        }
    }

    /// Looks up the overlaps of the undeformed state, to be put on in steps (ADR 1794 D6).
    fn measure_overlaps(&mut self) -> Result<()> {
        let all = self.evaluate_all(&vec![0.0; self.dofs.n_equations()])?;
        let of = |e: &Eval| if e.gap < 0.0 { -e.gap } else { 0.0 };
        self.overlaps = all.iter().map(|p| p.iter().map(of).collect()).collect();
        Ok(())
    }

    /// The state of every entry at `u`, without the second derivatives of the gaps.
    fn evaluate_all(&self, u: &[f64]) -> Result<Vec<Vec<Eval>>> {
        self.evaluate_faces(u).map(|(all, _)| all)
    }

    /// [`ContactSet::evaluate_all`] and the target face of every contactor point.
    fn evaluate_faces(&self, u: &[f64]) -> Result<(Vec<Vec<Eval>>, Choice)> {
        self.evaluate_each(u, false, |_, _| {})
    }

    /// [`ContactSet::evaluate_faces`] with the second derivatives, which only the exact tangent needs.
    fn evaluate_curved(&self, u: &[f64]) -> Result<(Vec<Vec<Eval>>, Choice)> {
        self.evaluate_each(u, true, |_, _| {})
    }

    /// The states, `curved` with the second derivatives. `see` gets the penalty and the state of each entry once it is made
    /// and may take from the state what is not to be kept.
    fn evaluate_each(
        &self,
        u: &[f64],
        curved: bool,
        mut see: impl FnMut(f64, &mut Eval),
    ) -> Result<(Vec<Vec<Eval>>, Choice)> {
        if u.len() != self.dofs.n_equations() {
            return Err(FemError::FieldLength {
                key: "displacement",
                expected: self.dofs.n_equations(),
                found: u.len(),
            });
        }
        let lam = self.multipliers.borrow();
        let held = self.held.borrow();
        let hold = |k: usize, i: usize| held.get(k).and_then(|h: &Vec<Option<usize>>| h[i]);
        let mut choice = Vec::with_capacity(self.pairs.len());
        let mut out = Vec::with_capacity(self.pairs.len());
        for (k, p) in self.pairs.iter().enumerate() {
            let fixed = self.unmoved.as_deref().map(|unmoved| &self.fixed(unmoved)[k]);
            let grid = if fixed.is_some() { None } else { self.grid(p, u) };
            // ADR 0551 D2: a mortar pair's points first, once each.
            let point_kin: Option<Vec<Option<Kin>>> = match (&p.mortar, &p.points) {
                _ if fixed.is_some() => None,
                (Some(_), Some(pts)) => Some(
                    pts.iter()
                        .enumerate()
                        .map(|(i, g)| self.kin(p, u, At::Point(g), grid.as_ref(), hold(k, i), curved))
                        .collect(),
                ),
                _ => None,
            };
            let mut v = Vec::with_capacity(p.nodes.len());
            for (i, &node) in p.nodes.iter().enumerate() {
                let kin = match (&p.mortar, &point_kin) {
                    _ if fixed.is_some() => {
                        let kin = fixed.and_then(|f| f.kins[i].clone());
                        kin.map(|kin| self.moved(kin, u))
                    }
                    (Some(mc), Some(pk)) => mortar_kin(pk, &mc[i]),
                    _ => {
                        let at = match &p.points {
                            Some(pts) => At::Point(&pts[i]),
                            None => At::Node(node),
                        };
                        self.kin(p, u, at, grid.as_ref(), hold(k, i), curved)
                    }
                };
                let (gap, force, active) = match &kin {
                    None => (f64::INFINITY, 0.0, false),
                    Some(kn) => {
                        let mut g = kn.gap + p.offsets[i];
                        if self.left_out > 0.0 {
                            g += self.left_out * self.overlaps[k][i];
                        }
                        let trial = lam[k][i] - p.eps[i] * g;
                        if !trial.is_finite() {
                            return Err(FemError::InvalidValue {
                                key: "contact",
                                reason: format!("pair {k}, node {node}: the gap {g:e} is not finite"),
                            });
                        }
                        (g, trial.max(0.0), trial >= 0.0)
                    }
                };
                let slide = self.slide(k, i, u, active, force);
                let mut entry = Eval {
                    kin,
                    gap,
                    force,
                    active,
                    slide,
                };
                see(p.eps[i], &mut entry);
                v.push(entry);
            }
            let face = |kn: &Option<Kin>| kn.as_ref().and_then(|kn| kn.index);
            choice.push(match (&point_kin, fixed) {
                (_, Some(f)) => f.faces.clone(),
                (Some(pk), None) => pk.iter().map(face).collect(),
                (None, None) => v.iter().map(|e| face(&e.kin)).collect(),
            });
            out.push(v);
        }
        Ok((out, choice))
    }

    /// Notes which contactor points have another face, opened or closed since the last evaluation of the solve.
    fn changed(&self, all: &[Vec<Eval>], choice: &Choice) {
        use watch::{Change, Changed};
        let closed: Vec<bool> = all.iter().flatten().map(|e| e.active).collect();
        let mut h = self.history.borrow_mut();
        let mut changes = Vec::new();
        if let Some((faces, before)) = &h.last {
            let mut entry = 0;
            for (pair, p) in self.pairs.iter().enumerate() {
                let point = |i: usize| match &p.points {
                    Some(points) => {
                        let g = &points[i];
                        let mut x = [0.0; 3];
                        for (&v, w) in g.nodes.iter().zip(&g.weights) {
                            for k in 0..3 {
                                x[k] += w * self.reference[v][k];
                            }
                        }
                        (x, g.nodes.clone())
                    }
                    None => (self.reference[p.nodes[i]], vec![p.nodes[i]]),
                };
                for i in (0..choice[pair].len()).filter(|&i| choice[pair][i] != faces[pair][i]) {
                    let ((place, nodes), what) = (point(i), Changed::Face);
                    changes.push(Change {
                        pair,
                        place,
                        nodes,
                        what,
                    });
                }
                for i in (0..p.nodes.len()).filter(|&i| closed[entry + i] != before[entry + i]) {
                    let what = if closed[entry + i] {
                        Changed::Closed
                    } else {
                        Changed::Opened
                    };
                    // the entries of a mortar pair are nodes
                    let (place, nodes) = match &p.mortar {
                        Some(_) => (self.reference[p.nodes[i]], vec![p.nodes[i]]),
                        None => point(i),
                    };
                    changes.push(Change {
                        pair,
                        place,
                        nodes,
                        what,
                    });
                }
                entry += p.nodes.len();
            }
        }
        h.changes = changes;
        h.last = Some((choice.clone(), closed));
    }

    /// ADR 1720: holds the faces of `choice` from here on when this solve had them before and left them, and goes on with the
    /// faces of the points that left the one held. A solve that ends its steps at the lowest energy holds them too once
    /// [`FACES_ALONE`] iterations in a row changed faces and closed and opened nothing (F-1681, ADR 1765).
    fn hold(&self, choice: Choice) {
        let alone = self.faces_alone(&choice);
        let mut held = self.held.borrow_mut();
        if held.is_empty() && !alone {
            let mut hash = std::collections::hash_map::DefaultHasher::new();
            choice.hash(&mut hash);
            let now = hash.finish();
            let faces = &mut self.history.borrow_mut().faces;
            let back = faces.last().is_some_and(|&last| last != now) && faces.contains(&now);
            faces.push(now);
            if !back {
                return;
            }
        }
        *held = choice;
    }

    /// Whether a solve that ends each step at the lowest energy changed nothing but faces in the last [`FACES_ALONE`]
    /// iterations, the one that ends with `choice` too (F-1681, ADR 1765).
    fn faces_alone(&self, choice: &Choice) -> bool {
        let h = self.history.borrow();
        if !self.damped() || h.faces.len() < FACES_ALONE {
            return false;
        }
        let mut hash = std::collections::hash_map::DefaultHasher::new();
        choice.hash(&mut hash);
        let faces = h.faces[h.faces.len() - FACES_ALONE..].iter();
        let faces: Vec<u64> = faces.copied().chain([hash.finish()]).collect();
        let sets = &h.sets[h.sets.len().saturating_sub(FACES_ALONE + 1)..];
        faces.windows(2).all(|w| w[0] != w[1]) && sets.windows(2).all(|w| w[0] == w[1])
    }

    /// F-1678 (ADR 1762): with friction no step goes beyond the lowest point of the energy, so a solve does not go round over
    /// the border of two target faces, which [`ContactSet::hold`] would see: it stands still there. Where a point has another
    /// face at `past`, just beyond `u`, this holds the faces at `u` and says so. With `symmetric_points` alone, so that no
    /// other result changes.
    fn hold_at_border(&self, u: &[f64], past: &[f64]) -> Result<bool> {
        if !self.symmetric_points && !self.damped() {
            return Ok(false);
        }
        let ((_, here), (_, beyond)) = (self.evaluate_faces(u)?, self.evaluate_faces(past)?);
        let border = here != beyond;
        if border {
            // a point beside the target gets the face that it is about to come over: it would else go into the body unseen
            let both = here.into_iter().zip(beyond);
            *self.held.borrow_mut() = both
                .map(|(h, b)| h.into_iter().zip(b).map(|(h, b)| h.or(b)).collect())
                .collect();
        }
        Ok(border)
    }

    /// [`NewtonSolve::other_faces`] at `u`.
    fn other_faces(&self, u: &[f64]) -> Result<Option<(usize, f64)>> {
        if self.held.borrow().is_empty() || (self.friction.is_some() && !self.symmetric_points) {
            return Ok(None);
        }
        let (all, here) = self.evaluate_faces(u)?;
        let held = self.held.take();
        let free = self.evaluate_faces(u);
        *self.held.borrow_mut() = held;
        let (nearest, there) = free?;
        let mut found = (0, 0.0f64);
        for ((a, b), (f, g)) in all.iter().zip(&nearest).zip(here.iter().zip(&there)) {
            // a mortar pair has its own points, whose faces have no one state each
            for i in 0..a.len().min(f.len()) {
                if f[i] != g[i] && (a[i].active || b[i].active) {
                    found.0 += 1;
                    let gap = |e: &Eval| if e.gap.is_finite() { e.gap } else { 0.0 };
                    found.1 = found.1.max((gap(&a[i]) - gap(&b[i])).abs());
                }
            }
        }
        Ok(Some(found))
    }

    /// The force that a gap of the size of the faces it is measured over would give at point `i` of `p`: `eps` times this is
    /// what rounding does to the force of the point.
    fn gap_force(&self, p: &PairData, i: usize, kin: &Kin) -> f64 {
        let from = self.reference[kin.nodes[0]];
        let size = kin.nodes.iter().map(|&v| norm(sub(self.reference[v], from)));
        p.eps[i] * size.fold(0.0, f64::max)
    }

    /// The forces of [`ContactSet::gap_force`] of the active points at `u` on every unknown, without sign.
    fn gap_rounding(&self, u: &[f64]) -> Result<Vec<f64>> {
        let mut out = vec![0.0; u.len()];
        for (p, states) in self.pairs.iter().zip(self.evaluate_all(u)?) {
            for (i, e) in states.iter().enumerate().filter(|(_, e)| e.active) {
                let Some(kin) = &e.kin else { continue };
                let force = self.gap_force(p, i, kin);
                for (a, g) in kin.grad.iter().enumerate() {
                    let first = self.dofs.equation(kin.nodes[a / 3], 0).expect("checked node");
                    out[first + a % 3] += force * g.abs();
                }
            }
        }
        Ok(out)
    }

    /// The contactor nodes at the displacement `u` with the current multipliers (nothing is recorded).
    pub fn evaluate(&self, u: &[f64]) -> Result<Vec<ContactNode>> {
        let all = self.evaluate_all(u)?;
        let mut out = Vec::new();
        for (k, (p, ev)) in self.pairs.iter().zip(&all).enumerate() {
            for (i, e) in ev.iter().enumerate() {
                let force = if e.active { e.force } else { 0.0 };
                out.push(ContactNode {
                    pair: k,
                    node: p.nodes[i],
                    point: match (&p.mortar, &p.points) {
                        (None, Some(pts)) => Some((pts[i].face, pts[i].local)),
                        _ => None,
                    },
                    area: p.areas[i],
                    gap: e.kin.as_ref().map(|_| e.gap),
                    force,
                    pressure: force / p.areas[i],
                    active: e.active,
                    face: e.kin.as_ref().and_then(|kn| kn.face),
                    local: e.kin.as_ref().map_or([0.0; 2], |kn| kn.local),
                    normal: e.kin.as_ref().map_or([0.0; 3], |kn| kn.normal),
                });
            }
        }
        Ok(out)
    }

    /// A test hook of ADR 0540 (NS): at `u`, the target faces visited by the search summed over the contactor points of the
    /// pairs with a deformable target, the number of those points, and the sum over them of the target's face count.
    #[doc(hidden)]
    pub fn visited_faces(&self, u: &[f64]) -> Result<(usize, usize, usize)> {
        if u.len() != self.dofs.n_equations() {
            return Err(FemError::FieldLength {
                key: "displacement",
                expected: self.dofs.n_equations(),
                found: u.len(),
            });
        }
        let (mut visited, mut points, mut faces) = (0, 0, 0);
        for p in &self.pairs {
            let TargetData::Faces(f) = &p.target else {
                continue;
            };
            let grid = self.grid(p, u);
            if let (Some(_), Some(pts)) = (&p.mortar, &p.points) {
                // ADR 0551 D4: a mortar pair's points.
                for g in pts {
                    points += 1;
                    faces += f.len();
                    visited += match &grid {
                        Some(gr) => gr.candidates(self.at_position(u, At::Point(g))).len(),
                        None => f.len(),
                    };
                }
                continue;
            }
            for (i, &node) in p.nodes.iter().enumerate() {
                let at = match &p.points {
                    Some(pts) => At::Point(&pts[i]),
                    None => At::Node(node),
                };
                points += 1;
                faces += f.len();
                visited += match &grid {
                    Some(g) => g.candidates(self.at_position(u, at)).len(),
                    None => f.len(),
                };
            }
        }
        Ok((visited, points, faces))
    }

    /// A test hook of ADR 0570 (FC): the calls of the fallback tangent since the last [`ContactSet::begin`].
    #[doc(hidden)]
    pub fn fallbacks(&self) -> usize {
        self.history.borrow().fallbacks
    }

    /// A test hook of ADR 0551 (NT-m): the triplets of the contact matrix without its curvature part (`eps G G^T`, ADR 0507
    /// amendment 2) at `u` with the current multipliers; nothing is recorded.
    #[doc(hidden)]
    pub fn convex_tangent(&self, u: &[f64]) -> Result<Vec<(usize, usize, f64)>> {
        let all = self.evaluate_all(u)?;
        let mut f = vec![0.0; u.len()];
        let mut t = Vec::new();
        self.force_and_tangent(&all, &mut f, Some(&mut t), false, false);
        Ok(t)
    }

    /// The force and the triplets of the state `all` without recording the active set; without `curvature` the matrix is
    /// `eps G G^T` only (ADR 0507 amendment 2), and with `pattern` as well its entries are pushed wherever the exact matrix
    /// has one (ADR 0570 D3: the same pattern).
    fn force_and_tangent(
        &self,
        all: &[Vec<Eval>],
        force: &mut [f64],
        tangent: Option<&mut Vec<(usize, usize, f64)>>,
        curvature: bool,
        pattern: bool,
    ) {
        let mut trip = tangent;
        self.friction_force(all, force, trip.as_deref_mut());
        for (p, ev) in self.pairs.iter().zip(all) {
            let mut sum = covered::Sum::begin(p, trip.as_ref().map_or(0, |t| t.len()));
            for (i, e) in ev.iter().enumerate() {
                if !e.active {
                    continue;
                }
                let kn = e.kin.as_ref().expect("active has kinematics");
                let eqs: Vec<usize> = kn
                    .nodes
                    .iter()
                    .flat_map(|&v| {
                        let e0 = self.dofs.equation(v, 0).expect("checked node");
                        [e0, e0 + 1, e0 + 2]
                    })
                    .collect();
                let m = eqs.len();
                for (r, &er) in eqs.iter().enumerate() {
                    force[er] -= e.force * kn.grad[r];
                }
                if let Some(t) = trip.as_deref_mut() {
                    sum.step(t);
                    let eps = p.eps[i];
                    for r in 0..m {
                        for s in 0..m {
                            let mut v = eps * kn.grad[r] * kn.grad[s];
                            if let (true, Some(h)) = (curvature, &kn.hess) {
                                v -= e.force * h[m * r + s];
                            }
                            let exact_entry =
                                pattern && kn.hess.as_ref().is_some_and(|h| v - e.force * h[m * r + s] != 0.0);
                            if v != 0.0 || exact_entry {
                                t.push((eqs[r], eqs[s], v));
                            }
                        }
                    }
                }
            }
            if let Some(t) = trip.as_deref_mut() {
                sum.end(t);
            }
        }
    }

    /// The tangent without its curvature part and, for each open point with a face opposite, [`LOOSE`] of the stiffness that
    /// it has when closed (F-1681, ADR 1765): a body that touches nothing gets a long step, which the search then cuts back.
    fn loose_tangent(&self, all: &[Vec<Eval>]) -> Vec<(usize, usize, f64)> {
        let mut t = Vec::new();
        self.force_and_tangent(all, &mut vec![0.0; self.dofs.n_equations()], Some(&mut t), false, false);
        for (p, ev) in self.pairs.iter().zip(all) {
            let mut sum = covered::Sum::begin(p, t.len());
            for (i, e) in ev.iter().enumerate().filter(|(_, e)| !e.active) {
                let Some(kn) = &e.kin else { continue };
                let eqs: Vec<usize> = kn
                    .nodes
                    .iter()
                    .flat_map(|&v| {
                        let e0 = self.dofs.equation(v, 0).expect("checked node");
                        [e0, e0 + 1, e0 + 2]
                    })
                    .collect();
                for (&row, a) in eqs.iter().zip(&kn.grad) {
                    for (&column, b) in eqs.iter().zip(&kn.grad) {
                        t.push((row, column, LOOSE * p.eps[i] * a * b));
                    }
                }
                sum.step(&mut t);
            }
            sum.end(&mut t);
        }
        t
    }

    /// Records the active set of an evaluation and returns the cycle error when the events exceed the count (D6).
    fn record(&self, all: &[Vec<Eval>]) -> Result<()> {
        self.note_sliding(all);
        let flags: Vec<bool> = all.iter().flat_map(|v| v.iter().map(|e| e.active)).collect();
        if self.damped() {
            self.history.borrow_mut().sets.push(flags);
            return Ok(());
        }
        let mut h = self.history.borrow_mut();
        let k = h.sets.len();
        if k >= 1 && h.sets[k - 1] != flags && h.sets[..k - 1].contains(&flags) {
            h.events += 1;
            if h.events > self.max_cycles {
                let prev = h.sets[k - 1].clone();
                let switched: Vec<bool> = flags.iter().zip(&prev).map(|(a, b)| a != b).collect();
                let nodes = self.flag_nodes(&switched);
                let shown = nodes.len().min(watch::SHOWN);
                let more = match nodes.len() - shown {
                    0 => String::new(),
                    n => format!(" and {n} others"),
                };
                let err = FemError::Solver {
                    solver: SOLVER_NAME,
                    reason: format!(
                        "{}: the active set cycled {} times in one Newton solve (more than {}) at Newton iteration {k}; \
                         nodes switching: {:?}{more}{}{}",
                        h.label,
                        h.events,
                        self.max_cycles,
                        &nodes[..shown],
                        self.pressed(all, Some(&switched)),
                        watch::ADVICE
                    ),
                };
                h.failure = Some(err.clone());
                h.sets.push(flags);
                return Err(err);
            }
        }
        h.sets.push(flags);
        Ok(())
    }

    /// For a message, by pair (F-1681, ADR 1765): how many points open and close in turn, with `switched`, and the point with
    /// the largest pressure.
    fn pressed(&self, all: &[Vec<Eval>], switched: Option<&[bool]>) -> String {
        let mut out = String::new();
        let mut first = 0;
        for (k, (p, evals)) in self.pairs.iter().zip(all).enumerate() {
            let turning = switched.map(|s| s[first..first + evals.len()].iter().filter(|&&b| b).count());
            first += evals.len();
            let mut said = Vec::new();
            if let Some(n) = turning {
                said.push(format!("{n} of {} points open and close in turn", evals.len()));
            }
            let pressure = |i: usize| evals[i].force / p.areas[i];
            let most = (0..evals.len())
                .filter(|&i| evals[i].force > 0.0)
                .max_by(|&a, &b| pressure(a).total_cmp(&pressure(b)));
            if let Some(i) = most {
                let x = self.place(p, i);
                said.push(format!(
                    "largest pressure {:.2e} Pa with an overlap of {:.1e} m, at ({:.6}, {:.6}, {:.6}) m",
                    pressure(i),
                    (-evals[i].gap).max(0.0),
                    x[0],
                    x[1],
                    x[2]
                ));
            }
            if !said.is_empty() {
                out += &format!("; pair {k}: {}", said.join(", "));
            }
        }
        out
    }

    /// The place of entry `i` of a pair in the undeformed model: a node, or a Gauss point of a face.
    fn place(&self, p: &PairData, i: usize) -> Vec3 {
        match (&p.points, &p.mortar) {
            (Some(points), None) => {
                let mut x = [0.0; 3];
                for (&v, w) in points[i].nodes.iter().zip(&points[i].weights) {
                    for (a, b) in x.iter_mut().zip(self.reference[v]) {
                        *a += w * b;
                    }
                }
                x
            }
            _ => self.reference[p.nodes[i]],
        }
    }

    /// Whether this solve ends each step at the lowest energy (F-1681, ADR 1765). It begins with more circles than are
    /// allowed, which no other solve has at any iterate, so a saved state says it too.
    fn damped(&self) -> bool {
        self.history.borrow().events > self.max_cycles
    }

    /// The solve that has begun ends each step at the lowest energy; see [`ContactSet::damped`].
    fn search_each_step(&self) {
        self.history.borrow_mut().events = self.max_cycles + 1;
    }

    /// Sets the multipliers to the forces of the state `all` (the Uzawa update, D2).
    fn update(&self, all: &[Vec<Eval>]) {
        let mut m = self.multipliers.borrow_mut();
        for (k, ev) in all.iter().enumerate() {
            for (i, e) in ev.iter().enumerate() {
                m[k][i] = if e.active { e.force } else { 0.0 };
            }
        }
        self.update_friction(all);
    }
}

impl Contribution for ContactSet {
    fn name(&self) -> &str {
        SOLVER_NAME
    }
    fn add(
        &self,
        u: &[f64],
        _load_factor: f64,
        force: &mut [f64],
        tangent: &mut Vec<(usize, usize, f64)>,
    ) -> Result<()> {
        let (all, choice) = self.evaluate_curved(u)?;
        self.record(&all)?;
        self.changed(&all, &choice);
        self.follow(&all);
        self.hold(choice);
        self.force_and_tangent(&all, force, Some(tangent), true, false);
        Ok(())
    }
    fn has_fallback_tangent(&self) -> bool {
        self.fallback
    }
    /// ADR 0570 D3: `eps G G^T` at `u` on the index set of the exact triplets; nothing recorded but the count.
    fn add_fallback_tangent(&self, u: &[f64], _load_factor: f64, tangent: &mut Vec<(usize, usize, f64)>) -> Result<()> {
        let (all, _) = self.evaluate_curved(u)?;
        let mut scratch = vec![0.0; u.len()];
        self.force_and_tangent(&all, &mut scratch, Some(tangent), false, true);
        self.history.borrow_mut().fallbacks += 1;
        Ok(())
    }
    /// ADR 0607 D2: the force of `add` at `u`, nothing recorded (no active set, no cycle event).
    fn add_trial_force(&self, u: &[f64], _load_factor: f64, force: &mut [f64]) -> Result<()> {
        let all = self.evaluate_all(u)?;
        self.force_and_tangent(&all, force, None, true, false);
        Ok(())
    }
}

fn norm2(v: impl Iterator<Item = f64>) -> f64 {
    v.map(|x| x * x).sum::<f64>().sqrt()
}

struct Solved {
    reference: f64,
    rounding: Option<f64>,
    convex: usize,
    step_lengths: Vec<f64>,
    u: Vec<f64>,
    residuals: Vec<f64>,
    energies: Vec<f64>,
    states: Option<Vec<ElementState>>,
    internal: Vec<f64>,
    /// Ended at the share of [`ContactOptions::loose_passes`].
    early: bool,
}

/// What rounding can leave of the residual at `u`: `eps |(|K| |u|)|` as the free unknowns see it, `K` the stiffness `k` with
/// the entries `more` (the bound of ADR 0604 D1), and `gaps` what the gaps add to it ([`ContactSet::gap_rounding`]). With
/// `ties` the rows go to the independent unknowns with `|T|`.
fn rounding_bound(
    k: &CsrMatrix,
    more: [&[(usize, usize, f64)]; 2],
    gaps: &[f64],
    u: &[f64],
    free: &[usize],
    ties: Option<&Transformation>,
) -> f64 {
    let mut rows: Vec<f64> = (0..k.n)
        .map(|i| {
            let row = k.row_ptr[i]..k.row_ptr[i + 1];
            row.map(|p| (k.val[p] * u[k.col[p]]).abs()).sum()
        })
        .collect();
    for &(i, j, v) in more.into_iter().flatten() {
        rows[i] += (v * u[j]).abs();
    }
    rows.iter_mut().zip(gaps).for_each(|(r, g)| *r += g);
    let size = match ties {
        None => norm2(free.iter().map(|&i| rows[i])),
        Some(tr) => {
            let t = tr.t();
            let mut seen = vec![0.0; tr.independent().len()];
            for (i, r) in rows.iter().enumerate() {
                for p in t.row_ptr[i]..t.row_ptr[i + 1] {
                    seen[t.col[p]] += t.val[p].abs() * r;
                }
            }
            norm2(seen.into_iter())
        }
    };
    f64::EPSILON * size
}

/// The factor of the linear body's reduced tangent (ADR 0533 D2).
enum Factored {
    Sparse(SparseLdlt),
    Supernodal(SupernodalLdlt),
    /// The unsymmetric tangent of [`ContactOptions::coupled_friction`] (F-1615).
    Envelope(EnvelopeLu),
}

impl Factored {
    fn solve(&self, b: &[f64]) -> Vec<f64> {
        match self {
            Factored::Sparse(l) => l.solve(b),
            Factored::Supernodal(l) => l.solve(b),
            Factored::Envelope(l) => l.solve(b),
        }
    }
}

/// The last factor with its matrix, and the analysis of the last pattern (ADR 1720 D5).
#[derive(Default)]
struct FactorCache {
    last: Option<(CsrMatrix, Factored)>,
    analysis: Option<SupernodalAnalysis>,
    /// The bodies condensed to their contact nodes (ADR 1724).
    condensed: Option<condense::Condensed>,
}

/// Factors `a` into `cache` by `factor` unless the cached matrix has the same bits.
fn factor_cached(
    a: &CsrMatrix,
    factor: DirectFactor,
    cache: &mut FactorCache,
) -> std::result::Result<(), SkylineError> {
    let same = cache.last.as_ref().is_some_and(|(c, _)| {
        c.row_ptr == a.row_ptr && c.col == a.col && c.val.iter().zip(&a.val).all(|(x, y)| x.to_bits() == y.to_bits())
    });
    if !same {
        // F-1680 (ADR 1764): never two factors at a time
        cache.last = None;
        condense::count(|w| w.sparse_factors += 1);
        let l = if factor == DirectFactor::Envelope {
            Factored::Envelope(EnvelopeLu::factor(a)?)
        } else if factor == DirectFactor::SupernodalNestedDissection {
            // ADR 1720 D5: the order and the symbolic phase are those of the last pattern while it stays.
            if !cache.analysis.as_ref().is_some_and(|s| s.matches(a)) {
                cache.analysis = Some(SupernodalAnalysis::nested_dissection(a)?);
            }
            Factored::Supernodal(SupernodalLdlt::factor_analysed(
                a,
                cache.analysis.as_ref().expect("made above"),
            )?)
        } else {
            Factored::Sparse(SparseLdlt::factor(a)?)
        };
        cache.last = Some((a.clone(), l));
    }
    Ok(())
}

/// Newton for the linear body (ADR 0507 D3): `K u + f_c(u) + f_extra(u) = f` on the free equations, the criteria of ADR
/// 0404 D5, the reduced tangent by a sparse `L D L^T` (`factor`, ADR 0533), reused while its bits do not change. With
/// `ties` (ADR 1677) `u = T q + g` holds at `start` and the corrections are `T dq`: the tangent is `T^T K T` and the
/// residual `T^T r`.
#[allow(clippy::too_many_arguments)]
fn linear_solve(
    k: &CsrMatrix,
    f: &[f64],
    fixed: &[(usize, f64)],
    ties: Option<&Transformation>,
    start: &[f64],
    set: &ContactSet,
    extra: &[&dyn Contribution],
    metal: Option<&yielding::Metal>,
    o: &NewtonOptions,
    factor: DirectFactor,
    cache: &mut FactorCache,
    floor: f64,
    (step, augmentation): ((usize, usize), usize),
    loose: Option<f64>,
    hook: keep::Hook,
) -> Result<Solved> {
    let n = k.n;
    let mut is_fixed = vec![false; n];
    for &(eq, _) in fixed {
        is_fixed[eq] = true;
    }
    let free: Vec<usize> = (0..n).filter(|&i| !is_fixed[i]).collect();
    let zero: Vec<(usize, f64)> = fixed.iter().map(|&(eq, _)| (eq, 0.0)).collect();
    let fail = |reason: String| FemError::Solver {
        solver: SOLVER_NAME,
        reason,
    };
    let mut u = start.to_vec();
    let (mut residuals, mut energies) = (Vec::new(), Vec::new());
    let (mut e_first, mut e_last) = (0.0, 0.0);
    let mut convex = 0;
    // What rounding may leave of the residual, once it is known.
    let mut left = 0.0;
    let mut step_lengths = Vec::new();
    let mut turns = watch::Turns::default();
    if let Some(s) = hook.from {
        // ADR 1743 D1: at the top of the iteration in which the state was taken
        set.carry(&s.set);
        let mut h = set.history.borrow_mut();
        (h.sets, h.events, h.faces, h.last) = (s.sets, s.events, s.faces, s.last);
        (u, residuals, energies, convex) = (s.u, s.residuals, s.energies, s.convex);
        step_lengths = s.step_lengths;
        [e_first, e_last, left] = s.numbers;
        if residuals.len() > o.max_iterations {
            return Err(fail(format!(
                "the checkpoint is at Newton iteration {}, beyond the {} iterations allowed",
                residuals.len(),
                o.max_iterations
            )));
        }
    }
    for it in residuals.len()..=o.max_iterations {
        if let Some(say) = hook.say {
            let h = set.history.borrow();
            say(keep::InNewton {
                set: set.carried(),
                u: u.clone(),
                residuals: residuals.clone(),
                energies: energies.clone(),
                numbers: [e_first, e_last, left],
                convex,
                step_lengths: step_lengths.clone(),
                sets: h.sets.clone(),
                events: h.events,
                faces: h.faces.clone(),
                last: h.last.clone(),
            });
        }
        rcfd_core::cancel::point();
        let mut fint = vec![0.0; n];
        k.matvec(&u, &mut fint);
        // ADR 1794 D1: the stiffness with the change of its cells that yield
        let mut yielded = None;
        if let Some(m) = metal {
            let mut k = k.clone();
            m.add(&u, &mut fint, Some(&mut k))?;
            yielded = Some(k);
        }
        let internal = fint.clone();
        let elastic_norm = norm2(internal.iter().copied());
        let mut trip = Vec::new();
        let mut trip_x = Vec::new();
        let mut fc = vec![0.0; n];
        set.add(&u, 1.0, &mut fc, &mut trip)?;
        let contact_norm = norm2(fc.iter().copied());
        for (a, b) in fint.iter_mut().zip(&fc) {
            *a += b;
        }
        for c in extra {
            let mut fx = vec![0.0; n];
            c.add(&u, 1.0, &mut fx, &mut trip_x)
                .map_err(|e| fail(format!("contribution '{}': {e}", c.name())))?;
            for (a, b) in fint.iter_mut().zip(&fx) {
                *a += b;
            }
        }
        let rfull: Vec<f64> = f.iter().zip(&fint).map(|(a, b)| a - b).collect();
        // What the free unknowns see of a force: with ties the independent ones, and the ties' share of the others.
        let seen = |v: &[f64]| match ties {
            None => norm2(free.iter().map(|&i| v[i])),
            Some(tr) => norm2(tr.transpose_times(v).into_iter()),
        };
        let rn = seen(&rfull);
        // ADR 0507 amendment 2: the reference is at least the largest of the run's earlier converged solves.
        // ADR 0507 amendment 3: and at least |K u| and |f_c| over every equation (the pattern of ADR 0479 D2).
        let reference = seen(f)
            .max(norm2(fint.iter().copied()))
            .max(elastic_norm)
            .max(contact_norm)
            .max(floor);
        let r = if reference > 0.0 { rn / reference } else { rn };
        if !r.is_finite() {
            return Err(fail(format!("non-finite residual at Newton iteration {it}")));
        }
        residuals.push(r);
        watch::say(&watch::Iteration {
            step,
            augmentation,
            iteration: it,
            residual: r,
            changes: &set.history.borrow().changes,
            displacement: &u,
        });
        if set.friction.is_none() && extra.is_empty() && !set.damped() {
            // F-1758 (ADR 1814): only words, so that nobody stops a run that has its second try ahead
            if turns.rounds(&residuals, !set.history.borrow().changes.is_empty()) {
                watch::note(&format!(
                    "load step {} of {}, augmentation {augmentation}: for some iterations contact points have opened and \
                     closed while the residual does not fall. If that goes on, a second try with shorter steps begins after \
                     iteration {} at the latest",
                    step.0, step.1, o.max_iterations
                ));
            }
        }
        if it >= 1 && r <= o.residual_tolerance && e_last <= o.energy_tolerance * e_first {
            return Ok(Solved {
                reference,
                rounding: None,
                convex,
                step_lengths,
                u,
                residuals,
                energies,
                states: None,
                internal,
                early: false,
            });
        }
        // ADR 1677 amendment 3: a solve that starts close to its answer, as those after the first augmentation do, has a first
        // correction so small that rounding keeps the energies above its share. At the last iterate, where the solve would
        // fail, it is accepted if the last three residuals meet the tolerance and are no more than rounding, and the last
        // correction is small against the strain energy. With friction there are many such solves, so two residuals do, at
        // any iterate (ADR 1698 amendment 4).
        // With metal that yields every iteration factors the whole matrix, so three do at any iterate (F-1758, ADR 1814 D5).
        let last_chance = it == o.max_iterations || metal.is_some();
        if (last_chance && it >= 3) || (set.friction.is_some() && it >= 1) {
            let gaps = if set.friction.is_some() {
                set.gap_rounding(&u)?
            } else {
                Vec::new()
            };
            let mut bound = rounding_bound(k, [&trip, &trip_x], &gaps, &u, &free, ties);
            let strain: f64 = u.iter().zip(&internal).map(|(a, b)| a * b).sum();
            let last = if set.friction.is_some() { it - 1 } else { it - 2 };
            let settled = |most: f64, bound: f64| {
                let tail = residuals[last..].iter().map(|r| (*r, r * reference));
                watch::at_rounding(tail, most, bound) && e_last <= o.energy_tolerance * strain
            };
            // A thin body that moves far, or a contact with almost no load, has more rounding than the tolerance allows: a
            // residual that falls no more will do up to `ROUNDED`.
            let more = if residuals[it] > 0.1 * residuals[it - 1] {
                o.residual_tolerance.max(friction::ROUNDED)
            } else {
                o.residual_tolerance
            };
            let ended = if set.friction.is_some() {
                settled(more, bound)
            } else {
                // ADR 1734: the rule of ADR 1677 first, then the rounding of the gaps too.
                settled(o.residual_tolerance, bound) || {
                    bound = rounding_bound(k, [&trip, &trip_x], &set.gap_rounding(&u)?, &u, &free, ties);
                    settled(more, bound)
                }
            };
            left = bound / reference;
            if ended {
                return Ok(Solved {
                    reference,
                    rounding: Some(left),
                    convex,
                    step_lengths,
                    u,
                    residuals,
                    energies,
                    states: None,
                    internal,
                    early: false,
                });
            }
        }
        if let Some(share) = loose.filter(|_| it >= 1) {
            // ADR 1836 D2
            if r <= share * residuals[0] && set.history.borrow().changes.is_empty() {
                return Ok(Solved {
                    reference,
                    rounding: None,
                    convex,
                    step_lengths,
                    u,
                    residuals,
                    energies,
                    states: None,
                    internal,
                    early: true,
                });
            }
        }
        if it == o.max_iterations {
            let ratio = if e_first > 0.0 { e_last / e_first } else { e_last };
            let mut missed = Vec::new();
            if r > o.residual_tolerance {
                missed.push(format!("the residual is above its limit of {:e}", o.residual_tolerance));
            }
            if e_last > o.energy_tolerance * e_first {
                missed.push(format!(
                    "the energy ratio is above its limit of {:e}",
                    o.energy_tolerance
                ));
            }
            if left > 0.0 {
                missed.push(format!("rounding may leave a residual of {left:.1e}"));
            }
            if r > o.residual_tolerance && r <= left {
                missed.push("a smaller contact penalty leaves less".to_string());
            }
            // where rounding alone is left, neither the surfaces nor the load steps are to blame
            let (pressed, advice) = if r > left {
                (set.pressed(&set.evaluate_all(&u)?, None), watch::ADVICE)
            } else {
                Default::default()
            };
            return Err(fail(format!(
                "not converged in {} iterations (relative residual {r:e}, energy ratio {ratio:e}): {}{}{pressed}{advice}",
                o.max_iterations,
                missed.join(", "),
                watch::told(&set.history.borrow().changes)
            )));
        }
        let build = |contact: &[(usize, usize, f64)]| {
            let mut kt = yielded.as_ref().unwrap_or(k).clone();
            add_triplets(&mut kt, contact);
            add_triplets(&mut kt, &trip_x);
            match ties {
                None => reduce(&kt, &rfull, &zero).map(|s| (s.matrix, s.rhs)),
                Some(tr) => Ok((tr.reduce(&kt, &rfull)?.0, tr.transpose_times(&rfull))),
            }
        };
        let begun = std::time::Instant::now();
        let mut flat = false;
        let (rhs, mut du) = match &mut cache.condensed {
            // ADR 1724 D2: the same system, solved at the contact nodes first.
            Some(bodies) => {
                let rhs: Vec<f64> = match ties {
                    None => free.iter().map(|&i| rfull[i]).collect(),
                    Some(tr) => tr.transpose_times(&rfull),
                };
                let du = match bodies.solve(&trip, &rhs) {
                    Err(SkylineError::Pivot { .. }) => {
                        let all = set.evaluate_all(&u)?;
                        let mut tc = Vec::new();
                        set.force_and_tangent(&all, &mut vec![0.0; n], Some(&mut tc), false, false);
                        convex += 1;
                        match bodies.solve(&tc, &rhs) {
                            Err(SkylineError::Pivot { .. }) if set.damped() => {
                                flat = true;
                                bodies.solve(&set.loose_tangent(&all), &rhs)
                            }
                            other => other,
                        }
                    }
                    other => other,
                };
                let du = du.map_err(|e| {
                    fail(format!(
                        "tangent factorisation at Newton iteration {it} (condensed bodies): {e}"
                    ))
                })?;
                (rhs, du)
            }
            None => {
                let (matrix, rhs) = build(&trip)?;
                let du = if rhs.is_empty() {
                    Vec::new()
                } else {
                    match factor_cached(&matrix, factor, cache) {
                        Ok(()) => {}
                        Err(SkylineError::Pivot { .. }) => {
                            // ADR 0507 amendment 2: the exact tangent is indefinite; this iteration takes eps G G^T.
                            let all = set.evaluate_all(&u)?;
                            let mut scratch = vec![0.0; n];
                            let mut tc = Vec::new();
                            set.force_and_tangent(&all, &mut scratch, Some(&mut tc), false, false);
                            let (convex_matrix, _) = build(&tc)?;
                            let factored = match factor_cached(&convex_matrix, factor, cache) {
                                Err(SkylineError::Pivot { .. }) if set.damped() => {
                                    flat = true;
                                    factor_cached(&build(&set.loose_tangent(&all))?.0, factor, cache)
                                }
                                other => other,
                            };
                            factored.map_err(|e| {
                                fail(format!(
                                    "tangent factorisation at Newton iteration {it} (without the curvature part): {e}"
                                ))
                            })?;
                            convex += 1;
                        }
                        Err(e) => return Err(fail(format!("tangent factorisation at Newton iteration {it}: {e}"))),
                    }
                    cache.last.as_ref().expect("factored").1.solve(&rhs)
                };
                (rhs, du)
            }
        };
        condense::count(|w| {
            w.solves += 1;
            w.seconds += begun.elapsed().as_secs_f64();
        });
        if du.iter().any(|v| !v.is_finite()) {
            return Err(fail(format!("non-finite correction at Newton iteration {it}")));
        }
        let e = du.iter().zip(&rhs).map(|(a, b)| a * b).sum::<f64>().abs();
        if it == 0 {
            e_first = e;
        }
        e_last = e;
        energies.push(e);
        if (set.friction.is_some() || set.damped()) && r > o.residual_tolerance {
            let mut step = vec![0.0; n];
            match ties {
                None => free.iter().zip(&du).for_each(|(&q, d)| step[q] = *d),
                Some(tr) => tr.t().matvec(&du, &mut step),
            }
            let residual = |s: f64| -> Result<Vec<f64>> {
                let x: Vec<f64> = u.iter().zip(&step).map(|(a, d)| a + s * d).collect();
                let mut inner = vec![0.0; n];
                k.matvec(&x, &mut inner);
                if let Some(m) = metal {
                    m.add(&x, &mut inner, None)?;
                }
                set.add_trial_force(&x, 1.0, &mut inner)?;
                for c in extra {
                    let mut fx = vec![0.0; n];
                    c.add(&x, 1.0, &mut fx, &mut Vec::new())?;
                    inner.iter_mut().zip(&fx).for_each(|(a, b)| *a += b);
                }
                Ok(f.iter().zip(&inner).map(|(a, b)| a - b).collect())
            };
            let share = if set.searches() || set.damped() {
                // F-1615: the energy of the state is convex while the bound of friction is held; no step beyond its lowest point.
                let along = |v: &[f64]| v.iter().zip(&step).map(|(a, b)| a * b).sum::<f64>();
                let reach = if flat {
                    friction::first_rise(LOOSE, |s| Ok(along(&residual(s)?)))?
                } else {
                    1.0
                };
                let search = || Ok(reach * friction::step_share(along(&rfull), |s| Ok(along(&residual(reach * s)?)))?);
                let share = search()?;
                let past = || {
                    u.iter()
                        .zip(&step)
                        .map(|(a, d)| a + friction::STANDS * reach * d)
                        .collect::<Vec<f64>>()
                };
                if share < friction::STANDS * reach && set.hold_at_border(&u, &past())? {
                    search()?
                } else {
                    share
                }
            } else {
                // The full tangent has no energy: the residual must fall.
                friction::falling_share(rn, |s| Ok(seen(&residual(s)?)))?
            };
            du.iter_mut().for_each(|d| *d *= share);
            if set.damped() {
                step_lengths.push(share);
            }
        }
        match ties {
            None => {
                for (&q, d) in free.iter().zip(&du) {
                    u[q] += d;
                }
            }
            Some(tr) => {
                let mut step = vec![0.0; n];
                tr.t().matvec(&du, &mut step);
                for (a, d) in u.iter_mut().zip(&step) {
                    *a += d;
                }
            }
        }
        if set.runs_away(&u) {
            return Err(fail(format!(
                "a displacement larger than the model at Newton iteration {it}: a body moves freely"
            )));
        }
    }
    unreachable!("the loop returns at max_iterations")
}

/// The passes of a load step that may begin with a larger residual than one before, until all others are tight (ADR 1836 D4).
const MOST_RISES: usize = 5;
const TIGHT: &str = "the load step starts again with tight ones";

/// The passes of a load step that began with no smaller residual than one before.
fn rises(solves: &[NewtonSolve]) -> usize {
    let mut least = f64::INFINITY;
    let rose = |s: &&NewtonSolve| {
        let rose = s.residuals[0] >= least;
        least = least.min(s.residuals[0]);
        rose
    };
    solves.iter().filter(rose).count()
}

/// Whether the next pass is tight, by the passes that the load step has made (ADR 1836 D5): more of them than updates after a
/// loose one that could have ended the step, and after a start anew.
fn tight(augmentation: usize, solves: &[NewtonSolve]) -> bool {
    solves.len() > augmentation || rises(solves) > MOST_RISES
}

/// The transformation of the model's linear constraints for the linear body (ADR 1677); `None` without one. A rigid set, a
/// cyclic constraint and an elastic support are refused.
fn ties_of(model: &SolidModel, prescribed: &[Prescribed]) -> Result<Option<Transformation>> {
    if !uses_transformation(model) {
        return Ok(None);
    }
    let taken = |c: &Constraint| matches!(c, Constraint::Displacement { .. } | Constraint::Linear { .. });
    if !model.supports().is_empty() || !model.constraints().iter().all(taken) {
        return Err(FemError::InvalidValue {
            key: "constraint",
            reason: "the contact solve takes prescribed displacements and linear constraints (ties); not rigid sets, cyclic \
                     constraints or elastic supports (ADR 1677)"
                .to_string(),
        });
    }
    transformation(model, prescribed).map(Some)
}

/// The contact solve (ADR 0507 D3) without extra contributions: see [`solve_with`].
pub fn solve(
    model: &SolidModel,
    prescribed: &[Prescribed],
    forces: &[NodalForceAt],
    pairs: &[ContactPair],
    options: &ContactOptions,
) -> Result<ContactResult> {
    solve_with(model, prescribed, forces, pairs, options, &[])
}

/// The contact solve (ADR 0507 D3): load control `lambda = k/n` of the model's loads, `forces` and the prescribed values
/// (the model's and `prescribed`), per step Newton solves with the contact set and `extra` (after the contact set; they are
/// called with the load factor 1 of the step's load, as by [`solve_from`](crate::nonlinear::solve_from)) and Uzawa updates
/// of the multipliers until the largest penetration and active gap are within `options.penetration_tolerance` (D2,
/// amendment 3). Errors: the cycle error of D6, the augmentations exhausted (naming the nodes above the tolerance), a
/// failed Newton solve (located by step and augmentation), and with [`Kinematics::TotalLagrangian`] a non-zero model
/// displacement constraint.
pub fn solve_with(
    model: &SolidModel,
    prescribed: &[Prescribed],
    forces: &[NodalForceAt],
    pairs: &[ContactPair],
    options: &ContactOptions,
    extra: &[&dyn Contribution],
) -> Result<ContactResult> {
    model.validate()?;
    let stage = Stage::new(model, options.steps)
        .prescribed(prescribed.to_vec())
        .forces(forces.to_vec());
    drive(&[stage], pairs, options, None, extra)
}

/// The loads and prescribed values at the end of a stage.
struct StageEnd {
    f: Vec<f64>,
    fixed: Vec<(usize, f64)>,
    ties: Option<Transformation>,
}

/// The driver of [`solve_with`] and [`friction::solve_stages`]: at least one stage, on one mesh.
fn drive(
    stages: &[Stage],
    pairs: &[ContactPair],
    options: &ContactOptions,
    start: Option<&ContactState>,
    extra: &[&dyn Contribution],
) -> Result<ContactResult> {
    drive_with(stages, pairs, options, start, extra, None)
}

/// [`drive`], with the cells of `metal` as [`yielding::solve_stages`] has them.
fn drive_with(
    stages: &[Stage],
    pairs: &[ContactPair],
    options: &ContactOptions,
    start: Option<&ContactState>,
    extra: &[&dyn Contribution],
    mut metal: Option<&mut yielding::Metal>,
) -> Result<ContactResult> {
    let model = stages[0].model;
    options.check()?;
    let made_before = condense::work().sparse_factors;
    let yields = metal.is_some();
    let mut set = ContactSet::new(model, pairs, options)?;
    let dofs = model.dof_map();
    let n = dofs.n_equations();
    let tl = options.kinematics == Kinematics::TotalLagrangian;
    if tl {
        if options.small_sliding {
            return Err(FemError::InvalidValue {
                key: "small_sliding",
                reason: "the total Lagrangian contact looks for the places in the deformed state".into(),
            });
        }
        for (i, c) in model.constraints().iter().enumerate() {
            if let Constraint::Displacement {
                set, component, value, ..
            } = c
            {
                if *value != 0.0 {
                    return Err(FemError::InvalidValue {
                        key: "constraint",
                        reason: format!(
                            "constraint {i} (node set '{set}', component {component}) has the value {value:e}: the total \
                             Lagrangian contact driver takes non-zero prescribed values through `prescribed` only"
                        ),
                    });
                }
            }
        }
    }
    let mut ends = Vec::with_capacity(stages.len());
    for s in stages {
        ends.push(StageEnd {
            f: s.held_loads(nodal_load_vector(s.model, &s.forces)?),
            fixed: prescribed_equations(s.model, &s.prescribed)?,
            // ADR 1677: the linear body takes ties; the other constraints of the transformation path were passed over before.
            ties: if tl { None } else { ties_of(s.model, &s.prescribed)? },
        });
    }
    for (i, end) in ends.iter().enumerate().skip(1) {
        let equations = |e: &StageEnd| e.fixed.iter().map(|&(eq, _)| eq).collect::<Vec<_>>();
        let same = equations(end) == equations(&ends[0])
            && match (&end.ties, &ends[0].ties) {
                (None, None) => true,
                (Some(a), Some(b)) => a.t() == b.t() && a.independent() == b.independent(),
                _ => false,
            };
        if !same {
            return Err(FemError::InvalidValue {
                key: "stages",
                reason: format!("stage {}: other constrained unknowns than stage 1", i + 1),
            });
        }
    }
    set.prescribe(ends.iter().map(|e| &e.fixed));
    let mut k_lin = if tl {
        None
    } else if model
        .materials()
        .iter()
        .any(|(_, m)| !matches!(m, Material::IsotropicElastic { .. }))
    {
        Some(stiffness_with_materials(model, None)?)
    } else {
        Some(stiffness(model)?)
    };
    if let (Some(k), Some(hold)) = (&mut k_lin, &stages[0].hold) {
        add_triplets(k, &hold.stiffness());
    }
    let mut states = if tl {
        initial_states(model)?
    } else {
        crate::nonlinear::StateLayout::of(model)?.empty_states()
    };
    // ADR 0542 D3: the total Lagrangian body takes the supernodal choice through its Newton options.
    let mut newton_tl = options.newton.clone();
    if options.factor == DirectFactor::SupernodalNestedDissection {
        newton_tl.factor = DirectFactor::SupernodalNestedDissection;
    }
    // ADR 0566 D2: one analysis of the supernodal factor shared over the steps and augmentations.
    let reuse = FactorReuse::new();
    let mut cache = FactorCache::default();
    let mut condensation = None;
    let planned: usize = stages.iter().map(|s| s.steps).sum();
    // ADR 1743: where the solve begins, by the state of an earlier run.
    let mut prints = None;
    let mut begin = keep::Begin::Anew;
    if options.keep.is_on() {
        if tl || !extra.is_empty() {
            return Err(FemError::InvalidValue {
                key: "keep",
                reason: "the state is kept for the linear body without other contributions alone".to_string(),
            });
        }
        let p = keep::Prints::of(stages, &ends, pairs, options, start);
        begin = options.keep.begin(&p)?;
        prints = Some(p);
    }
    let ended = matches!(&begin, keep::Begin::Within(s) if s.steps.len() == planned);
    if options.condense != condense::Condense::Off && !ended {
        condensation = match &k_lin {
            Some(_) if metal.is_some() => Some(condense::Condensation::not_linear(n, "metal that yields")),
            Some(k) => {
                let first = (ends[0].fixed.as_slice(), ends[0].ties.as_ref());
                match condense::condensed(k, first, &set, !extra.is_empty(), options)? {
                    Ok(c) => {
                        cache.condensed = Some(c);
                        None
                    }
                    Err(told) => Some(told),
                }
            }
            None => Some(condense::Condensation::not_linear(n, "total Lagrangian")),
        };
    }
    let mut run_reference = 0.0f64;
    // F-1615: the unsymmetric tangent takes the envelope.
    let factor = if options.coupled_friction && set.friction.is_some() {
        DirectFactor::Envelope
    } else {
        options.factor
    };
    let mut u = vec![0.0; n];
    // What a stage starts from; `None` for the body without load.
    let mut from: Option<(Vec<f64>, Vec<f64>)> = None;
    // What the steps kept for a later run bear, and the loads that `u` balances.
    let mut kept_steps: Vec<std::sync::Arc<ContactStep>> = Vec::new();
    let mut load = None;
    let mut within = None;
    if let Some(s) = start {
        set.resume(s)?;
        u.clone_from(&s.displacement);
        from = Some((s.load.clone(), Vec::new()));
        load = Some(s.load.clone());
    } else if metal.is_some() {
        set.measure_overlaps()?;
    }
    let plan: Vec<(usize, usize)> = stages
        .iter()
        .enumerate()
        .flat_map(|(i, s)| (1..=s.steps).map(move |k| (i, k)))
        .collect();
    let mut steps: Vec<ContactStep> = Vec::with_capacity(plan.len());
    let mut nodes = Vec::new();
    let mut friction;
    let mut reactions = vec![0.0; n];
    let mut iterations = 0;
    let mut last_residual = 0.0;
    if let keep::Begin::Within(s) = begin {
        if ended {
            options.keep.finished((*s).clone());
        }
        let s = *s;
        set.carry(&s.set);
        steps.extend(s.steps.iter().map(|x| (**x).clone()));
        if let Some(last) = steps.last() {
            nodes.clone_from(&last.nodes);
            reactions.clone_from(&last.reactions);
        }
        (kept_steps, u, load, from) = (s.steps, s.u, s.load, s.from);
        (iterations, last_residual, run_reference) = (s.iterations, s.last_residual, s.reference);
        (within, condensation) = (s.inside, s.told);
    }
    for (at, step) in plan.into_iter().skip(steps.len()) {
        let (stage, StageEnd { f, fixed, ties }) = (&stages[at], &ends[at]);
        let prescribed = &stage.prescribed;
        let ns = stage.steps;
        let lf = step as f64 / ns as f64;
        if let (Some((_, values)), 1) = (from.as_mut(), step) {
            // The prescribed values, or with ties `g`, as the displacement at the start of the stage has them.
            *values = match ties {
                None => fixed.iter().map(|&(eq, _)| u[eq]).collect(),
                Some(tr) => {
                    let q: Vec<f64> = tr.independent().iter().map(|&i| u[i]).collect();
                    let mut tq = vec![0.0; n];
                    tr.t().matvec(&q, &mut tq);
                    u.iter().zip(&tq).map(|(a, b)| a - b).collect()
                }
            };
        }
        // A value on the way from the one at the start of the stage to its end.
        let between = |a: f64, b: f64| if step == ns { b } else { a + lf * (b - a) };
        let fstep: Vec<f64> = match &from {
            None => f.iter().map(|v| lf * v).collect(),
            Some((loads, _)) => loads.iter().zip(f).map(|(&a, &b)| between(a, b)).collect(),
        };
        let fixed_step: Vec<(usize, f64)> = match &from {
            None => fixed.iter().map(|&(eq, v)| (eq, lf * v)).collect(),
            Some((_, values)) if ties.is_none() => {
                let pairs = fixed.iter().zip(values);
                pairs.map(|(&(eq, b), &a)| (eq, between(a, b))).collect()
            }
            Some(_) => fixed.clone(),
        };
        let kept = prints.as_ref().map(|p| keep::KeptSolve {
            prints: p.clone(),
            steps: kept_steps.clone(),
            u: u.clone(),
            load: load.clone(),
            from: from.clone(),
            set: set.carried(),
            iterations,
            last_residual,
            reference: run_reference,
            inside: None,
            told: None,
        });
        set.begin_step(&u);
        let pres_step: Vec<Prescribed> = prescribed
            .iter()
            .map(|p| Prescribed::new(p.node, p.component, lf * p.value))
            .collect();
        if let Some(m) = metal.as_deref_mut() {
            if step == 1 {
                m.begin_stage(stage.model)?;
            }
            m.begin_step(stage.model, lf)?;
            // ADR 1794 D6
            set.left_out = if at == 0 && start.is_none() { 1.0 - lf } else { 0.0 };
        }
        match ties {
            None => {
                for &(eq, v) in &fixed_step {
                    u[eq] = v;
                }
            }
            Some(tr) => {
                let q: Vec<f64> = tr.independent().iter().map(|&i| u[i]).collect();
                tr.t().matvec(&q, &mut u);
                match &from {
                    None => {
                        for (a, g) in u.iter_mut().zip(tr.g()) {
                            *a += lf * g;
                        }
                    }
                    Some((_, values)) => {
                        for ((a, &g), &g0) in u.iter_mut().zip(tr.g()).zip(values) {
                            *a += between(g0, g);
                        }
                    }
                }
            }
        }
        let mut solves = Vec::new();
        let mut updates = Updates::default();
        let (before, start_of_step) = (set.before_step(), u.clone());
        let mut aug = 0;
        let mut newton = None;
        if let Some(s) = within.take() {
            (solves, updates, aug, newton) = (s.solves, s.updates, s.augmentation, Some(s.newton));
        }
        loop {
            let label = if stages.len() == 1 {
                format!("load step {step} of {ns}, augmentation {aug}")
            } else {
                format!("stage {}, load step {step} of {ns}, augmentation {aug}", at + 1)
            };
            set.begin(&label);
            // F-1758 (ADR 1814): whole steps of metal that yields go too far and open and close the contact in turn
            let searched = metal.is_some() && set.friction.is_none() && extra.is_empty();
            if searched {
                set.search_each_step();
            }
            // ADR 1836 D3, D4
            let allowed = (options.loose_passes).filter(|_| {
                !tl && !options.coupled_friction && set.friction.is_some() && options.max_augmentations > 0
            });
            let loose = allowed.filter(|_| !tight(aug, &solves));
            // a step that has started again has at least two passes more than updates
            let from_start = allowed.is_some() && solves.len() >= 2 && solves.len() <= aug + 1;
            let held = set.held.borrow().clone();
            let out = if tl {
                let mut list: Vec<&dyn Contribution> = vec![&set];
                list.extend_from_slice(extra);
                solve_from_reusing(model, &pres_step, &fstep, &u, &states, &newton_tl, &list, &reuse).map(|e| Solved {
                    reference: 0.0,
                    rounding: None,
                    // ADR 0570 D3: the iterations taken without the curvature part (0 without the option).
                    convex: set.history.borrow().fallbacks,
                    step_lengths: e.step_lengths,
                    u: e.u,
                    residuals: e.residuals,
                    energies: e.energies,
                    states: Some(e.states),
                    internal: e.internal_force,
                    early: false,
                })
            } else {
                let state = |newton: keep::InNewton| {
                    let Some(kept) = &kept else { return };
                    let inside = keep::InStep {
                        solves: solves.clone(),
                        updates: updates.clone(),
                        augmentation: aug,
                        newton,
                    };
                    let now = keep::KeptSolve {
                        iterations,
                        last_residual,
                        reference: run_reference,
                        inside: Some(inside),
                        ..kept.clone()
                    };
                    options.keep.state(now, false);
                };
                // a second try that was interrupted goes on and gets no third
                let resumed = newton.as_ref().is_some_and(|s| s.events > set.max_cycles);
                let mut solve = |from: Option<keep::InNewton>| {
                    linear_solve(
                        k_lin.as_ref().expect("linear"),
                        &fstep,
                        &fixed_step,
                        ties.as_ref(),
                        &u,
                        &set,
                        extra,
                        metal.as_deref(),
                        &options.newton,
                        factor,
                        &mut cache,
                        run_reference,
                        ((steps.len() + 1, planned), aug),
                        loose,
                        keep::Hook {
                            from,
                            say: kept.is_some().then_some(&state),
                        },
                    )
                };
                match solve(newton.take()) {
                    // with friction every solve does so, and a contribution need have no energy
                    Err(first) if set.friction.is_none() && extra.is_empty() && !resumed && !searched => {
                        let reason = match set.take_failure().unwrap_or(first) {
                            FemError::Solver { reason, .. } => reason,
                            other => other.to_string(),
                        };
                        watch::note(&format!(
                            "{label}: the solve did not end ({reason}); it starts again and ends each step at the lowest energy"
                        ));
                        set.held.borrow_mut().clone_from(&held);
                        set.begin(&label);
                        set.search_each_step();
                        watch::note(&format!(
                            "{label}: the second try begins, with up to {} iterations",
                            options.newton.max_iterations
                        ));
                        // the state left behind is that of the second try, so the message is too
                        solve(None).map_err(|again| match again {
                            FemError::Solver { solver, reason } => FemError::Solver {
                                solver,
                                reason: format!(
                                    "{reason}. Whole Newton steps did not end either, before these that end at the lowest \
                                     energy"
                                ),
                            },
                            other => other,
                        })
                    }
                    out => out,
                }
            };
            let out = match out {
                Ok(o) => o,
                Err(_) if from_start => {
                    watch::note(&format!("{label}: a pass after loose ones failed; {TIGHT}"));
                    set.take_failure();
                    set.start_again(&mut updates, &before);
                    u.clone_from(&start_of_step);
                    aug = 0;
                    continue;
                }
                Err(_) if set.try_again(&mut updates, &before) => {
                    set.take_failure();
                    u.clone_from(&start_of_step);
                    solves.clear();
                    aug = 0;
                    continue;
                }
                Err(e) => {
                    let sliding = set.sliding_pairs();
                    let sliding = if let Some(m) = &metal {
                        format!("{sliding}{}", m.told(at + 1, (step - 1) as f64 / ns as f64))
                    } else if sliding.is_empty() {
                        sliding
                    } else {
                        let done = (step - 1) as f64 / ns as f64;
                        format!("{sliding}; the load share {done} of the stage was reached")
                    };
                    if let Some(cycle) = set.take_failure() {
                        return Err(match cycle {
                            FemError::Solver { solver, reason } => FemError::Solver {
                                solver,
                                reason: format!("{reason}{sliding}"),
                            },
                            other => other,
                        });
                    }
                    return Err(match e {
                        FemError::Solver { solver, reason } if solver == SOLVER_NAME => FemError::Solver {
                            solver,
                            reason: format!("{label}: {reason}{sliding}"),
                        },
                        other => FemError::Solver {
                            solver: SOLVER_NAME,
                            reason: format!("{label}: {other}"),
                        },
                    });
                }
            };
            run_reference = run_reference.max(out.reference);
            iterations += out.residuals.len() - 1;
            last_residual = *out.residuals.last().expect("one residual at least");
            let unbalanced = last_residual * out.reference;
            u = out.u;
            let all = set.evaluate_all(&u)?;
            let mut penetration = 0.0f64;
            let mut over = Vec::new();
            for (p, ev) in set.pairs.iter().zip(&all) {
                for (i, e) in ev.iter().enumerate() {
                    if e.kin.is_some() && e.active {
                        let pen = (-e.gap).max(0.0);
                        penetration = penetration.max(pen);
                        // ADR 0507 amendment 3: |g| at every active node (a penetrating node is active).
                        if e.gap.abs() > options.penetration_tolerance {
                            over.push((p.nodes[i], e.gap.abs()));
                        }
                    }
                }
            }
            solves.push(NewtonSolve {
                residuals: out.residuals,
                energies: out.energies,
                active_sets: set.active_sets(),
                penetration,
                convex_iterations: out.convex,
                // those of a solve that began again alone
                step_lengths: if searched { Vec::new() } else { out.step_lengths },
                other_faces: set.other_faces(&u)?,
                rounding: out.rounding,
            });
            let unsettled = set.unsettled(&all, options.penetration_tolerance, unbalanced);
            let accepted = options.max_augmentations == 0 || (over.is_empty() && unsettled.is_empty());
            if accepted && out.early {
                // ADR 1836 D3: the same pass once more, as tight as ever
                continue;
            }
            if !accepted && from_start && aug == options.max_augmentations {
                watch::note(&format!("{label}: the loose passes do not settle; {TIGHT}"));
                set.start_again(&mut updates, &before);
                u.clone_from(&start_of_step);
                aug = 0;
                continue;
            }
            if !accepted && loose.is_some() && rises(&solves) == MOST_RISES + 1 {
                watch::note(&format!(
                    "{label}: the loose passes get no better; the rest of the load step has tight ones"
                ));
            }
            if accepted {
                if let Some(s) = out.states {
                    states = s;
                }
                {
                    // Reactions at the accepted state with the forces of that solve (before the update).
                    let mut total = out.internal;
                    set.force_and_tangent(&all, &mut total, None, true, false);
                    for c in extra {
                        let mut fx = vec![0.0; n];
                        let mut t = Vec::new();
                        c.add(&u, 1.0, &mut fx, &mut t).map_err(|e| FemError::Solver {
                            solver: SOLVER_NAME,
                            reason: format!("contribution '{}': {e}", c.name()),
                        })?;
                        for (a, b) in total.iter_mut().zip(&fx) {
                            *a += b;
                        }
                    }
                    reactions = vec![0.0; n];
                    match ties {
                        None => {
                            for &(eq, _) in fixed {
                                reactions[eq] = total[eq] - fstep[eq];
                            }
                        }
                        // As the static solve: the force of the constraints at every unknown that has one.
                        Some(tr) => {
                            for eq in (0..n).filter(|&eq| tr.is_constrained(eq)) {
                                reactions[eq] = total[eq] - fstep[eq];
                            }
                        }
                    }
                    nodes = set.evaluate(&u)?;
                }
                if let Some(m) = metal.as_deref_mut() {
                    m.commit(&u)?;
                }
                friction = set.commit_friction(&all);
                set.update(&all);
                break;
            }
            if aug == options.max_augmentations && set.try_again(&mut updates, &before) {
                u.clone_from(&start_of_step);
                solves.clear();
                aug = 0;
                continue;
            }
            if aug == options.max_augmentations {
                if over.is_empty() {
                    return Err(FemError::Solver {
                        solver: SOLVER_NAME,
                        reason: format!(
                            "{label}: friction not settled after {} augmentations; points and what they miss by (the slip \
                             of a point that sticks, m, or its bound against the normal force, N): {unsettled:?}{}",
                            options.max_augmentations,
                            set.sliding_pairs()
                        ),
                    });
                }
                over.sort_by_key(|a| a.0);
                return Err(FemError::Solver {
                    solver: SOLVER_NAME,
                    reason: format!(
                        "{label}: the gap tolerance {:e} (penetration, or gap at an active node) not met after {} \
                         augmentations{}; nodes and |gap|: {over:?}",
                        options.penetration_tolerance,
                        options.max_augmentations,
                        set.sliding_pairs()
                    ),
                });
            }
            set.update_faster(&all, &mut updates);
            aug += 1;
        }
        if let Some((pair, slid)) = set.slid_far(&u, &nodes)? {
            // F-1763 (ADR 1819): only a way that nothing resists ends the run, not one that the case prescribes
            let end = set.state(u.clone(), fstep.clone());
            let drifted = fields::drifted(stage.model, pairs, options, &end)?;
            if let Some((root, way)) = drifted.filter(|(_, way)| *way > FAR_SLIDE * slid.edge) {
                return Err(FemError::Solver {
                    solver: SOLVER_NAME,
                    reason: format!(
                        "stage {}, load step {step} of {ns}: the body of node {root} is loose: it went {way:.3e} m, {:.0} times \
                         the mean edge of the faces opposite at pair {pair}, in a direction in which no constraint, tie, \
                         friction or closed contact holds it. Hold it in every stage: by `friction`, by a small load that \
                         presses it against another body, or by holding one point",
                        at + 1,
                        way / slid.edge
                    ),
                });
            }
        }
        steps.push(ContactStep {
            step,
            load_factor: lf,
            solves,
            displacement: u.clone(),
            reactions: reactions.clone(),
            nodes: nodes.clone(),
            stage: at + 1,
            friction,
        });
        if prints.is_some() {
            kept_steps.extend(steps.last().cloned().map(std::sync::Arc::new));
            load = Some(fstep);
        }
        if step == ns {
            if let Some(m) = metal.as_deref_mut() {
                m.end_stage();
            }
            from = Some((f.clone(), Vec::new()));
        }
    }
    let condensation = cache.condensed.map(condense::Condensed::leave).or(condensation);
    if let (Some(prints), false) = (prints, ended) {
        let state = keep::KeptSolve {
            prints,
            steps: kept_steps,
            u: u.clone(),
            load,
            from,
            set: set.carried(),
            iterations,
            last_residual,
            reference: run_reference,
            inside: None,
            told: condensation.clone(),
        };
        options.keep.state(state, true);
    }
    let StageEnd { f, fixed, ties } = ends.pop().expect("one stage at least");
    let end = set.state(u.clone(), f);
    let nf = ties.as_ref().map_or(n - fixed.len(), |tr| tr.independent().len());
    let result = SolidResult::new(dofs, u)?
        .with_reactions(reactions)?
        .with_stats(SolverStats::new(SOLVER_NAME, nf, iterations, last_residual));
    let forces = set.resultants(result.displacement_values(), &nodes)?;
    // F-1771 (ADR 1827 D5): so that the estimate of a check can be compared
    let made = condense::work().sparse_factors - made_before;
    if yields && made > 0 {
        watch::note(&format!(
            "{made} factorisations in {iterations} iterations of {} load steps",
            steps.len()
        ));
    }
    Ok(ContactResult {
        forces,
        result,
        steps,
        nodes,
        states,
        end,
        condensation,
    })
}
