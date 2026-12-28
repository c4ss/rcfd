//! F-605 (ADR 1537): `[fatigue]` with `method` beside `[random_vibration]`: the damage rate and the life of a Gaussian stress,
//! a component or the normal stress on a plane, at every integration point. The numbers are those of
//! [`RandomStress::moments`] or [`RandomStress::combination_moments`] and of the narrow-band or Dirlik rate of [`Moments`].
//! `[fatigue]` without `method` is the analysis of ADR 0872 and takes the path it took before.

use super::{diag, direction_ok, f64_at, floats, opt_in, str_at, Diagnostic, SolidCase};
use rcfd_core::settings::Schema;
use rcfd_core::vec3::Vec3;
use rcfd_fem::fatigue::SnCurve;
use rcfd_fem::random::{Moments, RandomStress};

use serde_json::{json, Map, Value};

const METHOD: &str = "fatigue.method";
const STRESS: &str = "fatigue.stress";
const NORMAL: &str = "fatigue.plane_normal";
const TABLE: &str = "fatigue.table";
/// The file without `fatigue.table`.
const FILE: &str = "fatigue.csv";
/// The components in the order of [`RandomStress`].
const COMPONENTS: [&str; 6] = ["xx", "yy", "zz", "xy", "yz", "zx"];
/// The keys of `[fatigue]` that only the analysis of ADR 0872 reads (D4).
const HARMONIC_KEYS: [&str; 11] = [
    "mean_loads",
    "alternating_loads",
    "states",
    "frequency",
    "endurance",
    "mean_stress",
    "ultimate_strength",
    "yield_strength",
    "equivalent",
    "design_life",
    "fields",
];
/// A mean square below this share of the sum of the magnitudes it is made of is rounding, not a stress (D6).
const ROUNDING: f64 = 1e-12;
const ASSUMPTIONS: &str = "Gaussian stress of zero mean, linear damage, no mean-stress correction, no endurance limit";

/// The table `[fatigue]` with the keys of D7.
pub(super) fn fields(table: Schema) -> Schema {
    let text = |doc: &str| opt_in(Schema::string("")).doc(doc);
    table
        .field(
            "method",
            text(
                "\"narrow-band\" or \"dirlik\": the damage rate and life of the stress of [random_vibration] instead of the \
                 two load cases (ADR 1537)",
            ),
        )
        .field(
            "stress",
            text("method: xx, yy, zz, xy, yz, zx, or normal with plane_normal (required with method)"),
        )
        .field(
            "plane_normal",
            opt_in(Schema::list(Schema::float(0.0)))
                .doc("stress = normal: the normal of the plane (3 numbers, any length)"),
        )
        .field(
            "table",
            text("method: the CSV file of the rate and life per integration point (without the key fatigue.csv)"),
        )
}

/// How the rate is computed from the moments.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SpectralMethod {
    /// [`Moments::narrow_band_damage_rate`].
    NarrowBand,
    /// [`Moments::broadband_damage_rate`].
    Dirlik,
}

/// The stress of a spectral fatigue request.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum SpectralStress {
    /// A component, 0 to 5 for xx, yy, zz, xy, yz, zx.
    Component(usize),
    /// The normal stress on the plane with this unit normal.
    Normal(Vec3),
}

/// `[fatigue]` with `method` (ADR 1537).
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct SpectralFatigue {
    /// The method.
    pub method: SpectralMethod,
    /// The stress.
    pub stress: SpectralStress,
    /// `sigma_f` of the Basquin curve, Pa.
    pub fatigue_strength: f64,
    /// `b` of the Basquin curve.
    pub fatigue_exponent: f64,
    /// `m` of the same curve as `N = c S^-m`.
    pub m: f64,
    /// `c` of the same curve as `N = c S^-m`.
    pub c: f64,
    /// The file of the table.
    pub table: String,
}

