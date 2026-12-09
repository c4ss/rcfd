//! Core types shared by every rcfd crate: units and
//! quantities, the error type, lightweight logging and the settings tree.
//!
//! Clean-room note: everything here is derived from standard references
//! (SI brochure for units, JSON Schema for schema export).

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

pub mod eos_data;
pub mod error;
pub mod expr;
pub mod fluids;
pub mod hash;
pub mod iapws;
pub mod log;
pub mod materials;
pub mod rng;
pub mod scalar;
pub mod settings;
pub mod table;
pub mod tabular;
pub mod units;
pub mod vec3;

pub use error::{Error, Result};
pub use scalar::{Real, Scalar};
pub use units::{Dimension, Quantity};
