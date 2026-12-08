//! Finite-volume discretisation on polyhedral meshes: geometry, fields and
//! boundary conditions, gradients, convection and diffusion operators,
//! time integration and the pressure-velocity coupled solvers.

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

pub mod acoustic_wave;
pub mod actuator;
pub mod adaptive;
pub mod ale;
pub mod bc;
pub mod cavitation;
pub mod cht;
pub mod compressible;
pub mod compressible_bc;
pub mod convection;
pub mod cosim;
pub mod coupled;
pub mod ddt;
pub mod diffusion;
pub mod electric;
pub mod energy;
pub mod field;
pub mod fsi;
pub mod fvmatrix;
pub mod geometry;
pub mod gradient;
pub mod hx;
pub mod immersed;
pub mod immersed_motion;
pub mod immersed_start;
pub mod lorentz;
pub mod lumped;
pub mod masstransfer;
pub mod mixing_plane;
pub mod mixture;
pub mod outlets;
pub mod overset;
pub mod particles;
pub mod pimple;
pub mod popbal;
pub mod potential;
pub mod pressure;
pub mod pressure_interp;
pub mod radiation;
pub mod realgas;
pub mod region_dof;
pub mod riemann;
pub mod rotor_interface;
pub mod scalar;
pub mod simple;
pub mod sixdof;
pub mod sliding;
pub mod sliding_periodic;
pub mod smoothing;
pub mod solidification;
pub mod sources;
pub mod sponge;
pub mod stepctl;
pub mod thermal_bc;
pub mod turb;
pub mod varden;
pub mod viscoelastic;
pub mod vof;
pub mod waves;
pub mod wetsteam;

pub use bc::{
    Bc, BcCtx, Directed, Empty, FaceCoeffs, FixedGradient, FixedValue, Freestream, Mixed, Periodic, Profile, Switched,
    Symmetry, ZeroGradient,
};
pub use field::{ScalarField, VectorField};
pub use fvmatrix::FvMatrix;
pub use geometry::{FvGeometry, PeriodicPair};
pub use thermal_bc::ConvectiveWall;
