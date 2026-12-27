//! Gases with constant or temperature-dependent heat capacity and frozen composition (ADR 1630, D3).

/// Temperature at which every gas has the enthalpy zero, K.
pub const T_REF: f64 = 298.15;

/// A perfect gas whose heat capacity depends on the temperature alone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gas {
    r: f64,
    split: f64,
    /// Coefficients of `cp = c0 + c1 T + ... + c4 T^4` below and above `split`, J/(kg K).
    cp: [[f64; 5]; 2],
    /// What is added to the integral of `cp` in each range.
    offset: [f64; 2],
}

fn poly(c: &[f64; 5], t: f64) -> f64 {
    c[0] + t * (c[1] + t * (c[2] + t * (c[3] + t * c[4])))
}

fn integral(c: &[f64; 5], t: f64) -> f64 {
    t * (c[0] + t * (c[1] / 2.0 + t * (c[2] / 3.0 + t * (c[3] / 4.0 + t * c[4] / 5.0))))
}

/// The zero of an increasing function given with its slope, by Newton's method from `t`.
fn solve(mut t: f64, f: impl Fn(f64) -> (f64, f64)) -> f64 {
    for _ in 0..60 {
        let (v, slope) = f(t);
        let d = v / slope;
        t -= d;
        if !(d.abs() > 1e-13 * t.abs()) {
            break;
        }
    }
    t
}

impl Gas {
    /// A gas of gas constant `r` in J/(kg K) with one polynomial for `cp` in J/(kg K) below the temperature `split` and one
    /// above it. Refused where `cp` is not above `r` between 200 and 3500 K.
    pub fn new(r: f64, split: f64, below: [f64; 5], above: [f64; 5]) -> Result<Self, String> {
        if !(r > 0.0 && r.is_finite()) {
            return Err(format!("gas constant must be positive (got {r})"));
        }
        if !(split > T_REF && split.is_finite()) {
            return Err(format!(
                "split of the heat capacity must be above {T_REF} K (got {split})"
            ));
        }
        let low = -integral(&below, T_REF);
        let gas = Self {
            r,
            split,
            cp: [below, above],
            offset: [low, low + integral(&below, split) - integral(&above, split)],
        };
        for i in 20..=350 {
            let t = 10.0 * f64::from(i);
            if !(gas.cp(t) > r) {
                return Err(format!(
                    "heat capacity at {t} K must be above the gas constant (got {})",
                    gas.cp(t)
                ));
            }
        }
        Ok(gas)
    }

    /// A gas of constant properties.
    pub fn constant(gamma: f64, r: f64) -> Result<Self, String> {
        if !(gamma > 1.0 && gamma.is_finite()) {
            return Err(format!("gamma must be above 1 (got {gamma})"));
        }
        let c = [gamma / (gamma - 1.0) * r, 0.0, 0.0, 0.0, 0.0];
        Self::new(r, 1000.0, c, c)
    }

    /// This gas with the mass share `share` of `other` in it; both need the same `split`.
    pub fn mixed(&self, other: &Gas, share: f64) -> Result<Self, String> {
        if !(0.0..=1.0).contains(&share) {
            return Err(format!("share of a mixture must be between 0 and 1 (got {share})"));
        }
        if self.split != other.split {
            return Err(format!(
                "gases with ranges split at {} and {} K cannot mix",
                self.split, other.split
            ));
        }
        let mean = |a: f64, b: f64| (1.0 - share) * a + share * b;
        let coef = |k: usize| std::array::from_fn(|i| mean(self.cp[k][i], other.cp[k][i]));
        Self::new(mean(self.r, other.r), self.split, coef(0), coef(1))
    }

    fn range(&self, t: f64) -> usize {
        usize::from(t > self.split)
    }

    /// Gas constant, J/(kg K).
    pub fn r(&self) -> f64 {
        self.r
    }

    /// Heat capacity at constant pressure, J/(kg K).
    pub fn cp(&self, t: f64) -> f64 {
        poly(&self.cp[self.range(t)], t)
    }

    /// Enthalpy above that at [`T_REF`], J/kg.
    pub fn enthalpy(&self, t: f64) -> f64 {
        let k = self.range(t);
        integral(&self.cp[k], t) + self.offset[k]
    }

    /// Internal energy that belongs to [`Self::enthalpy`], J/kg.
    pub fn energy(&self, t: f64) -> f64 {
        self.enthalpy(t) - self.r * t
    }

    /// Temperature of the gas with the enthalpy `h`, K.
    pub fn temperature(&self, h: f64) -> f64 {
        solve(T_REF + h / self.cp(1000.0), |t| (self.enthalpy(t) - h, self.cp(t)))
    }

    /// Temperature of the gas with the internal energy `u`, K.
    pub fn temperature_of_energy(&self, u: f64) -> f64 {
        let cv = |t: f64| self.cp(t) - self.r;
        let start = T_REF + (u + self.r * T_REF) / cv(1000.0);
        solve(start, |t| (self.energy(t) - u, cv(t)))
    }
}
