//! Sparse matrices (face-addressed LDU and CSR), deterministic parallel
//! vector kernels, preconditioners and Krylov solvers.
//!
//! Determinism: every reduction splits the data into fixed-size chunks
//! (independent of the thread count), computes chunk partial sums in
//! parallel and combines them sequentially in chunk order. Results are
//! therefore bit-identical for any number of threads.

#![warn(
    clippy::pedantic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::wildcard_enum_match_arm,
    clippy::match_wildcard_for_single_variants,
    clippy::fn_params_excessive_bools,
    clippy::struct_excessive_bools,
    clippy::too_many_lines,
    clippy::cognitive_complexity
)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used, clippy::panic))]
// Allowed pedantic lints, one reason each:
// numeric casts between counts and f64 are the formulas themselves; rewriting them would change no value but add noise
#![allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
#![allow(clippy::cast_possible_wrap, clippy::cast_lossless)]
// the names follow the notation of the formulas (x, y, z, a_p, r_au, r_atu)
#![allow(clippy::many_single_char_names, clippy::similar_names)]
// exact float comparisons are deliberate (bit-identical paths, exact zeros of the input)
#![allow(clippy::float_cmp)]
// every fallible function returns this crate's Result whose variants document the refusals
#![allow(clippy::missing_errors_doc, clippy::missing_panics_doc)]
// #[must_use] on every pure function and builder is noise for a library whose results are all used
#![allow(clippy::must_use_candidate, clippy::return_self_not_must_use)]
// doc comments name formulas and keys, not code items
#![allow(clippy::doc_markdown)]
// tables over the schemes and variants list every variant in the enum's order, one arm each
#![allow(clippy::match_same_arms)]
// local constants and helpers sit next to the one statement that uses them
#![allow(clippy::items_after_statements)]

pub mod amg;
pub mod amg_elastic;
pub mod backend;
pub mod complex;
pub mod cskyline;
pub mod eigen;
pub mod eigen_general;
pub mod eigen_pencil;
pub mod gpu;
pub mod matrix;
pub mod precond;
pub mod reorder;
pub mod skyline;
pub mod skyline_lu;
pub mod solvers;
pub mod sparse_chol;
pub mod vecops;

pub use amg::{Amg, AmgSettings};
pub use backend::{
    check_index_range, check_system, cpu_preconditioner, BackendError, CpuBackend, GpuPrecond, LinearBackend,
    LinearDevice, LinearOptions, DEFAULT_CHEBYSHEV_DEGREE,
};
pub use matrix::{CsrMatrix, LduAddressing, LduMatrix};
pub use precond::{Chebyshev, ChebyshevCoeffs, Ic0, Identity, Ilu0, Jacobi, Preconditioner};
pub use reorder::{bandwidth, inverse_permutation, rcm_order};
pub use solvers::{bicgstab, cg, gmres, LinearOperator, SolveControl, SolveStats};
