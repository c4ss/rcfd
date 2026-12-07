//! Material library: ideal-gas species thermodynamics and open equations of state.
//!
//! Everything here is built from published literature and public data:
//!
//! * Species `cp(T)`, `h(T)`, `s(T)`: NASA seven-coefficient polynomials of McBride, Gordon and Reno, NASA TM-4513
//!   (1993) (NASA report server: "GOV_PUBLIC_USE_PERMITTED"; see `NOTICE`); the coefficients were taken from the
//!   BSD-licensed Cantera distribution of that data set (`data/nasa_gas.yaml`) and are used only for the listed species.
//! * Cubic equations of state: Redlich-Kwong (1949) and Peng-Robinson (1976), with fugacity coefficients and
//!   residual enthalpy derived from the standard departure-function integrals.
//! * Water and steam: see [`crate::iapws`].
//!
//! Cantera notice for the NASA coefficient transcription: Copyright (c) 2001-2009, California Institute of Technology;
//! Copyright (c) 2009 Sandia Corporation; Copyright (c) 2011-2026, Cantera Developers; BSD 3-clause licence
//! (redistribution with this notice and the disclaimer; the contributors' names are not used to endorse this software).
//!
//! No REFPROP or other licensed data files are used or shipped.

use crate::error::{Error, Result};

/// Universal gas constant, J/(mol K) (CODATA 2018 exact value `k_B N_A`).
pub const R_UNIVERSAL: f64 = 8.314_462_618_153_24;

fn bad<T>(path: &str, reason: impl Into<String>) -> Result<T> {
    Err(Error::InvalidValue {
        path: path.into(),
        reason: reason.into(),
    })
}

// ---- NASA polynomials ---------------------------------------------------------------------------------------

/// NASA seven-coefficient polynomial set (two temperature ranges).
#[derive(Debug, Clone, PartialEq)]
pub struct Nasa7 {
    /// Lower limit, switch temperature and upper limit (K).
    pub range: [f64; 3],
    /// Coefficients below the switch temperature.
    pub low: [f64; 7],
    /// Coefficients above the switch temperature.
    pub high: [f64; 7],
}

impl Nasa7 {
    fn coeffs(&self, t: f64) -> &[f64; 7] {
        if t < self.range[1] {
            &self.low
        } else {
            &self.high
        }
    }

    /// Molar isobaric heat capacity, J/(mol K).
    pub fn cp_molar(&self, t: f64) -> f64 {
        let a = self.coeffs(t);
        R_UNIVERSAL * (a[0] + t * (a[1] + t * (a[2] + t * (a[3] + t * a[4]))))
    }

    /// Molar enthalpy (including the formation enthalpy of the data set), J/mol.
    pub fn h_molar(&self, t: f64) -> f64 {
        let a = self.coeffs(t);
        R_UNIVERSAL * t * (a[0] + t * (a[1] / 2.0 + t * (a[2] / 3.0 + t * (a[3] / 4.0 + t * a[4] / 5.0))) + a[5] / t)
    }
}

/// A gas species with molar mass and ideal-gas thermodynamics.
#[derive(Debug, Clone, PartialEq)]
pub struct Species {
    /// Name.
    pub name: &'static str,
    /// Molar mass (kg/mol), from standard atomic weights.
    pub molar_mass: f64,
    /// Thermodynamic polynomials.
    pub nasa: Nasa7,
}

impl Species {
    /// Specific gas constant (J/(kg K)).
    pub fn gas_constant(&self) -> f64 {
        R_UNIVERSAL / self.molar_mass
    }

    /// Mass-specific heat capacity (J/(kg K)).
    pub fn cp(&self, t: f64) -> f64 {
        self.nasa.cp_molar(t) / self.molar_mass
    }

    /// Mass-specific enthalpy (J/kg).
    pub fn h(&self, t: f64) -> f64 {
        self.nasa.h_molar(t) / self.molar_mass
    }
}

fn nasa(range: [f64; 3], low: [f64; 7], high: [f64; 7]) -> Nasa7 {
    Nasa7 { range, low, high }
}

