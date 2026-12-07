//! Interfacial mass-transfer closures: evaporation-condensation (temperature driven Lee form, kinetic
//! Hertz-Knudsen-Schrage) and the Henry equilibrium with van 't Hoff temperature dependence.
//!
//! Library only: the multiphase host does not exist yet. Every closure is a per-cell evaluator that takes phase
//! fractions, temperatures and pressures as inputs. Sign convention: `mdot` (kg/(m^3 s)) is positive for evaporation
//! (liquid to vapour); a [`PhaseSource`] carries `liquid = -mdot`, `vapour = +mdot`, `energy = -mdot h_fg`.

/// Universal gas constant, J/(mol K) (exact since 2019).
pub const R_UNIVERSAL: f64 = 8.314_462_618;

/// Result alias: errors are text naming the offending parameter.
pub type Result<T> = std::result::Result<T, String>;

/// Phase-change sources of one cell.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PhaseSource {
    /// Liquid mass source, kg/(m^3 s).
    pub liquid: f64,
    /// Vapour mass source, kg/(m^3 s).
    pub vapour: f64,
    /// Source in the mixture enthalpy equation, W/m^3 (`-mdot h_fg`).
    pub energy: f64,
}

impl PhaseSource {
    /// Build the sources from the evaporation rate `mdot` (kg/(m^3 s), positive evaporation) and the latent heat `h_fg` (J/kg).
    pub fn from_rate(mdot: f64, h_fg: f64) -> Self {
        Self {
            liquid: -mdot,
            vapour: mdot,
            energy: -mdot * h_fg,
        }
    }
    /// The evaporation rate this source encodes.
    pub fn rate(&self) -> f64 {
        self.vapour
    }
}

fn finite_pos(name: &str, v: f64) -> Result<()> {
    if v.is_finite() && v > 0.0 {
        Ok(())
    } else {
        Err(format!("{name} must be finite and > 0, got {v}"))
    }
}

fn finite_nonneg(name: &str, v: f64) -> Result<()> {
    if v.is_finite() && v >= 0.0 {
        Ok(())
    } else {
        Err(format!("{name} must be finite and >= 0, got {v}"))
    }
}

