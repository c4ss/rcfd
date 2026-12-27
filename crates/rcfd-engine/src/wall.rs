//! Heat from the gas to the cylinder wall (ADR 1630, D6).

/// Constant of Eichelberg's form in SI units, W/(m2 K) over (m/s)^(1/3) (Pa K)^(1/2): the 1.250427e-5 of NASA RP-1094, p. 159,
/// read as cal/(cm2 s K) with cm/s and atm.
pub const EICHELBERG: f64 = 7.629e-3;

/// The wall and its heat transfer coefficient `constant + eichelberg v^(1/3) (p T)^(1/2)`, two of the four terms of NASA
/// RP-1094, Eq. (I-105), with `v` the mean piston speed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wall {
    /// Temperature of the wall, K.
    pub temperature: f64,
    /// Constant part of the coefficient, W/(m2 K).
    pub constant: f64,
    /// Factor of the second term, usually [`EICHELBERG`].
    pub eichelberg: f64,
}

impl Wall {
    /// A wall with Eichelberg's coefficient.
    pub fn eichelberg(temperature: f64) -> Self {
        Self {
            temperature,
            constant: 0.0,
            eichelberg: EICHELBERG,
        }
    }

    /// Refuse a wall without sense, by the name of the quantity.
    pub fn check(&self) -> Result<(), String> {
        if !(self.temperature > 0.0 && self.temperature.is_finite()) {
            return Err(format!("wall temperature must be positive (got {})", self.temperature));
        }
        for (name, v) in [
            ("constant coefficient", self.constant),
            ("Eichelberg factor", self.eichelberg),
        ] {
            if !(v >= 0.0 && v.is_finite()) {
                return Err(format!("{name} must not be negative (got {v})"));
            }
        }
        Ok(())
    }

    /// Heat transfer coefficient at a mean piston speed in m/s, a pressure in Pa and a gas temperature in K, W/(m2 K).
    pub fn coefficient(&self, piston_speed: f64, pressure: f64, temperature: f64) -> f64 {
        self.constant + self.eichelberg * piston_speed.cbrt() * (pressure * temperature).sqrt()
    }
}
