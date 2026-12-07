//! High-cycle fatigue: stress-life curves, mean-stress corrections, counting, damage.
//!
//! * Curves (D1): [`SnCurve`], Basquin `sigma_a = sigma_f (2 N)^b` (so `N = (sigma_a/sigma_f)^(1/b)/2`), a power law
//!   `N = c S^-m`, or a table interpolated in log-log, each with an optional endurance limit.
//! * Mean stress (D2): [`MeanStressCorrection`] of a [`MeanStress`] kind, Goodman `sigma_a/(1 - sigma_m/sigma_u)`, Gerber
//!   `sigma_a/(1 - (sigma_m/sigma_u)^2)`, Soderberg `sigma_a/(1 - sigma_m/sigma_y)`; a mean at or above the strength is refused;
//!   a compressive mean gets no credit unless asked. [`safety_factor`] on the whole stress against a design life.
//! * Equivalent stresses (D2): [`harmonic_von_mises_amplitude`] (the closed-form maximum over the phase of the von Mises stress
//!   of `Re((A + i B) e^{i w t})`), [`harmonic_max_principal`], [`signed_von_mises`], [`equivalent_history`].
//! * Fields (D3): [`FatigueSpec`], [`PointFatigue`], [`FatigueField`] (life, damage per cycle and per second, safety factor at
//!   every point of a mean and a harmonic stress field).
//! * Counting (D4): [`turning_points`], [`rainflow`] (the four-point closing of hysteresis loops; residue reported),
//!   [`rainflow_periodic`] (rotated to the turning point of largest modulus; no residue), [`miner`] (Palmgren-Miner sum).
//! * Narrow band (D5): [`narrow_band_damage_rate`] `nu0 (sqrt 2 s)^m Gamma(1 + m/2)/c`, [`gamma`], [`ln_gamma`].
//!
//! Voigt order xx, yy, zz, xy, yz, zx with tensor shear (as [`crate::recover`]). Every loop is sequential in a fixed order.

use crate::error::invalid;
use crate::error::{FemError, Result};
use crate::recover::{principal, von_mises};
use rcfd_core::vec3::Vec3;

// ------------------------------------------------------------------------------------------------------------- curves

/// A stress-life curve (Basquin's law): the life in cycles of a fully reversed stress amplitude.
#[derive(Debug, Clone, PartialEq)]
pub struct SnCurve {
    sigma_f: f64,
    b: f64,
    endurance: Option<f64>,
}

const CURVE: &str = "stress-life curve";

fn positive(key: &'static str, name: &str, x: f64) -> Result<()> {
    if x.is_finite() && x > 0.0 {
        Ok(())
    } else {
        Err(invalid(key, format!("{name} {x:e} must be finite and positive")))
    }
}

impl SnCurve {
    /// Basquin's curve `sigma_a = sigma_f (2 N)^b`: `sigma_f > 0` the fatigue strength coefficient, `b < 0` the exponent.
    pub fn basquin(sigma_f: f64, b: f64) -> Result<SnCurve> {
        positive(CURVE, "fatigue strength coefficient", sigma_f)?;
        if !(b.is_finite() && b < 0.0) {
            return Err(invalid(
                CURVE,
                format!("Basquin exponent {b:e} must be finite and negative"),
            ));
        }
        Ok(SnCurve {
            sigma_f,
            b,
            endurance: None,
        })
    }

    /// The same curve with an endurance limit: an amplitude at or below `sigma_e` has an infinite life.
    pub fn with_endurance(mut self, sigma_e: f64) -> Result<SnCurve> {
        positive(CURVE, "endurance limit", sigma_e)?;
        self.endurance = Some(sigma_e);
        Ok(self)
    }

    /// The endurance limit, if any.
    pub fn endurance(&self) -> Option<f64> {
        self.endurance
    }

