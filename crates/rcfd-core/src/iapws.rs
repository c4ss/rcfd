//! Water and steam from the IAPWS Industrial Formulation 1997 (IAPWS-IF97), with the IAPWS viscosity and
//! thermal-conductivity correlations.
//!
//! Sources (public IAPWS releases, no third-party licensed data):
//!
//! * IAPWS R7-97(2012), "Revised Release on the IAPWS Industrial Formulation 1997 for the Thermodynamic
//!   Properties of Water and Steam": region 1 (compressed liquid, Eq. 7, Table 2), region 2 (vapour, Eqs. 15-17,
//!   Tables 10 and 11), the B23 boundary (Eq. 5, Table 1), the saturation-pressure equation (Eq. 30, Table 34) and the
//!   property relations of Tables 3 and 12. Coefficients were transcribed from the release and are checked by the
//!   release's own computer-program verification values (Tables 5, 15 and 35), see the tests.
//! * IAPWS R12-08, "Release on the IAPWS Formulation 2008 for the Viscosity of Ordinary Water Substance"
//!   (Eqs. 10-12, Tables 1, 2, with the critical enhancement set to 1, the industrial form, and the density from
//!   IF97).
//! * IAPWS R15-11, "Release on the IAPWS Formulation 2011 for the Thermal Conductivity of Ordinary Water
//!   Substance" (Eqs. 15-17, Tables 1 and 2, without the critical enhancement).
//!
//! Not implemented: region 3 (near-critical, 623.15 K and above at high pressure), region 5 (above 1073.15 K),
//! the backward equations T(p,h), T(p,s), and the critical enhancement of the transport properties. A state in
//! an unsupported region returns an error; the viscosity and conductivity are not meant for the near-critical
//! window (T within a few kelvin of 647.096 K, density 250-400 kg/m^3).

use crate::error::{Error, Result};

/// Specific gas constant of water, J/(kg K) (R7-97 Eq. 1).
pub const R_WATER: f64 = 461.526;
/// Critical temperature (K).
pub const T_CRITICAL: f64 = 647.096;
/// Critical density (kg/m^3).
pub const RHO_CRITICAL: f64 = 322.0;

fn err<T>(reason: impl Into<String>) -> Result<T> {
    Err(Error::InvalidValue {
        path: "water state".into(),
        reason: reason.into(),
    })
}

/// Thermodynamic state of water from IF97.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WaterState {
    /// IF97 region (1 liquid, 2 vapour).
    pub region: u8,
    /// Density (kg/m^3).
    pub density: f64,
    /// Specific enthalpy (J/kg).
    pub h: f64,
    /// Specific internal energy (J/kg).
    pub u: f64,
    /// Specific entropy (J/(kg K)).
    pub s: f64,
    /// Isobaric specific heat (J/(kg K)).
    pub cp: f64,
    /// Speed of sound (m/s).
    pub w: f64,
}

// ---- region 1 (Table 2) -------------------------------------------------------------------------------------

