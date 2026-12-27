//! Fast model of a piston engine: the gas in a cylinder as one or two well-mixed zones, followed over the crank angle.
//! All results are calculated, not measured. SI units; crank angles in radians, 0 at the top dead centre of combustion.
//!
//! One module per part, each named in the record that registers it.

// NaN-rejecting comparisons (`!(x > 0.0)`) are intentional.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

pub mod burn;
pub mod cycle;
pub mod dissociation;
pub mod gas;
pub mod geometry;
pub mod wall;
