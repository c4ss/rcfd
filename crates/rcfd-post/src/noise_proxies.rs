//! Steady-RANS broadband noise SOURCE PROXIES.
//!
//! **These are not predictive of absolute sound levels.** They map quantities a steady RANS solution can supply
//! (k, epsilon, wall shear, surface pressure statistics modelled from them) onto the scaling laws of three source
//! mechanisms. Their constants are either taken from secondary sources (Proudman alpha) or left to the caller (Curle
//! correlation area and rate, trailing-edge constant). They are only meaningful for ranking designs against each
//! other at fixed assumptions, and even that needs validation (see `docs/acoustics.md`). Tests check identities
//! and scaling exponents only.

/// Error of the proxy functions; messages name the offending argument.
#[derive(Debug, Clone, PartialEq)]
pub struct ProxyError(pub String);

impl std::fmt::Display for ProxyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ProxyError {}

fn pos(name: &str, v: f64) -> Result<(), ProxyError> {
    if v.is_finite() && v > 0.0 {
        Ok(())
    } else {
        Err(ProxyError(format!("{name}: must be finite and positive (got {v})")))
    }
}

fn nonneg(name: &str, v: f64) -> Result<(), ProxyError> {
    if v.is_finite() && v >= 0.0 {
        Ok(())
    } else {
        Err(ProxyError(format!("{name}: must be finite and >= 0 (got {v})")))
    }
}

/// One surface patch of the Curle-type dipole proxy.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DipoleFace {
    /// Area, m^2.
    pub area: f64,
    /// Unit normal (direction of the force the pressure exerts on the fluid).
    pub normal: [f64; 3],
    /// RMS of the time derivative of the surface pressure, Pa/s (`2 pi f_c p'_rms` for a narrowband estimate).
    pub dpdt_rms: f64,
    /// Correlation area of the pressure fluctuation, m^2 (patches are statistically independent).
    pub corr_area: f64,
}

/// Trailing-edge scaling, `W = K rho0 u_t^5 L_e l_t / c0^2` (power ~ U^5, Ffowcs Williams and Hall 1970 exponent from a
/// secondary source; the constant `k_te` is uncalibrated and defaults to 1 so that only ratios are meaningful).
///
/// # Errors
///
/// When the input is invalid; the error says which value and why.
pub fn trailing_edge_power(k_te: f64, rho0: f64, u_t: f64, l_edge: f64, l_t: f64, c0: f64) -> Result<f64, ProxyError> {
    nonneg("k_te", k_te)?;
    pos("rho0", rho0)?;
    nonneg("u_t", u_t)?;
    nonneg("l_edge", l_edge)?;
    nonneg("l_t", l_t)?;
    pos("c0", c0)?;
    Ok(k_te * rho0 * u_t.powi(5) * l_edge * l_t / (c0 * c0))
}