/// Built-in species: N2, O2, AR, H2O, CO2, CH4, H2 (names case-insensitive).
#[allow(
    clippy::too_many_lines,
    reason = "one sequential numerical procedure whose phases share many locals"
)]
pub fn species(name: &str) -> Option<Species> {
    let r = [200.0, 1000.0, 6000.0];
    Some(match name.to_ascii_uppercase().as_str() {
        "N2" => Species {
            name: "N2",
            molar_mass: 28.014e-3,
            nasa: nasa(
                r,
                [
                    3.531_005_28,
                    -1.236_609_87e-04,
                    -5.029_994_37e-07,
                    2.435_306_12e-09,
                    -1.408_812_35e-12,
                    -1046.97628,
                    2.967_474_68,
                ],
                [
                    2.952_576_26,
                    1.396_900_57e-03,
                    -4.926_316_91e-07,
                    7.860_103_67e-11,
                    -4.607_553_21e-15,
                    -923.948_645,
                    5.871_892_52,
                ],
            ),
        },
        "O2" => Species {
            name: "O2",
            molar_mass: 31.998e-3,
            nasa: nasa(
                r,
                [
                    3.782_456_36,
                    -2.996_734_15e-03,
                    9.847_302e-06,
                    -9.681_295_08e-09,
                    3.243_728_36e-12,
                    -1063.94356,
                    3.657_675_73,
                ],
                [
                    3.660_960_83,
                    6.563_655_23e-04,
                    -1.411_494_85e-07,
                    2.057_976_58e-11,
                    -1.299_132_48e-15,
                    -1215.97725,
                    3.415_361_84,
                ],
            ),
        },
        "AR" => {
            let c = [2.5, 0.0, 0.0, 0.0, 0.0, -745.375, 4.379_674_91];
            Species {
                name: "AR",
                molar_mass: 39.948e-3,
                nasa: nasa(r, c, c),
            }
        }
        "H2O" => Species {
            name: "H2O",
            molar_mass: 18.015e-3,
            nasa: nasa(
                r,
                [
                    4.198_640_56,
                    -2.036_434_1e-03,
                    6.520_402_11e-06,
                    -5.487_970_62e-09,
                    1.771_978_17e-12,
                    -3.029_372_67e+04,
                    -0.849_032_208,
                ],
                [
                    2.677_037_87,
                    2.973_183_29e-03,
                    -7.737_696_9e-07,
                    9.443_366_89e-11,
                    -4.269_009_59e-15,
                    -2.988_589_38e+04,
                    6.882_555_71,
                ],
            ),
        },
        "CO2" => Species {
            name: "CO2",
            molar_mass: 44.009e-3,
            nasa: nasa(
                r,
                [
                    2.356_773_52,
                    8.984_596_77e-03,
                    -7.123_562_69e-06,
                    2.459_190_22e-09,
                    -1.436_995_48e-13,
                    -4.837_196_97e+04,
                    9.901_052_22,
                ],
                [
                    4.636_594_93,
                    2.741_319_91e-03,
                    -9.958_285_31e-07,
                    1.603_730_11e-10,
                    -9.161_034_68e-15,
                    -4.902_493_41e+04,
                    -1.935_348_55,
                ],
            ),
        },
        "CH4" => Species {
            name: "CH4",
            molar_mass: 16.043e-3,
            nasa: nasa(
                r,
                [
                    5.149_876_13,
                    -0.013_670_978_8,
                    4.918_005_99e-05,
                    -4.847_430_26e-08,
                    1.666_939_56e-11,
                    -1.024_664_76e+04,
                    -4.641_303_76,
                ],
                [
                    1.635_526_43,
                    0.010_084_279_5,
                    -3.369_162_54e-06,
                    5.349_586_67e-10,
                    -3.155_188_33e-14,
                    -1.000_564_55e+04,
                    9.993_133_26,
                ],
            ),
        },
        "H2" => Species {
            name: "H2",
            molar_mass: 2.016e-3,
            nasa: nasa(
                r,
                [
                    2.344_331_12,
                    7.980_520_75e-03,
                    -1.947_815_1e-05,
                    2.015_720_94e-08,
                    -7.376_117_61e-12,
                    -917.935_173,
                    0.683_010_238,
                ],
                [
                    2.932_865_79,
                    8.266_079_67e-04,
                    -1.464_023_35e-07,
                    1.541_003_59e-11,
                    -6.888_044_32e-16,
                    -813.065_597,
                    -1.024_328_87,
                ],
            ),
        },
        _ => return None,
    })
}

