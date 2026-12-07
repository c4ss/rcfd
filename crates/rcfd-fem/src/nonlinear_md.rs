//! Mean-dilatation element for near incompressibility.
//!
//! The mean-dilatation element is the F-bar Hex8 (a solid block of the `BBar` formulation in the nonlinear driver,
//! [`crate::nonlinear`]) with a hyperelastic energy of the split form `W = W_iso(Cbar) + U(J)` of [`crate::mat_hyper`]:
//! `F_bar = (J_bar / J)^(1/3) F` has `det F_bar = J_bar`, the element mean of `det F`, and the isochoric part of `F`,
//! so the element energy is `sum_q w_q W_iso(Cbar_q) + V U(J_bar)`, the three-field element of Simo, Taylor and Pister
//! with a constant volume ratio and pressure per element, condensed. No arithmetic lives here.

use crate::mesh::{BlockProperty, SolidFormulation};

/// The block property of a solid block that takes the mean-dilatation element (`BlockProperty::solid(SolidFormulation::BBar)`).
pub fn block_property() -> BlockProperty {
    BlockProperty::solid(SolidFormulation::BBar)
}