const R1_I: [i32; 34] = [
    0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 3, 3, 3, 4, 4, 4, 5, 8, 8, 21, 23, 29, 30, 31, 32,
];
const R1_J: [i32; 34] = [
    -2, -1, 0, 1, 2, 3, 4, 5, -9, -7, -1, 0, 1, 3, -3, 0, 1, 3, 17, -4, 0, 6, -5, -2, 10, -8, -11, -6, -29, -31, -38,
    -39, -40, -41,
];
const R1_N: [f64; 34] = [
    0.146_329_712_131_67,
    -0.845_481_871_691_14,
    -0.375_636_036_720_40e1,
    0.338_551_691_683_85e1,
    -0.957_919_633_878_72,
    0.157_720_385_132_28,
    -0.166_164_171_995_01e-1,
    0.812_146_299_835_68e-3,
    0.283_190_801_238_04e-3,
    -0.607_063_015_658_74e-3,
    -0.189_900_682_184_19e-1,
    -0.325_297_487_705_05e-1,
    -0.218_417_171_754_14e-1,
    -0.528_383_579_699_30e-4,
    -0.471_843_210_732_67e-3,
    -0.300_017_807_930_26e-3,
    0.476_613_939_069_87e-4,
    -0.441_418_453_308_46e-5,
    -0.726_949_962_975_94e-15,
    -0.316_796_448_450_54e-4,
    -0.282_707_979_853_12e-5,
    -0.852_051_281_201_03e-9,
    -0.224_252_819_080_00e-5,
    -0.651_712_228_956_01e-6,
    -0.143_417_299_379_24e-12,
    -0.405_169_968_601_17e-6,
    -0.127_343_017_416_41e-8,
    -0.174_248_712_306_34e-9,
    -0.687_621_312_955_31e-18,
    0.144_783_078_285_21e-19,
    0.263_357_816_627_95e-22,
    -0.119_476_226_400_71e-22,
    0.182_280_945_814_04e-23,
    -0.935_370_872_924_58e-25,
];

/// Dimensionless Gibbs energy of region 1 and its derivatives `[g, g_pi, g_pipi, g_tau, g_tautau, g_pitau]`.
fn gibbs1(pi: f64, tau: f64) -> [f64; 6] {
    let (a, b) = (7.1 - pi, tau - 1.222);
    let mut g = [0.0; 6];
    for k in 0..34 {
        let (i, j, n) = (R1_I[k], R1_J[k], R1_N[k]);
        let (fi, fj) = (i as f64, j as f64);
        g[0] += n * a.powi(i) * b.powi(j);
        g[1] -= n * fi * a.powi(i - 1) * b.powi(j);
        g[2] += n * fi * (fi - 1.0) * a.powi(i - 2) * b.powi(j);
        g[3] += n * a.powi(i) * fj * b.powi(j - 1);
        g[4] += n * a.powi(i) * fj * (fj - 1.0) * b.powi(j - 2);
        g[5] -= n * fi * a.powi(i - 1) * fj * b.powi(j - 1);
    }
    g
}

fn region1(t: f64, p: f64) -> WaterState {
    let (pi, tau) = (p / 16.53e6, 1386.0 / t);
    let g = gibbs1(pi, tau);
    let rt = R_WATER * t;
    let v = pi * g[1] * rt / p;
    let w2 = rt * g[1] * g[1] / ((g[1] - tau * g[5]).powi(2) / (tau * tau * g[4]) - g[2]);
    WaterState {
        region: 1,
        density: 1.0 / v,
        h: tau * g[3] * rt,
        u: (tau * g[3] - pi * g[1]) * rt,
        s: (tau * g[3] - g[0]) * R_WATER,
        cp: -tau * tau * g[4] * R_WATER,
        w: w2.sqrt(),
    }
}

// ---- region 2 (Tables 10 and 11) ----------------------------------------------------------------------------