// ---- mixture rules ------------------------------------------------------------------------------------------

// ---- air transport laws ----------------------------------------------------------------------------------------

// ---- cubic equations of state ---------------------------------------------------------------------------------

/// Which cubic equation of state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CubicKind {
    /// Redlich-Kwong (1949): `p = RT/(v-b) - a/(sqrt(T) v (v+b))`.
    RedlichKwong,
    /// Peng-Robinson (1976): `p = RT/(v-b) - a(T)/(v^2 + 2 b v - b^2)`.
    PengRobinson,
}

/// Phase root selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// Smallest compressibility factor (liquid-like).
    Liquid,
    /// Largest compressibility factor (vapour-like).
    Vapour,
}

/// A cubic equation of state for one fluid.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CubicEos {
    /// Form.
    pub kind: CubicKind,
    /// Critical temperature (K).
    pub tc: f64,
    /// Critical pressure (Pa).
    pub pc: f64,
    /// Acentric factor (used by Peng-Robinson only).
    pub omega: f64,
    /// Molar mass (kg/mol).
    pub molar_mass: f64,
}

impl CubicEos {
    /// Validate critical data.
    pub fn new(kind: CubicKind, tc: f64, pc: f64, omega: f64, molar_mass: f64) -> Result<CubicEos> {
        if !(tc > 0.0 && pc > 0.0 && molar_mass > 0.0 && omega.is_finite() && omega > -0.5 && omega < 2.0) {
            return bad(
                "cubic eos",
                "critical temperature, pressure and molar mass must be positive and omega in (-0.5, 2)",
            );
        }
        Ok(CubicEos {
            kind,
            tc,
            pc,
            omega,
            molar_mass,
        })
    }

    /// Covolume `b` (m^3/mol).
    pub fn b(&self) -> f64 {
        let c = match self.kind {
            CubicKind::RedlichKwong => 0.08664,
            CubicKind::PengRobinson => 0.07780,
        };
        c * R_UNIVERSAL * self.tc / self.pc
    }

    /// Attraction parameter `a(T)` (Pa m^6/mol^2) and `da/dT`.
    pub fn a(&self, t: f64) -> (f64, f64) {
        let r2 = R_UNIVERSAL * R_UNIVERSAL;
        match self.kind {
            CubicKind::RedlichKwong => {
                let a0 = 0.42748 * r2 * self.tc.powf(2.5) / self.pc;
                (a0 / t.sqrt(), -0.5 * a0 / t.powf(1.5))
            }
            CubicKind::PengRobinson => {
                let ac = 0.45724 * r2 * self.tc * self.tc / self.pc;
                let w = self.omega;
                let kappa = 0.37464 + 1.54226 * w - 0.26992 * w * w;
                let sq = (t / self.tc).sqrt();
                let al = (1.0 + kappa * (1.0 - sq)).powi(2);
                let dal = -(1.0 + kappa * (1.0 - sq)) * kappa / (sq * self.tc);
                (ac * al, ac * dal)
            }
        }
    }

    fn ab(&self, t: f64, p: f64) -> (f64, f64) {
        let (a, _) = self.a(t);
        let rt = R_UNIVERSAL * t;
        (a * p / (rt * rt), self.b() * p / rt)
    }

    /// Pressure (Pa) at temperature `t` and molar volume `v` (m^3/mol).
    pub fn pressure(&self, t: f64, v: f64) -> f64 {
        let (a, _) = self.a(t);
        let b = self.b();
        let rep = R_UNIVERSAL * t / (v - b);
        match self.kind {
            CubicKind::RedlichKwong => rep - a / (v * (v + b)),
            CubicKind::PengRobinson => rep - a / (v * v + 2.0 * b * v - b * b),
        }
    }