    /// The life in cycles of a fully reversed amplitude `s >= 0`; `f64::INFINITY` at zero or at or below the endurance limit.
    pub fn life(&self, s: f64) -> Result<f64> {
        if !(s.is_finite() && s >= 0.0) {
            return Err(invalid(CURVE, format!("amplitude {s:e} must be finite and >= 0")));
        }
        if s == 0.0 || self.endurance.is_some_and(|e| s <= e) {
            return Ok(f64::INFINITY);
        }
        Ok((s / self.sigma_f).powf(1.0 / self.b) / 2.0)
    }

    /// The amplitude whose life is `n` cycles (the inverse of [`SnCurve::life`]), not below the endurance limit.
    pub fn strength_at(&self, n: f64) -> Result<f64> {
        positive(CURVE, "life", n)?;
        let s = self.sigma_f * (2.0 * n).powf(self.b);
        Ok(match self.endurance {
            Some(e) => s.max(e),
            None => s,
        })
    }

    /// The power law `(m, c)` of `N = c S^-m` of a Basquin or power curve without an endurance limit (Basquin: `m = -1/b`,
    /// `c = sigma_f^m/2`); `None` for a table or with an endurance limit.
    pub fn power_law(&self) -> Option<(f64, f64)> {
        if self.endurance.is_some() {
            return None;
        }
        let m = -1.0 / self.b;
        Some((m, self.sigma_f.powf(m) / 2.0))
    }
}

// --------------------------------------------------------------------------------------------------------- mean stress

/// The kind of mean-stress correction.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MeanStress {
    /// No correction: the amplitude is used as it is.
    None,
    /// Goodman `sigma_a/(1 - sigma_m/sigma_u)`.
    Goodman {
        /// Ultimate tensile strength `sigma_u`.
        ultimate: f64,
    },
    /// Gerber `sigma_a/(1 - (sigma_m/sigma_u)^2)`.
    Gerber {
        /// Ultimate tensile strength `sigma_u`.
        ultimate: f64,
    },
    /// Soderberg `sigma_a/(1 - sigma_m/sigma_y)`.
    Soderberg {
        /// Yield strength `sigma_y`.
        yield_strength: f64,
    },
}

/// A mean-stress correction of a kind; a compressive mean gives the amplitude unchanged.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MeanStressCorrection {
    /// The kind.
    pub kind: MeanStress,
}

const MEAN: &str = "mean stress";

impl MeanStressCorrection {
    /// The correction of `kind`.
    pub fn new(kind: MeanStress) -> MeanStressCorrection {
        MeanStressCorrection { kind }
    }

    fn strength(&self) -> Result<Option<(f64, &'static str)>> {
        let (s, name) = match self.kind {
            MeanStress::None => return Ok(None),
            MeanStress::Goodman { ultimate } => (ultimate, "Goodman"),
            MeanStress::Gerber { ultimate } => (ultimate, "Gerber"),
            MeanStress::Soderberg { yield_strength } => (yield_strength, "Soderberg"),
        };
        positive(MEAN, "strength", s)?;
        Ok(Some((s, name)))
    }

    /// The fully reversed amplitude equivalent to amplitude `sa >= 0` at mean `sm`. Refuses a mean at or above the strength
    /// (with credit, Gerber also refuses `sm <= -sigma_u`).
    pub fn equivalent_amplitude(&self, sa: f64, sm: f64) -> Result<f64> {
        if !(sa.is_finite() && sa >= 0.0) {
            return Err(invalid(MEAN, format!("amplitude {sa:e} must be finite and >= 0")));
        }
        if !sm.is_finite() {
            return Err(invalid(MEAN, format!("mean {sm:e} must be finite")));
        }
        let Some((strength, name)) = self.strength()? else {
            return Ok(sa);
        };
        if sm >= strength {
            return Err(invalid(
                MEAN,
                format!("mean stress {sm:e} at or above the strength {strength:e} ({name}): no equivalent amplitude"),
            ));
        }
        if sm < 0.0 {
            return Ok(sa);
        }
        let r = sm / strength;
        Ok(match self.kind {
            MeanStress::Gerber { .. } => sa / (1.0 - r * r),
            MeanStress::None | MeanStress::Goodman { .. } | MeanStress::Soderberg { .. } => sa / (1.0 - r),
        })
    }
}