const R2_J0: [i32; 9] = [0, 1, -5, -4, -3, -2, -1, 2, 3];
const R2_N0: [f64; 9] = [
    -0.969_276_865_002_17e1,
    0.100_866_559_680_18e2,
    -0.560_879_112_830_20e-2,
    0.714_527_380_814_55e-1,
    -0.407_104_982_239_28,
    0.142_408_191_714_44e1,
    -0.438_395_113_194_50e1,
    -0.284_086_324_607_72,
    0.212_684_637_533_07e-1,
];
const R2_I: [i32; 43] = [
    1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 3, 3, 3, 3, 3, 4, 4, 4, 5, 6, 6, 6, 7, 7, 7, 8, 8, 9, 10, 10, 10, 16, 16, 18, 20, 20,
    20, 21, 22, 23, 24, 24, 24,
];
const R2_J: [i32; 43] = [
    0, 1, 2, 3, 6, 1, 2, 4, 7, 36, 0, 1, 3, 6, 35, 1, 2, 3, 7, 3, 16, 35, 0, 11, 25, 8, 36, 13, 4, 10, 14, 29, 50, 57,
    20, 35, 48, 21, 53, 39, 26, 40, 58,
];
const R2_N: [f64; 43] = [
    -0.177_317_424_732_13e-2,
    -0.178_348_622_923_58e-1,
    -0.459_960_136_963_65e-1,
    -0.575_812_590_834_32e-1,
    -0.503_252_787_279_30e-1,
    -0.330_326_416_702_03e-4,
    -0.189_489_875_163_15e-3,
    -0.393_927_772_433_55e-2,
    -0.437_972_956_505_73e-1,
    -0.266_745_479_140_87e-4,
    0.204_817_376_923_09e-7,
    0.438_706_672_844_35e-6,
    -0.322_776_772_385_70e-4,
    -0.150_339_245_421_48e-2,
    -0.406_682_535_626_49e-1,
    -0.788_473_095_593_67e-9,
    0.127_907_178_522_85e-7,
    0.482_253_727_185_07e-6,
    0.229_220_763_376_61e-5,
    -0.167_147_664_510_61e-10,
    -0.211_714_723_213_55e-2,
    -0.238_957_419_341_04e2,
    -0.590_595_643_242_70e-17,
    -0.126_218_088_991_01e-5,
    -0.389_468_424_357_39e-1,
    0.112_562_113_604_59e-10,
    -0.823_113_408_979_98e1,
    0.198_097_128_020_88e-7,
    0.104_069_652_101_74e-18,
    -0.102_347_470_959_29e-12,
    -0.100_181_793_795_11e-8,
    -0.808_829_086_469_85e-10,
    0.106_930_318_794_09,
    -0.336_622_505_741_71,
    0.891_858_453_554_21e-24,
    0.306_293_168_762_32e-12,
    -0.420_024_676_982_08e-5,
    -0.590_560_296_856_39e-25,
    0.378_269_476_134_57e-5,
    -0.127_686_089_346_81e-14,
    0.730_876_105_950_61e-28,
    0.554_147_153_507_78e-16,
    -0.943_697_072_412_10e-6,
];

/// Ideal-gas part `[g0, g0_pi, g0_pipi, g0_tau, g0_tautau]` and residual part `[gr, gr_pi, gr_pipi, gr_tau,
/// gr_tautau, gr_pitau]` of region 2.
fn gibbs2(pi: f64, tau: f64) -> ([f64; 5], [f64; 6]) {
    let mut g0 = [pi.ln(), 1.0 / pi, -1.0 / (pi * pi), 0.0, 0.0];
    for k in 0..9 {
        let (j, n) = (R2_J0[k] as f64, R2_N0[k]);
        g0[0] += n * tau.powi(R2_J0[k]);
        g0[3] += n * j * tau.powi(R2_J0[k] - 1);
        g0[4] += n * j * (j - 1.0) * tau.powi(R2_J0[k] - 2);
    }
    let b = tau - 0.5;
    let mut gr = [0.0; 6];
    for k in 0..43 {
        let (i, j, n) = (R2_I[k], R2_J[k], R2_N[k]);
        let (fi, fj) = (i as f64, j as f64);
        gr[0] += n * pi.powi(i) * b.powi(j);
        gr[1] += n * fi * pi.powi(i - 1) * b.powi(j);
        gr[2] += n * fi * (fi - 1.0) * pi.powi(i - 2) * b.powi(j);
        gr[3] += n * pi.powi(i) * fj * b.powi(j - 1);
        gr[4] += n * pi.powi(i) * fj * (fj - 1.0) * b.powi(j - 2);
        gr[5] += n * fi * pi.powi(i - 1) * fj * b.powi(j - 1);
    }
    (g0, gr)
}

