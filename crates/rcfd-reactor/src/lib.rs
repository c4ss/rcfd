//! 0D reactor toolkit (roadmap F-112): CHEMKIN-format mechanisms with NASA-7 thermodynamics, an in-repo stiff
//! integrator, Gibbs-minimisation equilibrium, and batch / perfectly stirred / plug-flow reactor models.
//! See `docs/adr/0013-reactor-and-fwh.md` for the checks and limits.

// NaN-rejecting comparisons (`!(x > 0.0)`) are intentional; the integrator callback types are used once.
#![allow(clippy::neg_cmp_op_on_partial_ord, clippy::type_complexity)]

pub mod case;
pub mod cell;
pub mod cluster;
pub mod drg;
pub mod equil;
pub mod flame;
pub mod flame_table;
pub mod flamelet;
pub mod flamelet_file;
pub mod isat;
pub mod json;
pub mod mech;
pub mod mixfrac;
pub mod network;
pub mod ode;
pub mod pollutants;
pub mod progress;
pub mod reactors;
pub mod sparse;
pub mod toy;
pub mod transport;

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
