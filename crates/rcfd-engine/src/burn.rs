//! How fast the charge burns: the Wiebe function, or the whole charge at one angle (ADR 1630, D5).

/// The burning of a charge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Burn {
    /// The share `1 - exp(-a z^exponent)` is burnt when the share `z` of `duration` has passed (NASA RP-1094, Eq. (I-101)).
    Wiebe {
        /// Angle at which burning starts, rad.
        start: f64,
        /// Angle over which it lasts, rad.
        duration: f64,
        /// Exponent of `z`, at least 1.
        exponent: f64,
        /// Share burnt at the end, which gives `a`; the rest stays unburnt. At most 0.9999.
        burnt: f64,
    },
    /// The whole charge at one angle, at constant volume.
    AtOnce {
        /// The angle, rad.
        angle: f64,
    },
}

impl Burn {
    /// First and last angle of burning, rad.
    pub fn span(&self) -> (f64, f64) {
        match *self {
            Burn::Wiebe { start, duration, .. } => (start, start + duration),
            Burn::AtOnce { angle } => (angle, angle),
        }
    }

    /// Refuse a burning without sense, by the name of the quantity.
    pub fn check(&self) -> Result<(), String> {
        if let Burn::Wiebe {
            duration,
            exponent,
            burnt,
            ..
        } = *self
        {
            if !(duration > 0.0 && duration.is_finite()) {
                return Err(format!("burn duration must be positive (got {duration})"));
            }
            if !(exponent >= 1.0 && exponent.is_finite()) {
                return Err(format!("burn exponent must be at least 1 (got {exponent})"));
            }
            if !(burnt > 0.0 && burnt <= 0.9999) {
                return Err(format!("burnt share must be above 0 and at most 0.9999 (got {burnt})"));
            }
        }
        Ok(())
    }

    /// Burning rate per unburnt mass at an angle inside [`Self::span`], 1/rad.
    pub(crate) fn rate(&self, angle: f64) -> f64 {
        match *self {
            Burn::Wiebe {
                start,
                duration,
                exponent,
                burnt,
            } => {
                let z = ((angle - start) / duration).clamp(0.0, 1.0);
                -(1.0 - burnt).ln() * exponent * z.powf(exponent - 1.0) / duration
            }
            Burn::AtOnce { .. } => 0.0,
        }
    }
}
