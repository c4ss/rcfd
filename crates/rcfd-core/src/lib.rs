//! Core types shared by every rcfd crate: units and
//! quantities, the error type, lightweight logging and the settings tree.
//!
//! Clean-room note: everything here is derived from standard references
//! (SI brochure for units, JSON Schema for schema export).

pub mod eos_data;
pub mod error;
pub mod expr;
pub mod fluids;
pub mod hash;
pub mod iapws;
pub mod log;
pub mod materials;
pub mod rng;
pub mod settings;
pub mod table;
pub mod tabular;
pub mod units;
pub mod vec3;

pub use error::{Error, Result};
pub use units::{Dimension, Quantity};
