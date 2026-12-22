//! F-533 (ADR 1271): `fatigue.fields = true` writes the life, the damage rate and the safety factor of the `[fatigue]` run at
//! the nodes into the `.vtu`. The key is read from the raw file by its own reader outside the schema (D2, as
//! `rotating.campbell`, ADR 0920 D1). Every number is copied from the run's [`FatigueField`]; a case without the key takes the
//! path it took before.

use super::{diag, str_at, Diagnostic, SolidCase};
use rcfd_fem::fatigue::FatigueField;
use serde_json::Value;

const KEY: &str = "fatigue.fields";

/// The tables taken out without `fatigue.fields` (D2); a file without it is returned as it is.
pub(super) fn without_fields(mut ext: Value) -> Value {
    if let Some(o) = ext.get_mut("fatigue").and_then(Value::as_object_mut) {
        o.remove("fields");
    }
    ext
}

impl SolidCase {
    /// `fatigue.fields`; absent: false (D1).
    pub(super) fn fatigue_fields(&self) -> bool {
        self.raw["fatigue"]["fields"].as_bool().unwrap_or(false)
    }

    /// The refusals of `fatigue.fields` (D3).
    pub(super) fn fatigue_fields_errors(&self) -> Option<Diagnostic> {
        let v = self.raw.get("fatigue")?.get("fields")?;
        match v.as_bool() {
            None => Some(diag(&self.text, KEY, format!("expected boolean, got {v}"))),
            Some(true) if str_at(&self.data()["output"], "vtu").is_empty() => Some(diag(
                &self.text,
                KEY,
                "requires output.vtu: the fields are written in the .vtu",
            )),
            Some(_) => None,
        }
    }
}

/// The point arrays of a field (D1): `life` (cycles, `inf` for an infinite life), `damage_rate` (1/s) and, with a design
/// life, `safety_factor`.
pub(super) fn arrays(field: &FatigueField) -> Vec<(&'static str, Vec<f64>)> {
    let mut out = vec![
        ("life", field.points.iter().map(|p| p.life).collect()),
        (
            "damage_rate",
            (0..field.points.len()).map(|p| field.damage_rate(p)).collect(),
        ),
    ];
    let safety: Option<Vec<f64>> = field.points.iter().map(|p| p.safety_factor).collect();
    out.extend(safety.map(|s| ("safety_factor", s)));
    out
}
