//! F-565 (ADR 1278): the keys `random_vibration.stress_table` (D1) and `table` (D6), `random_vibration.patterns` with
//! `random_vibration.correlation` (D2), in the schema since ADR 1307, and `[analysis] type = "random"` (D3), read from the raw
//! file. A case without them takes the path it took before.

use super::{diag, opt_in, str_at, strings, Diagnostic, Part2Analysis, Part2Outcome, Part2Run, SolidCase};
use rcfd_core::settings::Schema;
use rcfd_fem::error::Result as FemResult;
use rcfd_fem::loads::nodal_load_vector;
use rcfd_fem::random::{Excitation, RandomResponse, RandomStress, Spectrum};
use rcfd_fem::{Load, SolidModel};
use serde_json::Value;

const TABLE: &str = "random_vibration";
const PATTERNS: &str = "random_vibration.patterns";
const CORRELATION: &str = "random_vibration.correlation";

fn is_random(raw: &Value) -> bool {
    raw["analysis"]["type"] == "random"
}

/// The main tables without `[analysis]` where its type is `random` (D3); `None` where there is nothing to take out.
pub(super) fn without_analysis(main: &Value) -> Option<Value> {
    is_random(main).then(|| {
        let mut v = main.clone();
        if let Some(o) = v.as_object_mut() {
            o.remove("analysis");
        }
        v
    })
}

/// The table `[random_vibration]` with the keys of D1, D2 and D6.
pub(super) fn fields(table: Schema) -> Schema {
    let file = |doc: &str| opt_in(Schema::string("")).doc(doc);
    table
        .field(
            "table",
            file("A CSV file of the root-mean-square response of every output (ADR 1278)"),
        )
        .field(
            "stress_table",
            file("stress = true: a CSV file of the root-mean-square stresses (ADR 1278)"),
        )
        .field(
            "patterns",
            opt_in(Schema::list(Schema::string("")))
                .doc("excitation = force: the loads that are patterns of their own, by name (ADR 1278)"),
        )
        .field(
            "correlation",
            opt_in(Schema::list(Schema::list(Schema::float(0.0))))
                .doc("The correlation matrix of the patterns, row by row; without the key they are independent"),
        )
}

/// The matrix of `random_vibration.correlation`; a text for a value that is not a list of lists of numbers.
fn matrix(v: &Value) -> Result<Vec<Vec<f64>>, String> {
    let rows = v
        .as_array()
        .ok_or_else(|| format!("expected a list of rows of numbers, got {v}"))?;
    let row = |(i, r): (usize, &Value)| -> Result<Vec<f64>, String> {
        r.as_array()
            .ok_or_else(|| format!("row {i}: expected a list of numbers, got {r}"))?
            .iter()
            .enumerate()
            .map(|(j, x)| {
                x.as_f64()
                    .ok_or_else(|| format!("entry ({i}, {j}): expected a number, got {x}"))
            })
            .collect()
    };
    rows.iter().enumerate().map(row).collect()
}

impl SolidCase {
    /// `[analysis] type = "random"` beside its table (D3).
    pub(super) fn random_type(&self) -> bool {
        is_random(&self.raw) && self.given(TABLE)
    }

    /// The file name at `random_vibration.<key>` (`table` or `stress_table`); `None` without the key.
    pub(super) fn random_table(&self, key: &str) -> Option<String> {
        self.raw[TABLE][key].as_str().map(str::to_string)
    }

    /// The refusals of a file name of D1 or D6.
    fn table_error(&self, key: &str) -> Option<Diagnostic> {
        let raw = &self.raw[TABLE];
        let v = raw.get(key)?;
        let message = match v.as_str() {
            None => return None,
            Some("") => "expected a file name, got an empty text".to_string(),
            Some(_) if key == "stress_table" && raw["stress"] != true => "requires stress = true".to_string(),
            Some(name) if name == str_at(&self.data()["output"], "report") => {
                format!("'{name}' is the name of output.report")
            }
            Some(name) if key == "table" && raw["stress_table"] == name => {
                format!("'{name}' is the name of stress_table")
            }
            Some(_) => return None,
        };
        Some(diag(&self.text, &format!("{TABLE}.{key}"), message))
    }

    /// The refusals of the keys of this module (D1 to D3, D6) and of a zero on a log-log table (D5).
    pub(super) fn random_key_errors(&self) -> Vec<Diagnostic> {
        let t = &self.text;
        let mut out = Vec::new();
        if is_random(&self.raw) {
            if !self.given(TABLE) {
                out.push(diag(
                    t,
                    "analysis.type",
                    "\"random\" requires the table [random_vibration]",
                ));
            }
            for k in self.raw["analysis"].as_object().into_iter().flatten().map(|(k, _)| k) {
                if k != "type" {
                    out.push(diag(
                        t,
                        &format!("analysis.{k}"),
                        "does not apply to type = random: its settings are in [random_vibration]",
                    ));
                }
            }
        }
        if !self.given(TABLE) {
            return out;
        }
        let raw = &self.raw[TABLE];
        out.extend(
            ["table", "stress_table"]
                .into_iter()
                .filter_map(|k| self.table_error(k)),
        );
        if raw["interpolation"] == "log_log" {
            for k in ["spectrum_frequencies", "spectrum_values"] {
                for (j, x) in raw[k].as_array().into_iter().flatten().enumerate() {
                    if x.as_f64() == Some(0.0) {
                        out.push(diag(
                            t,
                            &format!("{TABLE}.{k}"),
                            format!("index {j} is 0: a log_log table takes positive values only"),
                        ));
                    }
                }
            }
        }
        out.extend(self.pattern_errors());
        out
    }