fn fraction(name: &str, v: f64) -> Result<()> {
    if v.is_finite() && (0.0..=1.0).contains(&v) {
        Ok(())
    } else {
        Err(format!("{name} must be in [0, 1], got {v}"))
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Temperature driven (Lee form)
// ---------------------------------------------------------------------------------------------------------------------

/// Temperature-driven evaporation-condensation (Lee form).
#[derive(Debug, Clone, Copy)]
pub struct LeeModel {
    /// Evaporation relaxation frequency, 1/s.
    pub c_evap: f64,
    /// Condensation relaxation frequency, 1/s.
    pub c_cond: f64,
}

impl LeeModel {
    /// Evaporation rate (kg/(m^3 s), negative = condensation) for the liquid fraction `alpha_l`, liquid and vapour densities,
    /// vapour fraction `alpha_v`, cell temperature `t` and saturation temperature `t_sat`.
    pub fn rate(&self, alpha_l: f64, alpha_v: f64, rho_l: f64, rho_v: f64, t: f64, t_sat: f64) -> Result<f64> {
        finite_nonneg("c_evap", self.c_evap)?;
        finite_nonneg("c_cond", self.c_cond)?;
        fraction("alpha_l", alpha_l)?;
        fraction("alpha_v", alpha_v)?;
        finite_pos("rho_l", rho_l)?;
        finite_pos("rho_v", rho_v)?;
        finite_pos("t_sat", t_sat)?;
        if !t.is_finite() {
            return Err(format!("t must be finite, got {t}"));
        }
        let theta = (t - t_sat) / t_sat;
        Ok(if t > t_sat {
            self.c_evap * alpha_l * rho_l * theta
        } else if t < t_sat {
            self.c_cond * alpha_v * rho_v * theta
        } else {
            0.0
        })
    }

    /// Phase and energy sources.
    #[allow(clippy::too_many_arguments)]
    pub fn source(
        &self,
        alpha_l: f64,
        alpha_v: f64,
        rho_l: f64,
        rho_v: f64,
        t: f64,
        t_sat: f64,
        h_fg: f64,
    ) -> Result<PhaseSource> {
        finite_pos("h_fg", h_fg)?;
        Ok(PhaseSource::from_rate(
            self.rate(alpha_l, alpha_v, rho_l, rho_v, t, t_sat)?,
            h_fg,
        ))
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Hertz-Knudsen-Schrage
// ---------------------------------------------------------------------------------------------------------------------

/// Kinetic (Hertz-Knudsen, optionally Schrage-corrected) interfacial mass flux.
#[derive(Debug, Clone, Copy)]
pub struct HertzKnudsen {
    /// Accommodation coefficient, in (0, 1].
    pub sigma: f64,
    /// Molar mass, kg/mol.
    pub molar_mass: f64,
    /// Apply the Schrage factor `2 sigma/(2 - sigma)` instead of `sigma`.
    pub schrage: bool,
}

impl HertzKnudsen {
    /// Interfacial flux, kg/(m^2 s), positive for evaporation. `p_sat_l` is the saturation pressure at the liquid-side
    /// interface temperature `t_l`; `p_v`, `t_v` the vapour-side pressure and temperature.
    pub fn flux(&self, p_sat_l: f64, t_l: f64, p_v: f64, t_v: f64) -> Result<f64> {
        if !(self.sigma.is_finite() && self.sigma > 0.0 && self.sigma <= 1.0) {
            return Err(format!("sigma must be in (0, 1], got {}", self.sigma));
        }
        finite_pos("molar_mass", self.molar_mass)?;
        finite_pos("p_sat_l", p_sat_l)?;
        finite_nonneg("p_v", p_v)?;
        finite_pos("t_l", t_l)?;
        finite_pos("t_v", t_v)?;
        let f = if self.schrage {
            2.0 * self.sigma / (2.0 - self.sigma)
        } else {
            self.sigma
        };
        Ok(
            f * (self.molar_mass / (2.0 * std::f64::consts::PI * R_UNIVERSAL)).sqrt()
                * (p_sat_l / t_l.sqrt() - p_v / t_v.sqrt()),
        )
    }

    /// Volumetric rate `j a_i` with the interfacial area density `a_i` (1/m).
    pub fn rate(&self, p_sat_l: f64, t_l: f64, p_v: f64, t_v: f64, area_density: f64) -> Result<f64> {
        finite_nonneg("area_density", area_density)?;
        Ok(self.flux(p_sat_l, t_l, p_v, t_v)? * area_density)
    }

    /// Phase and energy sources.
    pub fn source(
        &self,
        p_sat_l: f64,
        t_l: f64,
        p_v: f64,
        t_v: f64,
        area_density: f64,
        h_fg: f64,
    ) -> Result<PhaseSource> {
        finite_pos("h_fg", h_fg)?;
        Ok(PhaseSource::from_rate(
            self.rate(p_sat_l, t_l, p_v, t_v, area_density)?,
            h_fg,
        ))
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Pressure driven (bubble dynamics)
// ---------------------------------------------------------------------------------------------------------------------

// ---------------------------------------------------------------------------------------------------------------------
// Raoult and Henry
// ---------------------------------------------------------------------------------------------------------------------

/// Henry's law constant (volatility form `p_i = H x_i`, Pa) with van 't Hoff temperature dependence.
#[derive(Debug, Clone, Copy)]
pub struct Henry {
    /// `H` at the reference temperature, Pa.
    pub h0: f64,
    /// Reference temperature, K.
    pub t0: f64,
    /// `C = -Delta_sol H/R_u`, K (positive: `H` increases with temperature).
    pub c: f64,
}

impl Henry {
    /// `H(T) = H_0 exp(-C (1/T - 1/T_0))`.
    pub fn at(&self, t: f64) -> Result<f64> {
        finite_pos("h0", self.h0)?;
        finite_pos("t0", self.t0)?;
        if !self.c.is_finite() {
            return Err(format!("c must be finite, got {}", self.c));
        }
        finite_pos("t", t)?;
        if t == self.t0 {
            return Ok(self.h0);
        }
        Ok(self.h0 * (-self.c * (1.0 / t - 1.0 / self.t0)).exp())
    }

    /// Equilibrium liquid mole fraction `x = y p/H(T)` of the dissolved gas.
    pub fn liquid_fraction(&self, y: f64, p: f64, t: f64) -> Result<f64> {
        fraction("y", y)?;
        finite_pos("p", p)?;
        Ok(y * p / self.at(t)?)
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Nusselt film condensation
// ---------------------------------------------------------------------------------------------------------------------

// ---------------------------------------------------------------------------------------------------------------------
// 0-D relaxation cell
// ---------------------------------------------------------------------------------------------------------------------
