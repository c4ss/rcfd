//! Slider-crank geometry: volume and wall area of a cylinder over the crank angle (ADR 1630, D2).

use std::f64::consts::PI;

/// A cylinder with its crank. Angle 0 is a top dead centre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cylinder {
    /// Bore, m.
    pub bore: f64,
    /// Stroke, m.
    pub stroke: f64,
    /// Length of the connecting rod between its centres, m.
    pub rod: f64,
    /// Largest over smallest volume.
    pub compression: f64,
    /// Area of the piston crown and the head together, m2.
    pub crown_area: f64,
}

impl Cylinder {
    /// A cylinder whose crown and head are flat discs.
    pub fn new(bore: f64, stroke: f64, rod: f64, compression: f64) -> Result<Self, String> {
        let c = Self {
            bore,
            stroke,
            rod,
            compression,
            crown_area: PI * bore * bore / 2.0,
        };
        c.check()?;
        Ok(c)
    }

    /// Refuse a cylinder that cannot exist, by the name of the quantity.
    pub fn check(&self) -> Result<(), String> {
        for (name, v) in [
            ("bore", self.bore),
            ("stroke", self.stroke),
            ("crown_area", self.crown_area),
        ] {
            if !(v > 0.0 && v.is_finite()) {
                return Err(format!("{name} must be positive (got {v})"));
            }
        }
        if !(self.rod > self.stroke / 2.0 && self.rod.is_finite()) {
            return Err(format!("rod must be longer than half the stroke (got {})", self.rod));
        }
        if !(self.compression > 1.0 && self.compression.is_finite()) {
            return Err(format!("compression must be above 1 (got {})", self.compression));
        }
        Ok(())
    }

    fn piston_area(&self) -> f64 {
        PI * self.bore * self.bore / 4.0
    }

    /// Swept volume, m3.
    pub fn displacement(&self) -> f64 {
        self.piston_area() * self.stroke
    }

    /// Volume at top dead centre, m3.
    pub fn clearance(&self) -> f64 {
        self.displacement() / (self.compression - 1.0)
    }

    /// Way of the piston from top dead centre, m; without the difference of nearly equal numbers there.
    pub fn travel(&self, angle: f64) -> f64 {
        let a = self.stroke / 2.0;
        let (s, half) = (a * angle.sin(), (angle / 2.0).sin());
        2.0 * a * half * half + s * s / (self.rod + (self.rod * self.rod - s * s).sqrt())
    }

    /// Volume, m3.
    pub fn volume(&self, angle: f64) -> f64 {
        self.clearance() + self.piston_area() * self.travel(angle)
    }

    /// Change of the volume with the angle, m3/rad.
    pub fn volume_rate(&self, angle: f64) -> f64 {
        let a = self.stroke / 2.0;
        let (sin, cos) = angle.sin_cos();
        let s = a * sin;
        self.piston_area() * (s + s * a * cos / (self.rod * self.rod - s * s).sqrt())
    }

    /// Wall that touches the gas, m2.
    pub fn wall_area(&self, angle: f64) -> f64 {
        self.crown_area + PI * self.bore * self.travel(angle)
    }

    /// Mean piston speed at the crank speed `speed` in rad/s, m/s.
    pub fn mean_piston_speed(&self, speed: f64) -> f64 {
        self.stroke * speed / PI
    }
}