fn region2(t: f64, p: f64) -> WaterState {
    let (pi, tau) = (p / 1.0e6, 540.0 / t);
    let (g0, gr) = gibbs2(pi, tau);
    let rt = R_WATER * t;
    let gp = g0[1] + gr[1];
    let gt = g0[3] + gr[3];
    let gtt = g0[4] + gr[4];
    let v = pi * gp * rt / p;
    let w2 = rt * (1.0 + 2.0 * pi * gr[1] + pi * pi * gr[1] * gr[1])
        / ((1.0 - pi * pi * gr[2]) + (1.0 + pi * gr[1] - tau * pi * gr[5]).powi(2) / (tau * tau * gtt));
    WaterState {
        region: 2,
        density: 1.0 / v,
        h: tau * gt * rt,
        u: (tau * gt - pi * gp) * rt,
        s: (tau * gt - (g0[0] + gr[0])) * R_WATER,
        cp: -tau * tau * gtt * R_WATER,
        w: w2.sqrt(),
    }
}

// ---- boundaries and saturation -------------------------------------------------------------------------------

const SAT_N: [f64; 10] = [
    0.116_705_214_527_67e4,
    -0.724_213_167_032_06e6,
    -0.170_738_469_400_92e2,
    0.120_208_247_024_70e5,
    -0.323_255_503_223_33e7,
    0.149_151_086_135_30e2,
    -0.482_326_573_615_91e4,
    0.405_113_405_420_57e6,
    -0.238_555_575_678_49,
    0.650_175_348_447_98e3,
];

/// Saturation pressure (Pa) from the IF97 Eq. 30, valid 273.15 K to the critical temperature.
pub fn saturation_pressure(t: f64) -> Result<f64> {
    if !(273.15..=T_CRITICAL).contains(&t) {
        return err(format!(
            "saturation pressure needs 273.15 K <= T <= {T_CRITICAL} K, got {t}"
        ));
    }
    Ok(saturation_eq30(t))
}

/// Lowest temperature (K) of the extrapolated saturation line of [`saturation_pressure_extended`].
pub const T_SATURATION_EXTENDED_MIN: f64 = 200.0;

/// Saturation pressure (Pa) from the IF97 Eq. 30 for 200 K to the critical temperature. Above 273.15 K
/// this is [`saturation_pressure`] bit for bit; below it the equation is extrapolated (metastable, supercooled vapour in a
/// condensing-flow transient), which IF97 does not cover.
pub fn saturation_pressure_extended(t: f64) -> Result<f64> {
    if !(T_SATURATION_EXTENDED_MIN..=T_CRITICAL).contains(&t) {
        return err(format!(
            "extended saturation pressure needs {T_SATURATION_EXTENDED_MIN} K <= T <= {T_CRITICAL} K, got {t}"
        ));
    }
    Ok(saturation_eq30(t))
}

/// Saturation temperature (K) at pressure `p` (Pa): the inverse of [`saturation_pressure_extended`] by a safeguarded Newton
/// iteration on `ln p_s(T)`, stopped when the step is at most `1e-15 T` (to the last bits, so that `T_s(p)` is smooth at the
/// level of round-off), for `p_s(200 K) <= p <= p_s(T_c)`.
pub fn saturation_temperature(p: f64) -> Result<f64> {
    let (t_lo, t_hi) = (T_SATURATION_EXTENDED_MIN, T_CRITICAL);
    let (p_lo, p_hi) = (saturation_eq30(t_lo), saturation_eq30(t_hi));
    if !(p.is_finite() && p >= p_lo && p <= p_hi) {
        return err(format!(
            "saturation temperature needs {p_lo:.6e} Pa <= p <= {p_hi:.6e} Pa, got {p}"
        ));
    }
    let lp = p.ln();
    // bracket kept by the monotone saturation line; Newton on ln p_s(T) with a central-difference slope
    let (mut lo, mut hi) = (t_lo, t_hi);
    // start from a Clausius-Clapeyron-like interpolation in 1/T between the bracket ends
    let (a_lo, a_hi) = (p_lo.ln(), p_hi.ln());
    let inv = 1.0 / t_lo + (lp - a_lo) / (a_hi - a_lo) * (1.0 / t_hi - 1.0 / t_lo);
    let mut t = (1.0 / inv).clamp(lo, hi);
    for _ in 0..100 {
        let f = saturation_eq30(t).ln() - lp;
        if f > 0.0 {
            hi = t;
        } else {
            lo = t;
        }
        let h = 1e-6 * t;
        let d = (saturation_eq30(t + h).ln() - saturation_eq30(t - h).ln()) / (2.0 * h);
        let mut next = t - f / d;
        if !(next > lo && next < hi && next.is_finite()) {
            next = 0.5 * (lo + hi);
        }
        if (next - t).abs() <= 1e-15 * t {
            return Ok(next);
        }
        t = next;
    }
    Ok(t)
}

