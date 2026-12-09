//! 0D reactor toolkit (roadmap F-112): CHEMKIN-format mechanisms with NASA-7 thermodynamics, an in-repo stiff
//! integrator, Gibbs-minimisation equilibrium, and batch / perfectly stirred / plug-flow reactor models.
//! See `docs/adr/0013-reactor-and-fwh.md` for the checks and limits.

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
// NaN-rejecting comparisons (`!(x > 0.0)`) are intentional; the integrator callback types are used once.
#![allow(clippy::neg_cmp_op_on_partial_ord, clippy::type_complexity)]

pub mod case;
pub mod cell;
pub mod cluster;
pub mod drg;
pub mod equil;
pub mod flamelet;
pub mod isat;
pub mod json;
pub mod mech;
pub mod mixfrac;
pub mod network;
pub mod ode;
pub mod pollutants;
pub mod progress;
pub mod reactors;
pub mod toy;

pub use mech::{MechError, Mechanism, R_GAS};

/// Mole-fraction vector from `(species, amount)` pairs (normalised). Unknown names are an error.
pub fn mole_fractions(mech: &Mechanism, comp: &[(String, f64)]) -> Result<Vec<f64>, String> {
    let mut x = vec![0.0; mech.species.len()];
    for (name, v) in comp {
        let Some(k) = mech.species_index(name) else {
            return Err(format!("unknown species '{name}'"));
        };
        if !(*v >= 0.0) {
            return Err(format!("amount of '{name}' must be non-negative (got {v})"));
        }
        x[k] += v;
    }
    let tot: f64 = x.iter().sum();
    if !(tot > 0.0) {
        return Err("composition sums to zero".into());
    }
    Ok(x.iter().map(|v| v / tot).collect())
}