/// The result at an integration point.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct SpectralPoint {
    /// The position, m.
    pub position: Vec3,
    /// The root-mean-square of the stress, Pa.
    pub rms: f64,
    /// Its zero up-crossing rate, Hz; `None` without stress.
    pub zero_crossing_rate: Option<f64>,
    /// The damage per second.
    pub damage_rate: f64,
    /// `1/damage_rate`, s; infinite without damage.
    pub life: f64,
}

/// The weights `w` of `n . sigma n = w . sigma` in the order of [`COMPONENTS`].
fn plane_weights(n: Vec3) -> [f64; 6] {
    [
        n[0] * n[0],
        n[1] * n[1],
        n[2] * n[2],
        2.0 * n[0] * n[1],
        2.0 * n[1] * n[2],
        2.0 * n[2] * n[0],
    ]
}

/// The vector at unit length.
fn unit(n: &[f64]) -> Vec3 {
    let largest = n.iter().fold(0.0f64, |m, x| m.max(x.abs()));
    let s: Vec3 = std::array::from_fn(|i| n[i] / largest);
    let length = (s[0] * s[0] + s[1] * s[1] + s[2] * s[2]).sqrt();
    s.map(|x| x / length)
}

impl SpectralFatigue {
    /// The moments of the stress at point `p` and the size its mean square is made of (D6).
    fn moments(&self, s: &RandomStress, p: usize) -> rcfd_fem::error::Result<(Moments, f64)> {
        match self.stress {
            SpectralStress::Component(c) => s.moments(p, c).map(|m| (m, m.m0)),
            SpectralStress::Normal(n) => {
                let w = plane_weights(n);
                let m = s.combination_moments(p, &w)?;
                let c = &s.covariance[p];
                let size = (0..36).map(|k| (w[k / 6] * c[k / 6][k % 6] * w[k % 6]).abs()).sum();
                Ok((m, size))
            }
        }
    }

    fn point(&self, s: &RandomStress, p: usize) -> Result<SpectralPoint, String> {
        let at = |e: rcfd_fem::FemError| format!("integration point {p}: {e}");
        let (m, size) = self.moments(s, p).map_err(at)?;
        let position = s.positions[p];
        if m.m0 <= ROUNDING * size {
            return Ok(SpectralPoint {
                position,
                rms: m.m0.max(0.0).sqrt(),
                zero_crossing_rate: None,
                damage_rate: 0.0,
                life: f64::INFINITY,
            });
        }
        let rate = match self.method {
            SpectralMethod::NarrowBand => m.narrow_band_damage_rate(self.m, self.c),
            SpectralMethod::Dirlik => m.broadband_damage_rate(self.m, self.c),
        }
        .map_err(at)?;
        if !rate.is_finite() {
            return Err(format!(
                "integration point {p}: the damage rate of an rms stress of {:e} Pa is not a finite number",
                m.rms()
            ));
        }
        Ok(SpectralPoint {
            position,
            rms: m.rms(),
            zero_crossing_rate: Some(m.zero_crossing_rate().map_err(at)?),
            damage_rate: rate,
            life: 1.0 / rate,
        })
    }

    /// The result at every integration point; the text of the first refusal otherwise.
    pub(super) fn evaluate(&self, s: &RandomStress) -> Result<Vec<SpectralPoint>, String> {
        (0..s.covariance.len()).map(|p| self.point(s, p)).collect()
    }