/// IF97 region 1 (compressed liquid) evaluated at `(t, p)` without the region test; for saturated or metastable liquid.
/// `t` must lie in `[200 K, 623.15 K]` and `p` in `(0, 100 MPa]`.
#[allow(clippy::nonminimal_bool, reason = "the negated form also refuses a NaN pressure")]
pub fn region1_state(t: f64, p: f64) -> Result<WaterState> {
    if !(T_SATURATION_EXTENDED_MIN..=623.15).contains(&t) || !(p > 0.0 && p <= 100.0e6) {
        return err(format!(
            "region-1 evaluation needs 200 K <= T <= 623.15 K and 0 < p <= 100 MPa, got T = {t}, p = {p}"
        ));
    }
    Ok(region1(t, p))
}

/// IF97 region 2 (vapour) evaluated at `(t, p)` without the region test; for saturated or metastable vapour (ADR 0217
/// M3; IF97 extrapolates its region-2 equation into the metastable region). `t` in `[200 K, 1073.15 K]`, `p` in `(0, 100 MPa]`.
#[allow(clippy::nonminimal_bool, reason = "the negated form also refuses a NaN pressure")]
pub fn region2_state(t: f64, p: f64) -> Result<WaterState> {
    if !(T_SATURATION_EXTENDED_MIN..=1073.15).contains(&t) || !(p > 0.0 && p <= 100.0e6) {
        return err(format!(
            "region-2 evaluation needs 200 K <= T <= 1073.15 K and 0 < p <= 100 MPa, got T = {t}, p = {p}"
        ));
    }
    Ok(region2(t, p))
}

/// Saturated liquid at temperature `t`: region 1 at `(t, p_s(t))` with the extended saturation line.
pub fn saturated_liquid(t: f64) -> Result<WaterState> {
    region1_state(t, saturation_pressure_extended(t)?)
}

/// Saturated vapour at temperature `t`: region 2 at `(t, p_s(t))` with the extended saturation line.
pub fn saturated_vapour(t: f64) -> Result<WaterState> {
    region2_state(t, saturation_pressure_extended(t)?)
}

/// The IF97 Eq. 30 itself (no range test).
fn saturation_eq30(t: f64) -> f64 {
    let n = &SAT_N;
    let th = t + n[8] / (t - n[9]);
    let a = th * th + n[0] * th + n[1];
    let b = n[2] * th * th + n[3] * th + n[4];
    let c = n[5] * th * th + n[6] * th + n[7];
    let x = 2.0 * c / (-b + (b * b - 4.0 * a * c).sqrt());
    x.powi(4) * 1.0e6
}

/// Pressure (Pa) of the B23 boundary between regions 2 and 3 at temperature `t` (R7-97 Eq. 5, 623.15-863.15 K).
pub fn boundary_b23_pressure(t: f64) -> f64 {
    (0.348_051_856_289_69e3 - 0.116_718_598_799_75e1 * t + 0.101_929_700_393_26e-2 * t * t) * 1.0e6
}

