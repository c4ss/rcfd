//! One closed cylinder over the crank angle: two gas zones with one pressure, burning and wall heat (ADR 1630, D4 and D7).

use crate::burn::Burn;
use crate::gas::{Gas, T_REF};
use crate::geometry::Cylinder;
use crate::wall::Wall;

/// A cylinder between the closing of one valve and the opening of the next.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClosedCycle {
    /// The cylinder.
    pub cylinder: Cylinder,
    /// Crank speed, rad/s.
    pub speed: f64,
    /// The charge before it burns, with what is left of the last cycle.
    pub unburnt: Gas,
    /// What it burns to.
    pub burnt: Gas,
    /// Heat set free per kg of charge burnt, at constant pressure and 298.15 K, J/kg.
    pub heat: f64,
    /// The burning; none for a cylinder that is only turned.
    pub burn: Option<Burn>,
    /// The wall; none for one that takes no heat.
    pub wall: Option<Wall>,
    /// First and last angle, rad; 0 is the top dead centre of combustion.
    pub angles: (f64, f64),
    /// Pressure in Pa and temperature in K at the first angle.
    pub start: (f64, f64),
    /// Largest step, rad.
    pub step: f64,
}

/// One zone of the gas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Zone {
    /// Mass, kg.
    pub mass: f64,
    /// Temperature, K; none while the zone is empty.
    pub temperature: Option<f64>,
}

/// The cylinder at one angle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    /// Crank angle, rad.
    pub angle: f64,
    /// Volume, m3.
    pub volume: f64,
    /// Pressure, Pa.
    pub pressure: f64,
    /// The unburnt zone.
    pub unburnt: Zone,
    /// The burnt zone.
    pub burnt: Zone,
    /// Work on the piston since the first angle, J.
    pub work: f64,
    /// Heat to the wall since the first angle, J.
    pub wall_heat: f64,
}

/// The result: every step of the calculation. Calculated, not measured.
#[derive(Clone, Debug, PartialEq)]
pub struct Trace {
    /// The cylinder at the end of every step, from the first angle on.
    pub points: Vec<Point>,
    /// Heat set free, J.
    pub heat_released: f64,
}

impl Trace {
    /// Work on the piston, J.
    pub fn work(&self) -> f64 {
        self.points.last().map_or(0.0, |p| p.work)
    }

    /// Heat to the wall, J.
    pub fn wall_heat(&self) -> f64 {
        self.points.last().map_or(0.0, |p| p.wall_heat)
    }

    /// Work over heat set free.
    pub fn efficiency(&self) -> f64 {
        self.work() / self.heat_released
    }

    /// Highest pressure in Pa and its angle in rad.
    pub fn peak_pressure(&self) -> (f64, f64) {
        self.points.iter().fold((0.0, 0.0), |best, p| {
            if p.pressure > best.0 {
                (p.pressure, p.angle)
            } else {
                best
            }
        })
    }
}

/// Unburnt and burnt mass, their enthalpies, work, wall heat.
type State = [f64; 6];

/// What follows from the state at an angle.
struct Local {
    volume: f64,
    pressure: f64,
    t: [f64; 2],
}

impl ClosedCycle {
    /// Refuse input without sense, by the name of the quantity.
    pub fn check(&self) -> Result<(), String> {
        self.cylinder.check()?;
        for (name, v) in [
            ("speed", self.speed),
            ("step", self.step),
            ("start pressure", self.start.0),
            ("start temperature", self.start.1),
        ] {
            if !(v > 0.0 && v.is_finite()) {
                return Err(format!("{name} must be positive (got {v})"));
            }
        }
        if !(self.heat >= 0.0 && self.heat.is_finite()) {
            return Err(format!("heat must not be negative (got {})", self.heat));
        }
        let (first, last) = self.angles;
        if !(first < last && first.is_finite() && last.is_finite()) {
            return Err(format!(
                "the first angle must be before the last (got {first} and {last})"
            ));
        }
        if let Some(wall) = &self.wall {
            wall.check()?;
        }
        if let Some(burn) = &self.burn {
            burn.check()?;
            let (a, b) = burn.span();
            if !(a >= first && b <= last) {
                return Err(format!(
                    "burning from {a} to {b} is not inside the closed part, {first} to {last}"
                ));
            }
        }
        Ok(())
    }

