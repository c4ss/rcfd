//! Inertia forces, rocking moments and torque of a row of 1 to 6 cylinders over the crank angle (F-1528, ADR 1633).
//!
//! Constant speed, rigid parts, the rod split into a reciprocating and a rotating mass; friction and gravity are left out.
//! The crank angle `theta` runs over one cycle of `4 pi`; cylinder `k` has its own angle `theta - firing_angle`, 0 at its top
//! dead centre of combustion.

use std::f64::consts::PI;

/// One cycle of a four-stroke engine, radians.
pub const CYCLE: f64 = 4.0 * PI;

/// One cylinder and its throw.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cylinder {
    /// Place along the crankshaft, m. The rocking moments are about place 0.
    pub place: f64,
    /// Crank angle at which it fires, in `[0, 4 pi)`. Its throw trails by this angle modulo `2 pi`.
    pub firing_angle: f64,
    /// Piston, pin and the upper share of the rod, kg.
    pub reciprocating_mass: f64,
    /// Net unbalanced mass at the crank pin, kg: pin and lower share of the rod less the counterweights, so it may be negative.
    pub rotating_mass: f64,
}

/// A row of cylinders on one crankshaft.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    crank_radius: f64,
    rod_length: f64,
    piston_area: f64,
    cylinders: Vec<Cylinder>,
}

/// What the moving parts do to the engine block, N and N m: `[along the cylinders, across them]`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shake {
    /// Inertia force, positive from the crank to the head.
    pub force: [f64; 2],
    /// The same forces times their place along the crankshaft.
    pub moment: [f64; 2],
}

/// Torque on the crankshaft, N m, positive in the direction of rotation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Torque {
    /// From the gas pressure.
    pub gas: f64,
    /// From the reciprocating masses; its mean over a cycle is zero.
    pub inertia: f64,
}

/// Evenly spaced firing angles by cylinder, for a firing order of the cylinder numbers from 1, such as `[1, 3, 2]`.
pub fn even_firing(order: &[usize]) -> Result<Vec<f64>, String> {
    let n = order.len();
    let mut angles = vec![None; n];
    for (i, &number) in order.iter().enumerate() {
        match number.checked_sub(1).and_then(|k| angles.get_mut(k)) {
            Some(a @ None) => *a = Some(CYCLE * i as f64 / n as f64),
            _ => {
                return Err(format!(
                    "firing order {order:?} does not name each cylinder from 1 to {n} once"
                ))
            }
        }
    }
    Ok(angles.into_iter().flatten().collect())
}

impl Row {
    /// `crank_radius` is half the stroke; all lengths in m.
    pub fn new(crank_radius: f64, rod_length: f64, bore: f64, cylinders: Vec<Cylinder>) -> Result<Self, String> {
        if !(1..=6).contains(&cylinders.len()) {
            return Err(format!("{} cylinders; 1 to 6 are possible", cylinders.len()));
        }
        if !(crank_radius > 0.0 && rod_length > crank_radius && rod_length.is_finite()) {
            return Err(format!(
                "rod length {rod_length} must be larger than crank radius {crank_radius}, and that larger than 0"
            ));
        }
        if !(bore > 0.0 && bore.is_finite()) {
            return Err(format!("bore {bore} must be larger than 0"));
        }
        for (k, c) in cylinders.iter().enumerate() {
            let bad = |what: &str, v: f64| Err(format!("cylinder {}: {what} {v}", k + 1));
            if !c.place.is_finite() {
                return bad("place", c.place);
            }
            if !(0.0..CYCLE).contains(&c.firing_angle) {
                return bad("firing angle outside 0 to 4 pi:", c.firing_angle);
            }
            if !(c.reciprocating_mass >= 0.0 && c.reciprocating_mass.is_finite()) {
                return bad("reciprocating mass", c.reciprocating_mass);
            }
            if !c.rotating_mass.is_finite() {
                return bad("rotating mass", c.rotating_mass);
            }
        }
        Ok(Row {
            crank_radius,
            rod_length,
            piston_area: PI * bore * bore / 4.0,
            cylinders,
        })
    }

    /// The cylinders.
    pub fn cylinders(&self) -> &[Cylinder] {
        &self.cylinders
    }

    /// First and second derivative of the piston's height above the crank axis by its crank angle `t`, m.
    fn motion(&self, t: f64) -> (f64, f64) {
        let (sin, cos) = t.sin_cos();
        let r2 = self.crank_radius * self.crank_radius;
        let q = (self.rod_length * self.rod_length - r2 * sin * sin).sqrt();
        let first = -self.crank_radius * sin - r2 * sin * cos / q;
        let second =
            -self.crank_radius * cos - r2 * (cos * cos - sin * sin) / q - (r2 * sin * cos).powi(2) / (q * q * q);
        (first, second)
    }

    /// Inertia forces and rocking moments at the crank angle `theta` and the speed `speed`, rad/s.
    pub fn shake(&self, speed: f64, theta: f64) -> Shake {
        let mut out = Shake {
            force: [0.0; 2],
            moment: [0.0; 2],
        };
        for c in &self.cylinders {
            let t = theta - c.firing_angle;
            let (sin, cos) = t.sin_cos();
            let rotating = c.rotating_mass * self.crank_radius;
            let along = (rotating * cos - c.reciprocating_mass * self.motion(t).1) * speed * speed;
            let across = rotating * sin * speed * speed;
            for (i, f) in [along, across].into_iter().enumerate() {
                out.force[i] += f;
                out.moment[i] += f * c.place;
            }
        }
        out
    }

    /// Torque at the crank angle `theta` and the speed `speed`, rad/s. `pressure(k, t)` is the pressure in cylinder `k` (from 0)
    /// above that of the crankcase, Pa, at its own angle `t` in `[0, 4 pi)`.
    pub fn torque(&self, speed: f64, theta: f64, pressure: impl Fn(usize, f64) -> f64) -> Torque {
        let mut out = Torque { gas: 0.0, inertia: 0.0 };
        for (k, c) in self.cylinders.iter().enumerate() {
            let t = theta - c.firing_angle;
            let (first, second) = self.motion(t);
            // a tiny negative angle rounds up to the whole cycle
            let own = Some(t.rem_euclid(CYCLE)).filter(|t| *t < CYCLE).unwrap_or(0.0);
            out.gas -= pressure(k, own) * self.piston_area * first;
            out.inertia -= c.reciprocating_mass * speed * speed * first * second;
        }
        out
    }
}

/// `n` values of `f` at evenly spaced crank angles of one cycle, from 0.
pub fn over_cycle(n: usize, f: impl Fn(f64) -> f64) -> Vec<f64> {
    (0..n).map(|i| f(CYCLE * i as f64 / n as f64)).collect()
}

/// Mean of evenly spaced values.
pub fn mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len() as f64
}

/// Cosine and sine part of the order `half_orders / 2` (events per revolution) of values from [`over_cycle`]. The amplitude is
/// their root sum of squares. Needs more than `2 * half_orders` values; `half_orders` is at least 1.
pub fn order(values: &[f64], half_orders: usize) -> [f64; 2] {
    let n = values.len();
    let mut sum = [0.0; 2];
    for (i, v) in values.iter().enumerate() {
        // the index modulo n keeps the angle small and so exact
        let (sin, cos) = (2.0 * PI * ((i * half_orders) % n) as f64 / n as f64).sin_cos();
        sum[0] += v * cos;
        sum[1] += v * sin;
    }
    sum.map(|s| 2.0 * s / n as f64)
}