    /// `fatigue` of the report (D5).
    pub(super) fn report(&self, points: &[SpectralPoint]) -> Value {
        let mut r = Map::new();
        let method = match self.method {
            SpectralMethod::NarrowBand => "narrow-band",
            SpectralMethod::Dirlik => "dirlik",
        };
        r.insert("method".into(), json!(method));
        match self.stress {
            SpectralStress::Component(c) => {
                r.insert("stress".into(), json!(COMPONENTS[c]));
            }
            SpectralStress::Normal(n) => {
                r.insert("stress".into(), json!("normal"));
                r.insert("plane_normal".into(), json!(n));
            }
        }
        r.insert(
            "curve".into(),
            json!({"fatigue_strength": self.fatigue_strength, "fatigue_exponent": self.fatigue_exponent,
                   "m": self.m, "c": self.c}),
        );
        r.insert("assumptions".into(), json!(ASSUMPTIONS));
        r.insert("points".into(), json!(points.len()));
        let without = points.iter().filter(|x| x.zero_crossing_rate.is_none()).count();
        r.insert("points_without_stress".into(), json!(without));
        let mut worst: Option<usize> = None;
        for (p, x) in points.iter().enumerate() {
            if x.damage_rate > worst.map_or(0.0, |w| points[w].damage_rate) {
                worst = Some(p);
            }
        }
        if let Some(p) = worst {
            let x = &points[p];
            r.insert(
                "largest_damage".into(),
                json!({"point": p, "position": x.position, "rms": x.rms, "zero_crossing_rate": x.zero_crossing_rate,
                       "damage_rate": x.damage_rate, "life": x.life}),
            );
        }
        Value::Object(r)
    }
}

/// The table (D5): one row per integration point, the numbers as in the stress table of ADR 1278.
pub(super) fn csv(points: &[SpectralPoint]) -> String {
    let mut out = String::from("point,x,y,z,rms,zero_crossing_rate,damage_rate,life\n");
    for (p, x) in points.iter().enumerate() {
        let nu = x.zero_crossing_rate.map_or(String::new(), |r| format!("{r:e}"));
        let [a, b, c] = x.position;
        out.push_str(&format!(
            "{p},{a:e},{b:e},{c:e},{:e},{nu},{:e},{:e}\n",
            x.rms, x.damage_rate, x.life
        ));
    }
    out
}

fn method_of(text: &str) -> Option<SpectralMethod> {
    match text {
        "narrow-band" => Some(SpectralMethod::NarrowBand),
        "dirlik" => Some(SpectralMethod::Dirlik),
        _ => None,
    }
}

impl SolidCase {
    /// `[fatigue]` with `method`: no analysis of its own (D1).
    pub(super) fn spectral_fatigue(&self) -> bool {
        self.given(METHOD)
    }

    /// The refusals of the keys of this module (D1 to D5).
    pub(super) fn spectral_fatigue_errors(&self) -> Vec<Diagnostic> {
        let t = &self.text;
        let mut out = Vec::new();
        if !self.given("fatigue") {
            return out;
        }
        if !self.spectral_fatigue() {
            for k in [STRESS, NORMAL, TABLE] {
                if self.given(k) {
                    out.push(diag(t, k, "is read only with fatigue.method"));
                }
            }
            return out;
        }
        let v = &self.ext()["fatigue"];
        let method = str_at(v, "method");
        if method_of(method).is_none() {
            let m = format!("unknown method '{method}' (known: narrow-band, dirlik)");
            out.push(diag(t, METHOD, m));
        }
        if !self.given("random_vibration") {
            out.push(diag(
                t,
                METHOD,
                "requires [random_vibration]: the stress is its response",
            ));
        } else if self.raw["random_vibration"]["stress"] != true {
            out.push(diag(t, METHOD, "requires random_vibration.stress = true"));
        }
        for k in HARMONIC_KEYS {
            let key = format!("fatigue.{k}");
            if self.given(&key) {
                out.push(diag(
                    t,
                    &key,
                    format!("is not read with fatigue.method ({ASSUMPTIONS})"),
                ));
            }
        }
        out.extend(self.spectral_stress_errors(v));
        out.extend(self.spectral_curve_errors(v));
        out.extend(self.spectral_table_error());
        out
    }