    /// Follow the gas from the first angle to the last.
    pub fn run(&self) -> Result<Trace, String> {
        self.check()?;
        let (first, last) = self.angles;
        let (p, t) = self.start;
        let mass = p * self.cylinder.volume(first) / (self.unburnt.r() * t);
        let mut y: State = [mass, 0.0, mass * self.unburnt.enthalpy(t), 0.0, 0.0, 0.0];
        let mut points = vec![self.point(first, &y)];
        let (from, to) = self.burn.map_or((last, last), |b| b.span());
        for (a, b, burning) in [(first, from, false), (from, to, true), (to, last, false)] {
            if burning && matches!(self.burn, Some(Burn::AtOnce { .. })) {
                y = self.burn_at_once(a, &y);
                points.push(self.point(a, &y));
            }
            if !(b > a) {
                continue;
            }
            let steps = (((b - a) / self.step) - 1e-9).ceil().max(1.0);
            let angle = |i: f64| if i == steps { b } else { a + (b - a) * (i / steps) };
            for i in 0..steps as usize {
                let (t0, t1) = (angle(i as f64), angle(i as f64 + 1.0));
                y = self.advance(t0, t1, &y, burning);
                let point = self.point(t1, &y);
                if !(point.pressure > 0.0 && point.pressure.is_finite()) {
                    return Err(format!("the calculation broke down at {:.2} degrees", t1.to_degrees()));
                }
                points.push(point);
            }
        }
        Ok(Trace {
            points,
            heat_released: self.heat * y[1],
        })
    }

    /// The whole charge burns at constant volume: the energy of the gas grows by the heat.
    fn burn_at_once(&self, angle: f64, y: &State) -> State {
        let now = self.local(angle, y);
        let energy = y[2] - now.pressure * now.volume + self.heat * y[0];
        let t = self.burnt.temperature_of_energy(energy / y[0]);
        [0.0, y[0], 0.0, y[0] * self.burnt.enthalpy(t), y[4], y[5]]
    }

    fn local(&self, angle: f64, y: &State) -> Local {
        // an empty zone enters every sum with the mass 0, so its temperature only has to be a number
        let tu = if y[0] > 0.0 {
            self.unburnt.temperature(y[2] / y[0])
        } else {
            T_REF
        };
        let tb = if y[1] > 0.0 {
            self.burnt.temperature(y[3] / y[1])
        } else {
            self.burnt.temperature(self.unburnt.enthalpy(tu) + self.heat)
        };
        let volume = self.cylinder.volume(angle);
        Local {
            volume,
            pressure: (y[0] * self.unburnt.r() * tu + y[1] * self.burnt.r() * tb) / volume,
            t: [tu, tb],
        }
    }

    fn point(&self, angle: f64, y: &State) -> Point {
        let now = self.local(angle, y);
        let zone = |i: usize| Zone {
            mass: y[i],
            temperature: (y[i] > 0.0).then_some(now.t[i]),
        };
        Point {
            angle,
            volume: now.volume,
            pressure: now.pressure,
            unburnt: zone(0),
            burnt: zone(1),
            work: y[4],
            wall_heat: y[5],
        }
    }

    /// Change of the state with the angle (ADR 1630, D4).
    fn rates(&self, angle: f64, y: &State, burning: bool) -> State {
        let Local {
            volume,
            pressure: p,
            t: [tu, tb],
        } = self.local(angle, y);
        let (ru, rb) = (self.unburnt.r(), self.burnt.r());
        let (vu, vb) = (y[0] * ru * tu / p, y[1] * rb * tb / p);
        let (ku, kb) = (ru / self.unburnt.cp(tu), rb / self.burnt.cp(tb));
        let (hu, hb) = (self.unburnt.enthalpy(tu), self.burnt.enthalpy(tb));
        let dv = self.cylinder.volume_rate(angle);
        let dm = match &self.burn {
            Some(burn) if burning => y[0] * burn.rate(angle),
            _ => 0.0,
        };
        let [qu, qb] = self.wall.map_or([0.0; 2], |w| {
            let v = self.cylinder.mean_piston_speed(self.speed);
            let area = self.cylinder.wall_area(angle) / (y[0] + y[1]) / self.speed;
            [(y[0], tu), (y[1], tb)].map(|(m, t)| w.coefficient(v, p, t) * area * m * (t - w.temperature))
        });
        let gain = (hu + self.heat - hb) * dm - qb;
        let dp = (-p * dv - ku * qu + kb * gain + (rb * tb - ru * tu) * dm) / (volume - ku * vu - kb * vb);
        [
            -dm,
            dm,
            vu * dp - hu * dm - qu,
            vb * dp + (hu + self.heat) * dm - qb,
            p * dv,
            qu + qb,
        ]
    }

    /// One step of the classical Runge-Kutta scheme of order 4.
    fn advance(&self, t0: f64, t1: f64, y: &State, burning: bool) -> State {
        let h = t1 - t0;
        let mid = t0 + h / 2.0;
        let add = |k: &State, f: f64| -> State { std::array::from_fn(|i| y[i] + f * k[i]) };
        let k1 = self.rates(t0, y, burning);
        let k2 = self.rates(mid, &add(&k1, h / 2.0), burning);
        let k3 = self.rates(mid, &add(&k2, h / 2.0), burning);
        let k4 = self.rates(t1, &add(&k3, h), burning);
        std::array::from_fn(|i| y[i] + h / 6.0 * (k1[i] + 2.0 * (k2[i] + k3[i]) + k4[i]))
    }
}