/// The safety factor: the factor `lambda` on the whole stress (amplitude `sa` and mean `sm` together) at which the life
/// is `design_life` cycles; `f64::INFINITY` when no factor reaches it.
pub fn safety_factor(
    curve: &SnCurve,
    correction: &MeanStressCorrection,
    sa: f64,
    sm: f64,
    design_life: f64,
) -> Result<f64> {
    if !(design_life.is_finite() && design_life > 0.0) {
        return Err(invalid(
            "design life",
            format!("{design_life:e} must be finite and positive"),
        ));
    }
    // validates the arguments and the strength
    correction.equivalent_amplitude(sa, sm)?;
    let s = curve.strength_at(design_life)?;
    let plain = s / sa;
    let Some((strength, _)) = correction.strength()? else {
        return Ok(plain);
    };
    if sm < 0.0 {
        return Ok(plain);
    }
    Ok(if let MeanStress::Gerber { .. } = correction.kind {
        let q = s * sm / strength;
        2.0 * s / (sa + (sa * sa + 4.0 * q * q).sqrt())
    } else {
        let d = sa + s * sm / strength;
        if d <= 0.0 {
            f64::INFINITY
        } else {
            s / d
        }
    })
}

// ------------------------------------------------------------------------------------------------- equivalent stresses

fn vm_form(s: &[f64; 6], r: &[f64; 6]) -> f64 {
    0.5 * ((s[0] - s[1]) * (r[0] - r[1]) + (s[1] - s[2]) * (r[1] - r[2]) + (s[2] - s[0]) * (r[2] - r[0]))
        + 3.0 * (s[3] * r[3] + s[4] * r[4] + s[5] * r[5])
}

/// The amplitude of the von Mises stress of `sigma(t) = Re((re + i im) e^{i w t})`: its maximum over the phase,
/// `sqrt((q_A + q_B)/2 + sqrt(((q_A - q_B)/2)^2 + p_AB^2))` with `q` the von Mises quadratic form and `p` its bilinear form.
pub fn harmonic_von_mises_amplitude(re: &[f64; 6], im: &[f64; 6]) -> f64 {
    let qa = vm_form(re, re);
    let qb = vm_form(im, im);
    let p = vm_form(re, im);
    (0.5 * (qa + qb) + (0.5 * (qa - qb)).hypot(p)).max(0.0).sqrt()
}

fn combine(re: &[f64; 6], im: &[f64; 6], th: f64) -> [f64; 6] {
    let (s, c) = th.sin_cos();
    std::array::from_fn(|k| re[k] * c - im[k] * s)
}

/// The largest principal value of `+-sigma(th)` at phase `th`, with its direction.
fn principal_extreme(re: &[f64; 6], im: &[f64; 6], th: f64) -> (f64, Vec3) {
    let p = principal(&combine(re, im, th));
    if p.values[0] >= -p.values[2] {
        (p.values[0], p.directions[0])
    } else {
        (-p.values[2], p.directions[2])
    }
}

