//! The units of the cell fields, as the running engine knows them (F-1435, ADR 1561 D1), spelt as `rcfd_core::units` reads them.

use super::{Engine, Simulation};

/// Kinematic: divided by the density.
const KINEMATIC: &str = "m^2/s^2";
/// A number without a dimension.
const NONE: &str = "-";

impl Simulation {
    /// The unit of the cell field [`Simulation::field`] gives under `name`, looked up in the same order; `None` when the
    /// engine does not know it (a passive scalar, a field of a plugin turbulence model, no such field).
    pub fn field_unit(&self, name: &str) -> Option<&'static str> {
        // the pressure is static where the engine solves with a density of its own, else kinematic
        let own = match (&self.engine, name) {
            (Engine::Vof(_), "alpha") => Some(NONE),
            (Engine::Vof(_), "p_rgh") | (Engine::VarDensity(_), "p_abs") => Some("Pa"),
            (Engine::Vof(_) | Engine::VarDensity(_) | Engine::Compressible(_), "rho") => Some("kg/m^3"),
            (Engine::VarDensity(_) | Engine::Compressible(_), "mach") => Some(NONE),
            (Engine::VarDensity(_) | Engine::Compressible(_), "T") => Some("K"),
            (Engine::VarDensity(v), "k" | "omega" | "nut" | "wall_distance" | "y_plus")
                if v.solver.closure.is_some() =>
            {
                Some(match name {
                    "k" => KINEMATIC,
                    "omega" => "1/s",
                    "nut" => "m^2/s",
                    "wall_distance" => "m",
                    _ => NONE,
                })
            }
            _ => None,
        };
        if own.is_some() {
            return own;
        }
        if let Some(t) = &self.turb {
            let rsm = t.model.key() == "rsm";
            match name {
                "nut" => return Some("m^2/s"),
                "wall_distance" => return Some("m"),
                "y_plus" => return Some(NONE),
                "k" | "epsilon" | "omega" | "nuTilda" | "Rxx" | "Ryy" | "Rzz" | "Rxy" | "Rxz" | "Ryz"
                    if t.scalar(name).is_some() || (rsm && name == "k") =>
                {
                    // what a plugin transports under one of these names is the plugin's own
                    if !rsm && self.case.get("turbulence.model").is_ok_and(|m| m == "plugin") {
                        return None;
                    }
                    return Some(match name {
                        "epsilon" => "m^2/s^3",
                        "omega" => "1/s",
                        "nuTilda" => "m^2/s",
                        _ => KINEMATIC,
                    });
                }
                _ => {}
            }
        }
        if let (Some(s), Some((base, of))) = (&self.stats, name.rsplit_once('_')) {
            if crate::stats::SUFFIXES.contains(&of) && s.names().iter().any(|n| n == base) {
                return self.field_unit(base);
            }
        }
        if let (Some(m), Some(base)) = (&self.means, name.strip_suffix(crate::iteration_means::SUFFIX)) {
            if m.fields().iter().any(|n| n == base) {
                return self.field_unit(base);
            }
        }
        if let Some(u) = self.scalars.as_ref().and_then(|s| s.field_unit(name)) {
            return u;
        }
        Some(match name {
            "ux" | "uy" | "uz" | "speed" => "m/s",
            "p" => match &self.engine {
                Engine::Steady(_) | Engine::Coupled(_) | Engine::Transient(_) => KINEMATIC,
                Engine::Compressible(_) | Engine::VarDensity(_) | Engine::Vof(_) => "Pa",
            },
            "T" => "K",
            "G" => "W/m^2",
            "wall_heat_flux" if self.energy.is_some() => "W/m^2",
            "film_coefficient" if crate::wall_heat::film_reference(&self.case).is_some() => "W/m^2/K",
            "vorticity_z" => "1/s",
            "liquid_fraction" => NONE,
            "electric_potential" => "V",
            "joule_heat" => "W/m^3",
            "electric_conductivity" => "S/m",
            "lorentz_force_x" | "lorentz_force_y" | "lorentz_force_z" => "N/m^3",
            "current_density_x" | "current_density_y" | "current_density_z" => "A/m^2",
            _ => return None,
        })
    }
}
