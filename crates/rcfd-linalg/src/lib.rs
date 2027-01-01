//! Sparse matrices (face-addressed LDU and CSR), deterministic parallel
//! vector kernels, preconditioners and Krylov solvers.
//!
//! Determinism: every reduction splits the data into fixed-size chunks
//! (independent of the thread count), computes chunk partial sums in
//! parallel and combines them sequentially in chunk order. Results are
//! therefore bit-identical for any number of threads.

pub mod amg;
pub mod amg_elastic;
pub mod backend;
pub mod complex;
pub mod cskyline;
pub mod eigen;
pub mod eigen_general;
pub mod eigen_pencil;
pub mod factor_file;
pub mod matrix;
pub mod precond;
pub mod reorder;
pub mod rows;
pub mod skyline;
pub mod skyline_lu;
pub mod solvers;
pub mod sparse_chol;
pub mod vecops;
mod wave;

pub use amg::{Amg, AmgCache, AmgSettings};
pub use backend::{
    check_index_range, check_system, cpu_preconditioner, BackendError, CpuBackend, GpuPrecond, LinearBackend,
    LinearDevice, LinearOptions, DEFAULT_CHEBYSHEV_DEGREE,
};
pub use matrix::{CsrMatrix, FusedLdu, LduAddressing, LduMatrix};
pub use precond::{Chebyshev, ChebyshevCoeffs, Ic0, Identity, Ilu0, Jacobi, Preconditioner};
pub use reorder::{bandwidth, inverse_permutation, rcm_order};
pub use solvers::{bicgstab, cg, gmres, LinearOperator, SolveControl, SolveStats};