/// The amplitude of the largest principal stress of `Re((re + i im) e^{i w t})`, `max_th lambda_1(re cos th - im sin th)`
/// (720 phases on `[0, pi)` of `max(lambda_1, -lambda_3)`, then golden-section refinement to 1e-12 rad), with the principal
/// direction at the maximising phase.
pub fn harmonic_max_principal(re: &[f64; 6], im: &[f64; 6]) -> (f64, Vec3) {
    const STEPS: usize = 720;
    let h = std::f64::consts::PI / STEPS as f64;
    let mut best = (f64::NEG_INFINITY, [1.0, 0.0, 0.0], 0.0);
    for j in 0..STEPS {
        let th = j as f64 * h;
        let (v, d) = principal_extreme(re, im, th);
        if v > best.0 {
            best = (v, d, th);
        }
    }
    let (mut a, mut b) = (best.2 - h, best.2 + h);
    let g = 0.5 * (5f64.sqrt() - 1.0);
    let mut x1 = b - g * (b - a);
    let mut x2 = a + g * (b - a);
    let mut f1 = principal_extreme(re, im, x1).0;
    let mut f2 = principal_extreme(re, im, x2).0;
    while b - a > 1e-12 {
        if f1 >= f2 {
            b = x2;
            x2 = x1;
            f2 = f1;
            x1 = b - g * (b - a);
            f1 = principal_extreme(re, im, x1).0;
        } else {
            a = x1;
            x1 = x2;
            f1 = f2;
            x2 = a + g * (b - a);
            f2 = principal_extreme(re, im, x2).0;
        }
    }
    let (v, d) = principal_extreme(re, im, 0.5 * (a + b));
    if v > best.0 {
        (v, d)
    } else {
        (best.0, best.1)
    }
}

/// The von Mises stress with the sign of the trace (`+` for a zero trace): the equivalent mean stress.
pub fn signed_von_mises(s: &[f64; 6]) -> f64 {
    let v = von_mises(s);
    if s[0] + s[1] + s[2] < 0.0 {
        -v
    } else {
        v
    }
}

/// The equivalent stress used for amplitude and mean.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Equivalent {
    /// Von Mises: the harmonic amplitude maximised over the phase, the mean the signed von Mises stress.
    VonMises,
    /// Largest principal: the harmonic amplitude maximised over the phase, the mean the normal stress of the mean tensor on
    /// the principal direction of the maximising phase.
    MaxPrincipal,
}

// ------------------------------------------------------------------------------------------------------------- fields

/// What a fatigue evaluation uses.
#[derive(Debug, Clone, PartialEq)]
pub struct FatigueSpec {
    /// The stress-life curve.
    pub curve: SnCurve,
    /// The mean-stress correction.
    pub mean: MeanStressCorrection,
    /// The equivalent stress.
    pub equivalent: Equivalent,
    /// A design life in cycles for the safety factor, if wanted.
    pub design_life: Option<f64>,
}

/// The fatigue result at one point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PointFatigue {
    /// The equivalent stress amplitude.
    pub amplitude: f64,
    /// The equivalent mean stress.
    pub mean: f64,
    /// The fully reversed amplitude after the mean-stress correction.
    pub equivalent_amplitude: f64,
    /// The life in cycles (`f64::INFINITY` for an infinite life).
    pub life: f64,
    /// The damage per cycle, `1/life` (0 for an infinite life).
    pub damage_per_cycle: f64,
    /// The safety factor against the design life, if one was given.
    pub safety_factor: Option<f64>,
}

impl FatigueSpec {
    /// A specification without a design life.
    pub fn new(curve: SnCurve, mean: MeanStressCorrection, equivalent: Equivalent) -> FatigueSpec {
        FatigueSpec {
            curve,
            mean,
            equivalent,
            design_life: None,
        }
    }

    /// The same specification with a design life for the safety factor.
    pub fn with_design_life(mut self, n: f64) -> FatigueSpec {
        self.design_life = Some(n);
        self
    }

    /// The fatigue result of a static stress `mean` and a harmonic stress `Re((re + i im) e^{i w t})` at one point.
    pub fn evaluate_harmonic(&self, mean: &[f64; 6], re: &[f64; 6], im: &[f64; 6]) -> Result<PointFatigue> {
        let (amplitude, sm) = match self.equivalent {
            Equivalent::VonMises => (harmonic_von_mises_amplitude(re, im), signed_von_mises(mean)),
            Equivalent::MaxPrincipal => {
                let (a, n) = harmonic_max_principal(re, im);
                let t = [
                    mean[0] * n[0] + mean[3] * n[1] + mean[5] * n[2],
                    mean[3] * n[0] + mean[1] * n[1] + mean[4] * n[2],
                    mean[5] * n[0] + mean[4] * n[1] + mean[2] * n[2],
                ];
                (a, t[0] * n[0] + t[1] * n[1] + t[2] * n[2])
            }
        };
        let equivalent_amplitude = self.mean.equivalent_amplitude(amplitude, sm)?;
        let life = self.curve.life(equivalent_amplitude)?;
        let damage_per_cycle = if life.is_infinite() { 0.0 } else { 1.0 / life };
        let safety_factor = match self.design_life {
            Some(n) => Some(safety_factor(&self.curve, &self.mean, amplitude, sm, n)?),
            None => None,
        };
        Ok(PointFatigue {
            amplitude,
            mean: sm,
            equivalent_amplitude,
            life,
            damage_per_cycle,
            safety_factor,
        })
    }
}

