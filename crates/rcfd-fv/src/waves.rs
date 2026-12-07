//! Free-surface wave generation and absorption closures: linear (Airy) and second-order Stokes kinematics for
//! wave-inlet values and relaxation-zone / numerical-beach weights.
//!
//! Library only: the free-surface solver does not exist yet. Coordinates: `x` along propagation, `z` vertical with
//! `z = 0` the still-water level and the bed at `z = -h` (`h = f64::INFINITY` is deep water); `theta = k x - omega t + phi`.

use std::f64::consts::PI;

/// Result alias: errors are text naming the offending parameter.
pub type Result<T> = std::result::Result<T, String>;

fn pos(name: &str, v: f64) -> Result<()> {
    if v.is_finite() && v > 0.0 {
        Ok(())
    } else {
        Err(format!("{name} must be finite and > 0, got {v}"))
    }
}

/// Solve the finite-depth dispersion relation `omega^2 = g k tanh(k h)` for the wavenumber `k` (`h = INFINITY`: `omega^2/g`).
pub fn wavenumber(omega: f64, h: f64, g: f64) -> Result<f64> {
    pos("omega", omega)?;
    pos("g", g)?;
    if h.is_nan() || h <= 0.0 {
        return Err(format!("h must be > 0 (INFINITY for deep water), got {h}"));
    }
    let k_deep = omega * omega / g;
    if h.is_infinite() {
        return Ok(k_deep);
    }
    let mut k = k_deep / (omega * omega * h / g).tanh().sqrt();
    for _ in 0..100 {
        let th = (k * h).tanh();
        let f = g * k * th - omega * omega;
        if f.abs() <= 1e-14 * omega * omega {
            return Ok(k);
        }
        let sech2 = 1.0 - th * th;
        let df = g * th + g * k * h * sech2;
        let dk = f / df;
        k -= dk;
        if !(k.is_finite() && k > 0.0) {
            return Err(format!(
                "dispersion iteration left the domain for omega = {omega}, h = {h}"
            ));
        }
        if dk.abs() <= 1e-16 * k {
            return Ok(k);
        }
    }
    Err(format!(
        "dispersion iteration did not converge for omega = {omega}, h = {h}"
    ))
}

/// Smooth start-up ramp, 0 for `t <= 0`, exactly 1 for `t >= t_ramp`.
pub fn ramp(t: f64, t_ramp: f64) -> f64 {
    if t <= 0.0 {
        0.0
    } else if t >= t_ramp {
        1.0
    } else {
        0.5 * (1.0 - (PI * t / t_ramp).cos())
    }
}

/// Exact volume fraction of liquid in a cell `[z_c - dz/2, z_c + dz/2]` below the free surface at `eta`.
pub fn liquid_fraction(z_c: f64, dz: f64, eta: f64) -> f64 {
    ((eta - (z_c - 0.5 * dz)) / dz).clamp(0.0, 1.0)
}

/// A progressive wave of first (Airy) or second (Stokes) order.
#[derive(Debug, Clone, Copy)]
pub struct Wave {
    /// First-harmonic amplitude, m.
    pub a: f64,
    /// Angular frequency, rad/s.
    pub omega: f64,
    /// Wavenumber, rad/m (from the dispersion relation).
    pub k: f64,
    /// Still-water depth, m (INFINITY allowed).
    pub h: f64,
    /// Gravity, m/s^2.
    pub g: f64,
    /// Phase offset, rad.
    pub phase: f64,
    /// 1 = Airy, 2 = second-order Stokes.
    pub order: u8,
}

/// Depth-dependent factors, overflow-safe (`ez = e^{kz}`, `q = e^{-2kh}`).
struct Depth {
    c1: f64,
    s1: f64,
    cp: f64,
    c2: f64,
    s2: f64,
}

impl Wave {
    /// Build a wave from amplitude, angular frequency and depth.
    pub fn new(a: f64, omega: f64, h: f64, g: f64, phase: f64, order: u8) -> Result<Self> {
        if !a.is_finite() || a < 0.0 {
            return Err(format!("a must be finite and >= 0, got {a}"));
        }
        if !(order == 1 || order == 2) {
            return Err(format!("order must be 1 or 2, got {order}"));
        }
        if !phase.is_finite() {
            return Err(format!("phase must be finite, got {phase}"));
        }
        let k = wavenumber(omega, h, g)?;
        Ok(Self {
            a,
            omega,
            k,
            h,
            g,
            phase,
            order,
        })
    }

    /// Wavelength.
    pub fn wavelength(&self) -> f64 {
        2.0 * PI / self.k
    }
    /// Period.
    pub fn period(&self) -> f64 {
        2.0 * PI / self.omega
    }
    /// Energy density per unit area, `rho g a^2/2`.
    pub fn energy_density(&self, rho: f64) -> f64 {
        0.5 * rho * self.g * self.a * self.a
    }

    fn q(&self) -> f64 {
        if self.h.is_infinite() {
            0.0
        } else {
            (-2.0 * self.k * self.h).exp()
        }
    }