    /// The refusals of `patterns` and `correlation` (D2).
    fn pattern_errors(&self) -> Vec<Diagnostic> {
        let t = &self.text;
        let raw = &self.raw[TABLE];
        let mut out = Vec::new();
        let Some(patterns) = raw.get("patterns") else {
            if raw.get("correlation").is_some() {
                out.push(diag(
                    t,
                    CORRELATION,
                    "requires patterns: the loads its rows and columns belong to",
                ));
            }
            return out;
        };
        let names = strings(raw, "patterns");
        if names.is_empty() || patterns.as_array().map(Vec::len) != Some(names.len()) {
            out.push(diag(
                t,
                PATTERNS,
                format!("expected a list of names of loads, at least one, got {patterns}"),
            ));
            return out;
        }
        if raw["excitation"] == "base" {
            out.push(diag(t, PATTERNS, "applies to excitation = force"));
            return out;
        }
        let loads = super::sorted_names(&self.data()["loads"]);
        for (i, n) in names.iter().enumerate() {
            if !loads.contains(n) {
                out.push(diag(
                    t,
                    PATTERNS,
                    format!("index {i}: load '{n}' does not exist (loads: {})", loads.join(", ")),
                ));
            } else if names[..i].contains(n) {
                out.push(diag(t, PATTERNS, format!("index {i}: load '{n}' is given twice")));
            }
        }
        for n in loads.iter().filter(|n| !names.contains(n)) {
            out.push(diag(t, PATTERNS, format!("load '{n}' of the case is in no pattern")));
        }
        if let Some(v) = raw.get("correlation") {
            // The library's own check, which needs no model: `Excitation::forces` reads the matrix and the counts alone.
            let checked = matrix(v).and_then(|rho| {
                Spectrum::flat(0.0, 1.0, 1.0)
                    .and_then(|s| Excitation::forces(vec![Vec::new(); names.len()], vec![s; names.len()], Some(rho)))
                    .map_err(|e| e.to_string())
            });
            out.extend(checked.err().map(|m| diag(t, CORRELATION, m)));
        }
        out
    }

    /// The force excitation of `[random_vibration]`: one pattern per name of `patterns` (D2), else the one pattern of all
    /// loads of the case.
    pub(super) fn random_forces(
        &self,
        model: &SolidModel,
        unloaded: Option<&SolidModel>,
        named_loads: &[(String, Load)],
        spectrum: Spectrum,
    ) -> FemResult<Excitation> {
        let names = strings(&self.raw[TABLE], "patterns");
        let Some(unloaded) = unloaded.filter(|_| !names.is_empty()) else {
            return nodal_load_vector(model, &[]).map(|p| Excitation::force(p, spectrum));
        };
        let patterns = names
            .iter()
            .filter_map(|n| named_loads.iter().find(|(name, _)| name == n))
            .map(|(_, load)| {
                let mut single = unloaded.clone();
                single.add_load(load.clone())?;
                nodal_load_vector(&single, &[])
            })
            .collect::<FemResult<Vec<_>>>()?;
        let spectra = vec![spectrum; patterns.len()];
        let correlation = self.raw[TABLE].get("correlation").and_then(|v| matrix(v).ok());
        Excitation::forces(patterns, spectra, correlation)
    }
}

/// The output table (D6): one row per `(node, component)`, the numbers as in [`stress_csv`].
pub(super) fn output_csv(outputs: &[(usize, usize)], r: &RandomResponse) -> String {
    let mut out = String::from("node,component,m0,rms,zero_crossing_rate\n");
    for ((n, c), m) in outputs.iter().zip(&r.moments) {
        let rate = m.zero_crossing_rate().map_or(String::new(), |x| format!("{x:e}"));
        out.push_str(&format!("{n},{c},{:e},{:e},{rate}\n", m.m0, m.rms()));
    }
    out
}

/// The stress table (D1): one row per integration point, every number in the shortest form that reads back to its bits.
pub(super) fn stress_csv(s: &RandomStress) -> String {
    let mut out = String::from("point,x,y,z,rms_xx,rms_yy,rms_zz,rms_xy,rms_yz,rms_zx,rms_von_mises,von_mises_rate\n");
    for (p, x) in s.positions.iter().enumerate() {
        out.push_str(&p.to_string());
        let rms = (0..6).map(|c| s.rms(p, c));
        for v in x.iter().copied().chain(rms).chain([s.rms_von_mises(p)]) {
            out.push_str(&format!(",{v:e}"));
        }
        out.push(',');
        if let Some(rate) = s.von_mises_rate(p) {
            out.push_str(&format!("{rate:e}"));
        }
        out.push('\n');
    }
    out
}

/// The tables a run writes: `(key, file name, text)`; none without the keys.
pub(super) fn tables(run: &Part2Run) -> Vec<(&'static str, String, String)> {
    let (
        Part2Outcome::Random { response, .. },
        Some(Part2Analysis::Random {
            outputs,
            table,
            stress_table,
            ..
        }),
    ) = (&run.outcome, &run.setup.time_random)
    else {
        return Vec::new();
    };
    let first = table
        .iter()
        .map(|n| ("table", n.clone(), output_csv(outputs, response)));
    let stress = stress_table.iter().zip(&response.stress);
    first
        .chain(stress.map(|(n, s)| ("stress_table", n.clone(), stress_csv(s))))
        .collect()
}