/// The fatigue result at every point of a mean and a harmonic stress field.
#[derive(Debug, Clone, PartialEq)]
pub struct FatigueField {
    /// The harmonic frequency, Hz.
    pub frequency_hz: f64,
    /// One result per point.
    pub points: Vec<PointFatigue>,
}

impl FatigueField {
    /// Evaluates every point: `mean` the static stress (`None`: zero), `re`, `im` the harmonic stress at the same points (the
    /// fields of a [`crate::harmonic::HarmonicStress`], or nodal values), `frequency_hz` the harmonic frequency.
    #[allow(clippy::wildcard_enum_match_arm)] // a non-exhaustive error enum passes its other variants through
    pub fn harmonic(
        spec: &FatigueSpec,
        mean: Option<&[[f64; 6]]>,
        re: &[[f64; 6]],
        im: &[[f64; 6]],
        frequency_hz: f64,
    ) -> Result<FatigueField> {
        if !(frequency_hz.is_finite() && frequency_hz >= 0.0) {
            return Err(invalid(
                "frequency",
                format!("{frequency_hz:e} Hz must be finite and >= 0"),
            ));
        }
        let n = re.len();
        if im.len() != n {
            return Err(FemError::FieldLength {
                key: "fatigue field",
                expected: n,
                found: im.len(),
            });
        }
        if let Some(m) = mean {
            if m.len() != n {
                return Err(FemError::FieldLength {
                    key: "fatigue field",
                    expected: n,
                    found: m.len(),
                });
            }
        }
        let zero = [0.0; 6];
        let mut points = Vec::with_capacity(n);
        for p in 0..n {
            let m = mean.map_or(&zero, |m| &m[p]);
            let r = spec.evaluate_harmonic(m, &re[p], &im[p]).map_err(|e| match e {
                FemError::InvalidValue { key, reason } => invalid(key, format!("point {p}: {reason}")),
                other => other,
            })?;
            points.push(r);
        }
        Ok(FatigueField { frequency_hz, points })
    }

    /// The damage per second at point `p`, `frequency_hz / life`.
    pub fn damage_rate(&self, p: usize) -> f64 {
        self.frequency_hz * self.points[p].damage_per_cycle
    }

    /// The first point of largest damage per cycle (`None` for an empty field).
    pub fn largest_damage(&self) -> Option<usize> {
        let mut best: Option<usize> = None;
        for (p, r) in self.points.iter().enumerate() {
            let better = match best {
                None => true,
                Some(b) => r.damage_per_cycle > self.points[b].damage_per_cycle,
            };
            if better {
                best = Some(p);
            }
        }
        best
    }
}

// --------------------------------------------------------------------------------------------------------- narrow band

const NARROW: &str = "narrow band";

/// The standard deviation `sqrt(m0)` and the zero up-crossing rate `sqrt(m2/m0)` (Rice) from the one-sided spectral moments
/// `m_k = int f^k G(f) df` in Hz.
pub fn spectral_rate(m0: f64, m2: f64) -> Result<(f64, f64)> {
    positive(NARROW, "moment m0", m0)?;
    if !(m2.is_finite() && m2 >= 0.0) {
        return Err(invalid(NARROW, format!("moment m2 {m2:e} must be finite and >= 0")));
    }
    Ok((m0.sqrt(), (m2 / m0).sqrt()))
}