    /// Amplitude of the second harmonic of the elevation (0 for order 1).
    pub fn eta2(&self) -> f64 {
        if self.order < 2 {
            return 0.0;
        }
        let q = self.q();
        let ratio = 4.0 * (1.0 + q) * (2.0 * q + 0.5 * (1.0 + q * q)) / (1.0 - q).powi(3);
        0.25 * self.k * self.a * self.a * ratio
    }

    fn depth(&self, z: f64) -> Depth {
        let q = self.q();
        let ez = (self.k * z).exp();
        let inv = q / ez;
        let d1 = 1.0 - q;
        let d4 = d1.powi(4);
        let e2 = ez * ez;
        Depth {
            c1: (ez + inv) / d1,
            s1: (ez - inv) / d1,
            cp: (ez + inv) / (1.0 + q),
            c2: 8.0 * (e2 * q + q * q * q / e2) / d4,
            s2: 8.0 * (e2 * q - q * q * q / e2) / d4,
        }
    }

    fn theta(&self, x: f64, t: f64) -> f64 {
        self.k * x - self.omega * t + self.phase
    }

    fn two(&self) -> f64 {
        if self.order >= 2 {
            1.0
        } else {
            0.0
        }
    }

    /// Surface elevation.
    pub fn eta(&self, x: f64, t: f64) -> f64 {
        let th = self.theta(x, t);
        self.a * th.cos() + self.eta2() * (2.0 * th).cos()
    }
    /// `d eta/dt`.
    pub fn eta_t(&self, x: f64, t: f64) -> f64 {
        let th = self.theta(x, t);
        self.a * self.omega * th.sin() + 2.0 * self.omega * self.eta2() * (2.0 * th).sin()
    }
    /// Horizontal and vertical velocity `(u, w)`.
    pub fn velocity(&self, x: f64, z: f64, t: f64) -> (f64, f64) {
        let th = self.theta(x, t);
        let d = self.depth(z);
        let b = 0.75 * self.a * self.a * self.omega * self.k * self.two();
        (
            self.a * self.omega * d.c1 * th.cos() + b * d.c2 * (2.0 * th).cos(),
            self.a * self.omega * d.s1 * th.sin() + b * d.s2 * (2.0 * th).sin(),
        )
    }
    /// Velocity potential.
    pub fn potential(&self, x: f64, z: f64, t: f64) -> f64 {
        let th = self.theta(x, t);
        let d = self.depth(z);
        self.a * self.g / self.omega * d.cp * th.sin()
            + 0.375 * self.a * self.a * self.omega * d.c2 * (2.0 * th).sin() * self.two()
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Irregular waves
// ---------------------------------------------------------------------------------------------------------------------

/// `splitmix64` stream (reproducible, dependency free).
#[derive(Debug, Clone)]
pub struct SplitMix64(u64);

impl SplitMix64 {
    /// Seeded generator.
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }
    /// Next 64 random bits.
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

/// One spectral component.
#[derive(Debug, Clone, Copy)]
pub struct Component {
    /// Amplitude, m.
    pub a: f64,
    /// Angular frequency, rad/s.
    pub omega: f64,
    /// Wavenumber, rad/m.
    pub k: f64,
    /// Phase, rad, in `[0, 2 pi)`.
    pub phase: f64,
}

// ---------------------------------------------------------------------------------------------------------------------
// Relaxation zones
// ---------------------------------------------------------------------------------------------------------------------

/// Blending shape from the computed solution (weight 1) to the target (weight 0).
#[derive(Debug, Clone, Copy)]
pub enum Blend {
    /// `w = 1 - (exp(chi^p) - 1)/(e - 1)`.
    Exponential {
        /// Exponent.
        p: f64,
    },
    /// `w = (1 - chi)^n`.
    Polynomial {
        /// Order.
        n: f64,
    },
}

impl Blend {
    /// The usual exponential blending, `p = 3.5`.
    pub fn exponential() -> Self {
        Self::Exponential { p: 3.5 }
    }

    /// Weight of the computed solution at the zone coordinate `chi` (0 inner edge, 1 outer edge); exact at the ends.
    pub fn weight(&self, chi: f64) -> f64 {
        if chi.is_nan() || chi <= 0.0 {
            return 1.0;
        }
        if chi >= 1.0 {
            return 0.0;
        }
        match *self {
            Self::Exponential { p } => (1.0 - chi.powf(p).exp_m1() / (std::f64::consts::E - 1.0)).max(0.0),
            Self::Polynomial { n } => (1.0 - chi).powf(n),
        }
    }
}

/// Zone coordinate `chi in [0, 1]` of a point, 0 at `x_inner` and 1 at `x_outer` (either orientation), clamped.
pub fn zone_chi(x: f64, x_inner: f64, x_outer: f64) -> f64 {
    ((x - x_inner) / (x_outer - x_inner)).clamp(0.0, 1.0)
}

/// Relaxation blend `w computed + (1 - w) target`.
pub fn relax(w: f64, computed: f64, target: f64) -> f64 {
    w * computed + (1.0 - w) * target
}

// ---------------------------------------------------------------------------------------------------------------------
// 1-D linear shallow-water tank
// ---------------------------------------------------------------------------------------------------------------------