/// Which IF97 region contains the state, or an error when it is outside the implemented regions.
pub fn region(t: f64, p: f64) -> Result<u8> {
    if !(t.is_finite() && p.is_finite()) || p <= 0.0 {
        return err("temperature and pressure must be finite and positive");
    }
    if p > 100.0e6 {
        return err(format!("pressure {p} Pa above the IF97 limit of 100 MPa"));
    }
    if t < 273.15 {
        return err(format!("temperature {t} K below the IF97 limit of 273.15 K"));
    }
    if t <= 623.15 {
        return Ok(if p > saturation_pressure(t)? { 1 } else { 2 });
    }
    if t <= 863.15 {
        return if p <= boundary_b23_pressure(t) {
            Ok(2)
        } else {
            err("state in IF97 region 3 (near-critical dense fluid), which is not implemented")
        };
    }
    if t <= 1073.15 {
        return Ok(2);
    }
    err(format!(
        "temperature {t} K above 1073.15 K (IF97 region 5 is not implemented)"
    ))
}

/// Thermodynamic state at temperature `t` (K) and pressure `p` (Pa).
pub fn water_state(t: f64, p: f64) -> Result<WaterState> {
    Ok(match region(t, p)? {
        1 => region1(t, p),
        _ => region2(t, p),
    })
}

// ---- transport properties ------------------------------------------------------------------------------------

const MU_H: [f64; 4] = [1.67752, 2.20462, 0.636_656_4, -0.241_605];
/// `(i, j, H_ij)` of R12-08 Table 2; all other coefficients are zero.
const MU_HIJ: [(i32, i32, f64); 21] = [
    (0, 0, 5.20094e-1),
    (1, 0, 8.50895e-2),
    (2, 0, -1.08374),
    (3, 0, -2.89555e-1),
    (0, 1, 2.22531e-1),
    (1, 1, 9.99115e-1),
    (2, 1, 1.88797),
    (3, 1, 1.26613),
    (5, 1, 1.20573e-1),
    (0, 2, -2.81378e-1),
    (1, 2, -9.06851e-1),
    (2, 2, -7.72479e-1),
    (3, 2, -4.89837e-1),
    (4, 2, -2.57040e-1),
    (0, 3, 1.61913e-1),
    (1, 3, 2.57399e-1),
    (0, 4, -3.25372e-2),
    (3, 4, 6.98452e-2),
    (4, 5, 8.72102e-3),
    (3, 6, -4.35673e-3),
    (5, 6, -5.93264e-4),
];

/// Dynamic viscosity (Pa s) at temperature `t` (K) and density `rho` (kg/m^3), IAPWS R12-08 with the critical
/// enhancement omitted (industrial form).
pub fn viscosity(t: f64, rho: f64) -> f64 {
    let (tb, rb) = (t / T_CRITICAL, rho / RHO_CRITICAL);
    let denom: f64 = MU_H.iter().enumerate().map(|(i, h)| h / tb.powi(i as i32)).sum();
    let mu0 = 100.0 * tb.sqrt() / denom;
    let s: f64 = MU_HIJ
        .iter()
        .map(|&(i, j, h)| (1.0 / tb - 1.0).powi(i) * h * (rb - 1.0).powi(j))
        .sum();
    mu0 * (rb * s).exp() * 1.0e-6
}

const LAM_L: [f64; 5] = [2.443_221e-3, 1.323_095e-2, 6.770_357e-3, -3.454_586e-3, 4.096_266e-4];
const LAM_LIJ: [[f64; 6]; 5] = [
    [
        1.603_973_57,
        -0.646_013_523,
        0.111_443_906,
        0.102_997_357,
        -0.050_412_363_4,
        0.006_098_592_58,
    ],
    [
        2.337_718_42,
        -2.788_437_78,
        1.536_161_67,
        -0.463_045_512,
        0.083_282_701_9,
        -0.007_192_012_45,
    ],
    [
        2.196_505_29,
        -4.545_807_85,
        3.557_772_44,
        -1.409_449_78,
        0.275_418_278,
        -0.020_593_881_6,
    ],
    [-1.210_513_78, 1.608_129_89, -0.621_178_141, 0.071_637_322_4, 0.0, 0.0],
    [
        -2.720_337_0,
        4.575_863_31,
        -3.183_692_45,
        1.116_834_8,
        -0.192_683_05,
        0.012_913_842,
    ],
];