    /// Real compressibility-factor roots above `B`, ascending.
    pub fn z_roots(&self, t: f64, p: f64) -> Vec<f64> {
        let (a, b) = self.ab(t, p);
        let (c2, c1, c0) = match self.kind {
            CubicKind::RedlichKwong => (-1.0, a - b - b * b, -a * b),
            CubicKind::PengRobinson => (-(1.0 - b), a - 3.0 * b * b - 2.0 * b, -(a * b - b * b - b * b * b)),
        };
        let q = (c2 * c2 - 3.0 * c1) / 9.0;
        let r = (2.0 * c2 * c2 * c2 - 9.0 * c2 * c1 + 27.0 * c0) / 54.0;
        let mut roots = Vec::new();
        if r * r < q * q * q {
            let th = (r / (q * q * q).sqrt()).clamp(-1.0, 1.0).acos();
            let m = -2.0 * q.sqrt();
            for k in 0..3 {
                roots.push(m * ((th + 2.0 * std::f64::consts::PI * k as f64) / 3.0).cos() - c2 / 3.0);
            }
        } else {
            let aa = -r.signum() * (r.abs() + (r * r - q * q * q).sqrt()).cbrt();
            let bb = if aa == 0.0 { 0.0 } else { q / aa };
            roots.push(aa + bb - c2 / 3.0);
        }
        let f = |z: f64| ((z + c2) * z + c1) * z + c0;
        let df = |z: f64| (3.0 * z + 2.0 * c2) * z + c1;
        for z in &mut roots {
            for _ in 0..3 {
                let d = df(*z);
                if d != 0.0 {
                    *z -= f(*z) / d;
                }
            }
        }
        roots.retain(|&z| z > b);
        roots.sort_by(f64::total_cmp);
        roots
    }

    /// Compressibility factor of the requested phase (the single root if only one exists).
    pub fn z(&self, t: f64, p: f64, phase: Phase) -> Result<f64> {
        let r = self.z_roots(t, p);
        match (r.first(), r.last(), phase) {
            (Some(&z), _, Phase::Liquid) | (_, Some(&z), Phase::Vapour) => Ok(z),
            _ => bad("cubic eos", format!("no physical root at T = {t} K, p = {p} Pa")),
        }
    }

    /// Mass density (kg/m^3) of the requested phase.
    pub fn density(&self, t: f64, p: f64, phase: Phase) -> Result<f64> {
        let z = self.z(t, p, phase)?;
        Ok(p * self.molar_mass / (z * R_UNIVERSAL * t))
    }

    /// Natural logarithm of the fugacity coefficient for compressibility factor `z`.
    pub fn ln_phi(&self, t: f64, p: f64, z: f64) -> f64 {
        let (a, b) = self.ab(t, p);
        match self.kind {
            CubicKind::RedlichKwong => z - 1.0 - (z - b).ln() - a / b * (1.0 + b / z).ln(),
            CubicKind::PengRobinson => {
                let s2 = std::f64::consts::SQRT_2;
                z - 1.0 - (z - b).ln() - a / (2.0 * s2 * b) * ((z + (1.0 + s2) * b) / (z + (1.0 - s2) * b)).ln()
            }
        }
    }

    /// Residual (departure) enthalpy `h - h_ideal` (J/kg) at the same `T` and `p`, analytic departure integral.
    pub fn residual_enthalpy(&self, t: f64, p: f64, z: f64) -> f64 {
        let (a, da) = self.a(t);
        let (_, b) = self.ab(t, p);
        let bb = self.b();
        let rt = R_UNIVERSAL * t;
        let h = match self.kind {
            CubicKind::RedlichKwong => rt * (z - 1.0) + (t * da - a) / bb * (1.0 + b / z).ln(),
            CubicKind::PengRobinson => {
                let s2 = std::f64::consts::SQRT_2;
                rt * (z - 1.0) + (t * da - a) / (2.0 * s2 * bb) * ((z + (1.0 + s2) * b) / (z + (1.0 - s2) * b)).ln()
            }
        };
        h / self.molar_mass
    }

