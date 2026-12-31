//! Design-loop infrastructure (ADR 0067, wave 32C): operating-map automation, design-of-experiments samplers, gradient-free
//! optimisers, robust and Pareto objectives, a persistent resumable evaluation store and the service tools that expose them.
//!
//! The numerics (`rng`, `sampling`, `pareto`, `optim`) do not depend on the solver. `study` ties them to an
//! [`study::Evaluator`]; `case_eval` is the evaluator that runs rcfd cases; `opmap` is the chained operating-point driver;
//! `tools` holds the `design.*` service methods. `adjoint` gives shape sensitivities of laminar SIMPLE/SIMPLEC solutions with
//! respect to free-form-deformation parameters (ADR 0091) for the gradient method `optim::projected_gradient`. `ledger` is the
//! cross-study design ledger and `uq` the tolerance/uncertainty study driver (ADR 0121); `sensitivity` gives first-order
//! and total Sobol indices (ADR 0240). `study_ledger` is the opt-in ledger sink of design studies (ADR 0623).
//! `fan_objective` is the opt-in fan objective layer over impedance points and tolerances (ADR 0620).
//! `surrogate` is a Gaussian-process regression and `bayes` the expected-improvement proposal of the next variant over it
//! (ADR 0621), both opt-in.
//! `fidelity` is the opt-in fidelity management driver: screen, confirm, correct (ADR 0622).
//! `hypothesis` is the opt-in hypothesis record of the long-horizon loop: tests registered before their runs, verdicts recomputed
//! from the evidence and scoped to the evaluator and its tier, and the lessons query (ADR 0624).
//! `meshes` gives each candidate a mesh file of its own when a build parameter is a design parameter (F-1292, ADR 1371).
//! `shape` holds the limits on a candidate's shape, looked at before any run (F-1572, ADR 1758).
//! `tool_ledger` is the argument `ledger` of the design tools, which attaches the sink (F-1302, ADR 1376).
//! `nsga2` is the multi-objective optimiser (ADR 0209). `cmaes` is CMA-ES with restarts of increasing population (ADR 0222).

pub mod adjoint;
pub mod bayes;
pub mod case_eval;
pub mod case_rules;
pub mod cmaes;
pub mod fan_objective;
pub mod fan_rom_eval;
pub mod fidelity;
pub mod hypothesis;
pub mod ledger;
pub mod meshes;
pub mod nsga2;
pub mod opmap;
pub mod optim;
pub mod pareto;
pub mod rng;
pub mod sampling;
pub mod sensitivity;
pub mod shape;
pub mod store;
pub mod study;
pub mod study_ledger;
pub mod surrogate;
mod tool_ledger;
pub mod tools;
pub mod uq;