/// Thermal conductivity (W/(m K)) at temperature `t` (K) and density `rho` (kg/m^3), IAPWS R15-11 without the
/// critical enhancement (accurate outside the window near the critical point).
pub fn conductivity(t: f64, rho: f64) -> f64 {
    let (tb, rb) = (t / T_CRITICAL, rho / RHO_CRITICAL);
    let denom: f64 = LAM_L.iter().enumerate().map(|(k, l)| l / tb.powi(k as i32)).sum();
    let l0 = tb.sqrt() / denom;
    let mut s = 0.0;
    for (i, row) in LAM_LIJ.iter().enumerate() {
        let inner: f64 = row.iter().enumerate().map(|(j, l)| l * (rb - 1.0).powi(j as i32)).sum();
        s += (1.0 / tb - 1.0).powi(i as i32) * inner;
    }
    1.0e-3 * l0 * (rb * s).exp()
}

/// Transport and thermodynamic properties of water at `(t, p)` bundled for a flow solver.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WaterProperties {
    /// IF97 state.
    pub state: WaterState,
    /// Dynamic viscosity (Pa s).
    pub viscosity: f64,
    /// Thermal conductivity (W/(m K)).
    pub conductivity: f64,
}

/// All properties at `(t, p)`.
pub fn water_properties(t: f64, p: f64) -> Result<WaterProperties> {
    let state = water_state(t, p)?;
    Ok(WaterProperties {
        state,
        viscosity: viscosity(t, state.density),
        conductivity: conductivity(t, state.density),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, rel: f64) -> bool {
        (a - b).abs() <= rel * b.abs()
    }

    // R7-97 Table 5 (region 1), Table 15 (region 2), Table 35 (saturation): the release's verification values.
    // Tolerance 1e-8 relative (the tables give nine digits).
    #[test]
    fn region_1_matches_the_release_verification_table() {
        let cases = [
            (
                300.0,
                3.0e6,
                0.100_215_168e-2,
                0.115_331_273e3,
                0.112_324_818e3,
                0.392_294_792,
                0.417_301_218e1,
                0.150_773_921e4,
            ),
            (
                300.0,
                80.0e6,
                0.971_180_894e-3,
                0.184_142_828e3,
                0.106_448_356e3,
                0.368_563_852,
                0.401_008_987e1,
                0.163_469_054e4,
            ),
            (
                500.0,
                3.0e6,
                0.120_241_800e-2,
                0.975_542_239e3,
                0.971_934_985e3,
                0.258_041_912e1,
                0.465_580_682e1,
                0.124_071_337e4,
            ),
        ];
        for (t, p, v, h, u, s, cp, w) in cases {
            let st = water_state(t, p).unwrap();
            assert_eq!(st.region, 1);
            assert!(close(1.0 / st.density, v, 1e-8), "v {} {v}", 1.0 / st.density);
            assert!(close(st.h / 1e3, h, 1e-8), "h {}", st.h);
            assert!(close(st.u / 1e3, u, 1e-8), "u {}", st.u);
            assert!(close(st.s / 1e3, s, 1e-8), "s {}", st.s);
            assert!(close(st.cp / 1e3, cp, 1e-8), "cp {}", st.cp);
            assert!(close(st.w, w, 1e-8), "w {}", st.w);
        }
    }

    #[test]
    fn region_2_matches_the_release_verification_table() {
        let cases = [
            (
                300.0,
                0.0035e6,
                0.394_913_866e2,
                0.254_991_145e4,
                0.241_169_160e4,
                0.852_238_967e1,
                0.191_300_162e1,
                0.427_920_172e3,
            ),
            (
                700.0,
                0.0035e6,
                0.923_015_898e2,
                0.333_568_375e4,
                0.301_262_819e4,
                0.101_749_996e2,
                0.208_141_274e1,
                0.644_289_068e3,
            ),
            (
                700.0,
                30.0e6,
                0.542_946_619e-2,
                0.263_149_474e4,
                0.246_861_076e4,
                0.517_540_298e1,
                0.103_505_092e2,
                0.480_386_523e3,
            ),
        ];
        for (t, p, v, h, u, s, cp, w) in cases {
            let st = water_state(t, p).unwrap();
            assert_eq!(st.region, 2);
            assert!(close(1.0 / st.density, v, 1e-8), "v {} {v}", 1.0 / st.density);
            assert!(close(st.h / 1e3, h, 1e-8), "h {}", st.h);
            assert!(close(st.u / 1e3, u, 1e-8), "u {}", st.u);
            assert!(close(st.s / 1e3, s, 1e-8), "s {}", st.s);
            assert!(close(st.cp / 1e3, cp, 1e-8), "cp {}", st.cp);
            assert!(close(st.w, w, 1e-8), "w {}", st.w);
        }
    }

    #[test]
    fn saturation_pressure_and_b23_match_the_release() {
        for (t, p) in [
            (300.0, 0.353_658_941e-2),
            (500.0, 0.263_889_776e1),
            (600.0, 0.123_443_146e2),
        ] {
            let ps = saturation_pressure(t).unwrap() / 1e6;
            assert!(close(ps, p, 1e-8), "{t}: {ps} vs {p}");
        }
        // B23 (Eq. 5) passes through 623.15 K, 16.5291643 MPa (Table 2 of the release)
        assert!(close(boundary_b23_pressure(623.15) / 1e6, 0.165_291_643e2, 1e-8));
        // the release states that Eq. 30 reproduces the normal boiling point: 101.325 kPa near 373.124 K
        assert!(close(saturation_pressure(373.124).unwrap(), 101_325.0, 1e-4));
    }

    // R12-08 Table 4 (critical enhancement 1) and R15-11 Table 4 (lambda_2 = 0); the tables carry 7 to 9 digits, so the tolerance
    // is 1e-7 relative (rounding of the last printed digit).
    #[test]
    fn transport_correlations_match_the_release_verification_tables() {
        let mu = [
            (298.15, 998.0, 889.735_100),
            (298.15, 1200.0, 1_437.649_467),
            (373.15, 1000.0, 307.883_622),
            (433.15, 1.0, 14.538_324),
            (433.15, 1000.0, 217.685_358),
            (873.15, 1.0, 32.619_287),
            (873.15, 100.0, 35.802_262),
            (873.15, 600.0, 77.430_195),
            (1173.15, 1.0, 44.217_245),
            (1173.15, 100.0, 47.640_433),
            (1173.15, 400.0, 64.154_608),
        ];
        for (t, rho, v) in mu {
            let got = viscosity(t, rho) * 1e6;
            assert!(close(got, v, 1e-7), "mu({t},{rho}) = {got} vs {v}");
        }
        let lam = [
            (298.15, 0.0, 18.434_188_3),
            (298.15, 998.0, 607.712_868),
            (298.15, 1200.0, 799.038_144),
            (873.15, 0.0, 79.103_465_9),
        ];
        for (t, rho, v) in lam {
            let got = conductivity(t, rho) * 1e3;
            assert!(close(got, v, 1e-7), "lambda({t},{rho}) = {got} vs {v}");
        }
    }

    #[test]
    fn unsupported_states_are_rejected() {
        assert!(water_state(650.0, 40.0e6).is_err()); // region 3
        assert!(water_state(1200.0, 1.0e5).is_err()); // region 5
        assert!(water_state(250.0, 1.0e5).is_err());
        assert!(water_state(300.0, 2.0e8).is_err());
    }
}