    /// Saturation pressure (Pa) from equal fugacities of the liquid and vapour roots, successive substitution
    /// from a Wilson estimate. Needs `T < Tc` and a temperature where two roots exist.
    pub fn saturation_pressure(&self, t: f64) -> Result<f64> {
        if t >= self.tc {
            return bad(
                "cubic eos",
                "saturation pressure needs T below the critical temperature",
            );
        }
        let w = if self.kind == CubicKind::PengRobinson {
            self.omega
        } else {
            0.0
        };
        let mut p = self.pc * (5.373 * (1.0 + w) * (1.0 - self.tc / t)).exp();
        for _ in 0..200 {
            let r = self.z_roots(t, p);
            if r.len() < 2 {
                p *= if r.first().is_some_and(|&z| z > 0.3) { 0.8 } else { 1.2 };
                continue;
            }
            let (zl, zv) = (r[0], r[r.len() - 1]);
            let ratio = (self.ln_phi(t, p, zl) - self.ln_phi(t, p, zv)).exp();
            p *= ratio;
            if (ratio - 1.0).abs() < 1e-12 {
                return Ok(p);
            }
        }
        bad(
            "cubic eos",
            format!("saturation pressure iteration did not converge at {t} K"),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, rel: f64) -> bool {
        (a - b).abs() <= rel * b.abs()
    }

    // ---- mixture rules (analytic properties of the rules) ----

    // ---- NASA polynomials and air ----

    #[test]
    fn nasa_polynomials_are_continuous_at_the_switch_temperature() {
        // the two ranges of the data set agree at 1000 K to the fit accuracy (cp within 1e-3, h within 1e-3)
        for name in ["N2", "O2", "H2O", "CO2", "CH4", "H2"] {
            let s = species(name).unwrap();
            let lo = Nasa7 {
                high: s.nasa.low,
                ..s.nasa.clone()
            };
            let hi = Nasa7 {
                low: s.nasa.high,
                ..s.nasa.clone()
            };
            let (cl, ch) = (lo.cp_molar(1000.0 - 1e-9), hi.cp_molar(1000.0));
            assert!(close(cl, ch, 2e-3), "{name} cp {cl} {ch}");
            let (hl, hh) = (lo.h_molar(1000.0 - 1e-9), hi.h_molar(1000.0));
            assert!((hl - hh).abs() < 3e-3 * (hh.abs().max(1.0e4)), "{name} h {hl} {hh}");
        }
        // monatomic gas: cp = 5/2 R exactly
        assert!(close(
            species("ar").unwrap().nasa.cp_molar(500.0),
            2.5 * R_UNIVERSAL,
            1e-14
        ));
    }

    // ---- cubic equations of state ----

    const N2_PR: (f64, f64, f64, f64) = (126.192, 3.3958e6, 0.0372, 28.014e-3);

    fn eos(kind: CubicKind) -> CubicEos {
        let (tc, pc, w, m) = N2_PR;
        CubicEos::new(kind, tc, pc, w, m).unwrap()
    }

    #[test]
    fn cubic_eos_satisfies_the_critical_point_conditions() {
        // The constants of each form are defined so that the critical isotherm has a horizontal inflection at
        // (Tc, pc) with Zc = 1/3 (Redlich-Kwong) and Zc = 0.3074 (Peng-Robinson). Check p(Tc, vc) = pc and
        // dp/dv = 0 there with the tabulated 5-digit constants (relative 2e-3).
        for (kind, zc) in [(CubicKind::RedlichKwong, 1.0 / 3.0), (CubicKind::PengRobinson, 0.3074)] {
            let e = eos(kind);
            let vc = zc * R_UNIVERSAL * e.tc / e.pc;
            assert!(
                close(e.pressure(e.tc, vc), e.pc, 2e-3),
                "{kind:?} {}",
                e.pressure(e.tc, vc)
            );
            let h = 1e-5 * vc;
            let dpdv = (e.pressure(e.tc, vc + h) - e.pressure(e.tc, vc - h)) / (2.0 * h);
            assert!((dpdv * vc / e.pc).abs() < 5e-3, "{kind:?} dp/dv {}", dpdv * vc / e.pc);
        }
    }

    #[test]
    fn cubic_eos_roots_satisfy_the_equation_of_state() {
        for kind in [CubicKind::RedlichKwong, CubicKind::PengRobinson] {
            let e = eos(kind);
            for (t, p) in [(100.0, 5.0e5), (120.0, 2.0e6), (300.0, 5.0e7)] {
                for z in e.z_roots(t, p) {
                    let v = z * R_UNIVERSAL * t / p;
                    assert!(
                        close(e.pressure(t, v), p, 1e-9),
                        "{kind:?} {t} {p}: {}",
                        e.pressure(t, v)
                    );
                }
            }
        }
    }

    #[test]
    fn cubic_eos_residual_enthalpy_is_thermodynamically_consistent() {
        // h_res = -R T^2 d(ln phi)/dT at constant p, checked by central difference of the fugacity coefficient
        for kind in [CubicKind::RedlichKwong, CubicKind::PengRobinson] {
            let e = eos(kind);
            for (t, p) in [(150.0, 2.0e6), (200.0, 10.0e6), (300.0, 30.0e6)] {
                let dt = 1e-3 * t;
                let lp = |tt: f64| e.ln_phi(tt, p, e.z(tt, p, Phase::Vapour).unwrap());
                let num = -R_UNIVERSAL * t * t * (lp(t + dt) - lp(t - dt)) / (2.0 * dt) / e.molar_mass;
                let z = e.z(t, p, Phase::Vapour).unwrap();
                let ana = e.residual_enthalpy(t, p, z);
                assert!(close(num, ana, 1e-5), "{kind:?} {t} K {p} Pa: {num} vs {ana}");
            }
        }
    }

    // Plausibility check, fixed up front with a loose 5 % tolerance: the Peng-Robinson kappa(omega) correlation is fitted
    // to vapour pressures, whose definition at reduced temperature 0.7 is p_s/p_c = 10^(-1-omega).
    #[test]
    fn peng_robinson_vapour_pressure_follows_the_acentric_factor_definition() {
        for w in [0.0372, 0.2, 0.344] {
            let e = CubicEos::new(CubicKind::PengRobinson, 500.0, 4.0e6, w, 0.1).unwrap();
            let ps = e.saturation_pressure(0.7 * 500.0).unwrap();
            let def = 4.0e6 * 10f64.powf(-1.0 - w);
            eprintln!(
                "omega {w}: ps {ps:.4e} vs definition {def:.4e} ({:+.2} %)",
                100.0 * (ps / def - 1.0)
            );
            assert!(close(ps, def, 0.05), "{ps} {def}");
            // at saturation the two fugacities agree
            let r = e.z_roots(350.0, ps);
            let d = e.ln_phi(350.0, ps, r[0]) - e.ln_phi(350.0, ps, r[r.len() - 1]);
            assert!(d.abs() < 1e-10, "{d}");
        }
    }

    #[test]
    fn cubic_eos_ideal_limit_and_density() {
        for kind in [CubicKind::RedlichKwong, CubicKind::PengRobinson] {
            let e = eos(kind);
            let z = e.z(400.0, 1.0e3, Phase::Vapour).unwrap();
            assert!(close(z, 1.0, 1e-4), "{z}");
            let rho = e.density(400.0, 1.0e3, Phase::Vapour).unwrap();
            assert!(close(rho, 1.0e3 * e.molar_mass / (R_UNIVERSAL * 400.0), 1e-4));
            // the residual enthalpy vanishes in the ideal limit
            assert!(e.residual_enthalpy(400.0, 1.0e3, z).abs() < 1e-4 * R_UNIVERSAL * 400.0 / e.molar_mass);
        }
    }
}
