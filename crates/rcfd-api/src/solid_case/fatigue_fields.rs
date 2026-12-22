//! F-533 (ADR 1271): `fatigue.fields = true` writes the life, the damage rate and the safety factor of the `[fatigue]` run at
//! the nodes into the `.vtu`. The key is in the schema since ADR 1307. Every number is copied from the run's [`FatigueField`]; a case without the key takes the
//! path it took before.

use super::{diag, opt_in, str_at, Diagnostic, SolidCase};
use rcfd_core::settings::Schema;
use rcfd_fem::fatigue::FatigueField;

const KEY: &str = "fatigue.fields";

/// The schema of the key.
pub(super) fn key() -> Schema {
    opt_in(Schema::boolean(false))
        .doc("Writes the life, the damage rate and the safety factor at the nodes into the .vtu (ADR 1271)")
}

impl SolidCase {
    /// `fatigue.fields`; absent: false (D1).
    pub(super) fn fatigue_fields(&self) -> bool {
        self.raw["fatigue"]["fields"].as_bool().unwrap_or(false)
    }

    /// The refusals of `fatigue.fields` (D3).
    pub(super) fn fatigue_fields_errors(&self) -> Option<Diagnostic> {
        let refused = self.fatigue_fields() && str_at(&self.data()["output"], "vtu").is_empty();
        refused.then(|| {
            diag(
                &self.text,
                KEY,
                "requires output.vtu: the fields are written in the .vtu",
            )
        })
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
