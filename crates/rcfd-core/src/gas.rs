//! Gases with constant or temperature-dependent heat capacity and frozen composition, and their mixtures: one description for
//! the cylinders and the pipes of an engine (D3 of ADR 1630, D1 of ADR 1641).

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

fn slope(c: &[f64; 5], t: f64) -> f64 {
    c[1] + t * (2.0 * c[2] + t * (3.0 * c[3] + t * 4.0 * c[4]))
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
        if d.is_nan() || d.abs() <= 1e-13 * t.abs() {
            break;
        }
    }
    t
}

/// The enthalpy of a gas near a temperature: `h = cp T + shift`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tangent {
    /// Heat capacity at constant pressure there, J/(kg K).
    pub cp: f64,
    /// `h - cp T` there, J/kg; the same number belongs to the internal energy with `cp - r`.
    pub shift: f64,
    /// Change of `cp` with temperature there, J/(kg K2).
    pub slope: f64,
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
            if gas.cp(t).is_nan() || gas.cp(t) <= r {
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

    /// This gas with its enthalpy zero at the temperature `t`, 0 K included, in place of [`T_REF`].
    pub fn counted_from(mut self, t: f64) -> Self {
        let zero = self.enthalpy(t);
        // one polynomial for both ranges has one offset, without the rounding of the step at `split`
        let above = usize::from(self.cp[0] != self.cp[1]);
        self.offset = [self.offset[0] - zero, self.offset[above] - zero];
        self
    }

    /// Add `share` times the properties of `other`.
    fn add(&mut self, share: f64, other: &Gas) {
        self.r += share * other.r;
        for k in 0..2 {
            self.offset[k] += share * other.offset[k];
            for (a, b) in self.cp[k].iter_mut().zip(&other.cp[k]) {
                *a += share * b;
            }
        }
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

    /// Heat capacity and enthalpy near `t`.
    pub fn tangent(&self, t: f64) -> Tangent {
        let k = self.range(t);
        let cp = poly(&self.cp[k], t);
        Tangent {
            cp,
            shift: integral(&self.cp[k], t) - cp * t + self.offset[k],
            slope: slope(&self.cp[k], t),
        }
    }

    /// Speed of sound, m/s.
    pub fn sound_speed(&self, t: f64) -> f64 {
        let cp = self.cp(t);
        (cp / (cp - self.r) * self.r * t).sqrt()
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

/// Gases that mix by mass. The first is the carrier; the others belong to the carried mass fractions `y`, in the same order.
/// In an engine the carrier is the fresh charge and `y[0]` the burnt gas.
#[derive(Clone, Debug, PartialEq)]
pub struct Mixture {
    parts: Vec<Gas>,
}

impl From<Gas> for Mixture {
    /// One gas, whatever species it carries.
    fn from(gas: Gas) -> Self {
        Self { parts: vec![gas] }
    }
}

impl Mixture {
    /// From the carrier and the gas of each carried species; all need the same `split` and the same zero of the enthalpy.
    pub fn new(carrier: Gas, species: &[Gas]) -> Result<Self, String> {
        if let Some(other) = species.iter().find(|g| g.split != carrier.split) {
            return Err(format!(
                "gases with ranges split at {} and {} K cannot mix",
                carrier.split, other.split
            ));
        }
        let mut parts = vec![carrier];
        parts.extend_from_slice(species);
        Ok(Self { parts })
    }

    /// The gases, the carrier first.
    pub fn parts(&self) -> &[Gas] {
        &self.parts
    }

    /// True if this many carried mass fractions describe the mixture: one for each gas after the carrier, or any number where
    /// the carrier is the only gas.
    pub fn fits(&self, species: usize) -> bool {
        self.parts.len() == 1 || self.parts.len() == species + 1
    }

    /// The gas at the mass fractions `y`. Not checked: a mean of valid gases is valid.
    pub fn at(&self, y: &[f64]) -> Gas {
        let first = &self.parts[0];
        if self.parts.len() == 1 {
            return *first;
        }
        let mut sum = Gas {
            r: 0.0,
            split: first.split,
            cp: [[0.0; 5]; 2],
            offset: [0.0; 2],
        };
        sum.add(1.0 - y.iter().sum::<f64>(), first);
        for (gas, y) in self.parts[1..].iter().zip(y) {
            sum.add(*y, gas);
        }
        sum
    }

    /// Gas constant at the mass fractions `y`, J/(kg K).
    pub fn r(&self, y: &[f64]) -> f64 {
        let first = self.parts[0].r;
        if self.parts.len() == 1 {
            return first;
        }
        let others = self.parts[1..].iter().zip(y);
        (1.0 - y.iter().sum::<f64>()) * first + others.map(|(g, y)| y * g.r).sum::<f64>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn relative(a: f64, b: f64) -> f64 {
        (a / b - 1.0).abs()
    }

    fn gases() -> [Gas; 2] {
        [
            Gas::new(
                288.0,
                1000.0,
                [950.0, 0.2, 0.0, 0.0, 0.0],
                [1000.0, 0.15, 0.0, 0.0, 0.0],
            )
            .unwrap(),
            Gas::new(
                287.0,
                1000.0,
                [980.0, 0.3, -4e-5, 0.0, 0.0],
                [1100.0, 0.2, -6e-5, 1e-8, -1e-12],
            )
            .unwrap(),
        ]
    }

    #[test]
    fn the_tangent_belongs_to_the_enthalpy() {
        for g in gases() {
            for t in [250.0, 700.0, 1000.0, 1300.0] {
                let a = g.tangent(t);
                assert_eq!(a.cp, g.cp(t));
                assert!(relative(a.cp * t + a.shift + 1e6, g.enthalpy(t) + 1e6) <= 1e-14);
                let d = 1e-2;
                // one-sided at the split, where the lower range still holds
                let below = (g.cp(t) - g.cp(t - d)) / d;
                assert!((a.slope - below).abs() <= 1e-5, "{} {below}", a.slope);
                assert!(relative(g.temperature(g.enthalpy(t)), t) <= 1e-12);
                assert!(relative(g.temperature_of_energy(g.energy(t)), t) <= 1e-12);
            }
        }
    }

    #[test]
    fn a_mixture_is_the_mean_by_mass() {
        let [a, b] = gases();
        let both = Mixture::new(a, &[b]).unwrap();
        let (one, two) = (both.at(&[0.3]), a.mixed(&b, 0.3).unwrap());
        assert!(relative(both.r(&[0.3]), two.r()) <= 1e-15);
        for t in [300.0, 900.0, 1500.0] {
            assert!(relative(one.cp(t), two.cp(t)) <= 1e-14);
            assert!(relative(one.enthalpy(t) + 1e6, two.enthalpy(t) + 1e6) <= 1e-14);
        }
        assert!(both.fits(1) && !both.fits(0) && !both.fits(2));
        assert!(Mixture::from(a).fits(3));
        let other = Gas::new(287.0, 900.0, [1000.0, 0.0, 0.0, 0.0, 0.0], [1000.0, 0.0, 0.0, 0.0, 0.0]).unwrap();
        assert!(Mixture::new(a, &[other]).is_err());
    }

    #[test]
    fn a_constant_gas_counted_from_zero_has_the_enthalpy_cp_t() {
        let g = Gas::constant(1.4, 287.05).unwrap().counted_from(0.0);
        for t in [100.0, 298.15, 1000.0, 1700.0] {
            assert_eq!(g.enthalpy(t), g.cp(t) * t);
            assert_eq!(g.tangent(t).shift, 0.0);
            assert!(relative(g.sound_speed(t), (1.4 * 287.05 * t).sqrt()) <= 1e-14);
        }
        let [a, _] = gases();
        assert!(a.counted_from(500.0).enthalpy(500.0).abs() <= 1e-9);
    }
}