    fn spectral_stress_errors(&self, v: &Value) -> Option<Diagnostic> {
        let t = &self.text;
        let known = "xx, yy, zz, xy, yz, zx, or normal with plane_normal";
        if !self.given(STRESS) {
            return Some(diag(t, STRESS, format!("required with fatigue.method: {known}")));
        }
        match str_at(v, "stress") {
            "normal" if !self.given(NORMAL) => {
                Some(diag(t, NORMAL, "required with stress = normal: the normal of the plane"))
            }
            "normal" => {
                (!direction_ok(&floats(v, "plane_normal"))).then(|| diag(t, NORMAL, "expected 3 finite numbers, not all zero"))
            }
            // the reason of RandomStress::von_mises_broadband_damage_rate (ADR 0516)
            "von-mises" | "von_mises" => Some(diag(
                t,
                STRESS,
                format!(
                    "the von Mises equivalent stress is not Gaussian (a non-negative square root of a quadratic form of the \
                     Gaussian stress), so neither method applies to it (ADR 0516); use {known}"
                ),
            )),
            s if COMPONENTS.contains(&s) => self
                .given(NORMAL)
                .then(|| diag(t, NORMAL, format!("applies to stress = normal, not to {s}"))),
            s => Some(diag(t, STRESS, format!("unknown stress '{s}' (known: {known})"))),
        }
    }

    fn spectral_curve_errors(&self, v: &Value) -> Vec<Diagnostic> {
        let t = &self.text;
        let (sk, bk) = ("fatigue.fatigue_strength", "fatigue.fatigue_exponent");
        let (s, b) = (f64_at(v, "fatigue_strength"), f64_at(v, "fatigue_exponent"));
        let mut out = Vec::new();
        if !self.given(sk) {
            out.push(diag(t, sk, "required: sigma_f of the Basquin curve of the material"));
        } else if !(s.is_finite() && s > 0.0) {
            out.push(diag(t, sk, format!("{s} must be positive and finite")));
        }
        if !self.given(bk) {
            out.push(diag(t, bk, "required: b of the Basquin curve of the material"));
        } else if !(b.is_finite() && b < 0.0) {
            out.push(diag(t, bk, format!("{b} must be negative and finite")));
        }
        if out.is_empty() && power_law(s, b).is_none() {
            let m = format!(
                "the curve N = c S^-m with m = {:e} has a constant c outside the numbers",
                -1.0 / b
            );
            out.push(diag(t, bk, m));
        }
        out
    }

    /// The name of the table, `fatigue.csv` without the key.
    fn spectral_table(&self) -> &str {
        self.raw["fatigue"]["table"].as_str().unwrap_or(FILE)
    }

    fn spectral_table_error(&self) -> Option<Diagnostic> {
        let name = self.spectral_table();
        let rv = &self.raw["random_vibration"];
        let message = if name.is_empty() {
            "expected a file name, got an empty text".to_string()
        } else if name == str_at(&self.data()["output"], "report") {
            format!("'{name}' is the name of output.report")
        } else {
            let key = ["table", "stress_table"].into_iter().find(|k| rv[*k] == name)?;
            format!("'{name}' is the name of random_vibration.{key}")
        };
        let at = if self.given(TABLE) { TABLE } else { METHOD };
        Some(diag(&self.text, at, message))
    }

    /// The request of a case without refusals; `None` without `fatigue.method`.
    pub(super) fn spectral_fatigue_setup(&self) -> Option<SpectralFatigue> {
        if !self.spectral_fatigue() {
            return None;
        }
        let v = &self.ext()["fatigue"];
        let (fatigue_strength, fatigue_exponent) = (f64_at(v, "fatigue_strength"), f64_at(v, "fatigue_exponent"));
        let (m, c) = power_law(fatigue_strength, fatigue_exponent)?;
        let stress = match str_at(v, "stress") {
            "normal" => SpectralStress::Normal(unit(&floats(v, "plane_normal"))),
            s => SpectralStress::Component(COMPONENTS.iter().position(|c| *c == s)?),
        };
        Some(SpectralFatigue {
            method: method_of(str_at(v, "method"))?,
            stress,
            fatigue_strength,
            fatigue_exponent,
            m,
            c,
            table: self.spectral_table().to_string(),
        })
    }
}

/// `(m, c)` of the Basquin curve as `N = c S^-m`; `None` where `c` is not a positive finite number.
fn power_law(strength: f64, exponent: f64) -> Option<(f64, f64)> {
    let (m, c) = SnCurve::basquin(strength, exponent).ok()?.power_law()?;
    (m.is_finite() && c.is_finite() && c > 0.0).then_some((m, c))
}
