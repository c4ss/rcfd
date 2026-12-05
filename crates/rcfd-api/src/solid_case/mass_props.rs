//! F-1068 (ADR 1028 D2 to D4): the optional table `[mass_properties]` of the solid case file and the file it writes.
//!
//! The table is taken out of the parsed file before the other tables and checked against a schema of its own
//! ([`mass_properties_schema`]); [`super::schema`], `intermediate_schema` and `nonlinear_schema` are unchanged. With the
//! table, `run_solid_case_any` writes, after the build and before the analysis, the mass, centre of mass and inertia tensor
//! of each named element set (`rcfd_fem::mass::set_mass_properties`), and with `axis` the moment about that axis through
//! `origin` by the parallel-axis rule. A case without the table takes every path it took before.

use super::{diag, len3, sorted_names, str_at, SolidCase, SolidSetup};
use crate::case::{collect_errors, Diagnostic};
use rcfd_core::settings::{Schema, SettingsTree};
use rcfd_fem::mass::{set_mass_properties, MassProperties};
use serde_json::{json, Value};
use std::path::Path;

/// Format name written into the mass properties file.
pub const MASS_PROPERTIES_FORMAT: &str = "rcfd-solid-mass-properties/1";

/// The material tables of the solid case, in the order their materials are added to the model.
const MATERIAL_TABLES: [&str; 4] = [
    "materials",
    "orthotropic_materials",
    "viscoelastic_materials",
    "creep_materials",
];

/// The schema of `[mass_properties]` (ADR 1028 D2), as the table `mass_properties` of an object.
pub fn mass_properties_schema() -> Schema {
    let table = Schema::object()
        .doc("The mass, centre of mass and inertia tensor of element sets (F-1068, ADR 1028)")
        .field(
            "sets",
            Schema::list(Schema::string("")).doc("The element sets (required, at least one)"),
        )
        .field(
            "axis",
            Schema::list(Schema::float(0.0))
                .doc("An axis (3 numbers, not zero): also the moment of inertia about it through origin; empty = none"),
        )
        .field(
            "origin",
            len3().doc("A point on the axis (3 lengths); empty = the origin"),
        )
        .field(
            "file",
            Schema::string("mass_properties.json").doc("The file written, in the output directory"),
        );
    Schema::object()
        .doc("The mass properties request of a solid case file (F-1068, ADR 1028)")
        .field("mass_properties", table)
}

/// The parsed file without `[mass_properties]` and that table alone (as `{"mass_properties": ...}`); `(None, None)` without
/// it.
pub(super) fn split(raw: &Value) -> (Option<Value>, Option<Value>) {
    let Some(top) = raw.as_object() else {
        return (None, None);
    };
    let Some(v) = top.get("mass_properties") else {
        return (None, None);
    };
    let mut main = top.clone();
    main.remove("mass_properties");
    (Some(Value::Object(main)), Some(json!({ "mass_properties": v })))
}

/// Checks the table against its schema and its keys (D2); returns the table with its defaults filled in.
pub(super) fn check(text: &str, table: Option<Value>, errs: &mut Vec<Diagnostic>) -> Option<Value> {
    let v = table?;
    let before = errs.len();
    collect_errors(&mass_properties_schema(), &v, "", errs);
    if errs.len() > before {
        return None;
    }
    let tree = match SettingsTree::from_json(mass_properties_schema(), &v) {
        Ok(t) => t,
        Err(e) => {
            errs.push(diag(text, "mass_properties", e.to_string()));
            return None;
        }
    };
    let filled = tree.to_json()["mass_properties"].clone();
    let n = |k: &str| filled[k].as_array().map_or(0, Vec::len);
    if n("sets") == 0 {
        errs.push(diag(text, "mass_properties.sets", "required: at least one element set"));
    }
    let axis: Vec<f64> = filled["axis"]
        .as_array()
        .map_or(Vec::new(), |a| a.iter().filter_map(Value::as_f64).collect());
    if !(axis.is_empty() || (axis.len() == 3 && axis.iter().all(|x| x.is_finite()) && axis.iter().any(|&x| x != 0.0))) {
        errs.push(diag(
            text,
            "mass_properties.axis",
            "expected 3 finite numbers, not all zero",
        ));
    }
    if !(n("origin") == 0 || n("origin") == 3) {
        errs.push(diag(
            text,
            "mass_properties.origin",
            format!("expected 3 values, got {}", n("origin")),
        ));
    }
    if str_at(&filled, "file").is_empty() {
        errs.push(diag(text, "mass_properties.file", "required: a file name"));
    }
    Some(filled)
}

fn three(v: &Value) -> Option<[f64; 3]> {
    let a: Vec<f64> = v.as_array()?.iter().filter_map(Value::as_f64).collect();
    (a.len() == 3).then(|| [a[0], a[1], a[2]])
}

impl SolidCase {
    /// The tables `<table>.<name>` of the case's materials on the element set `element_set` of the model, in the order of
    /// [`MATERIAL_TABLES`] and the names (ADR 1028 D4).
    fn material_tables_on(&self, element_set: &str) -> Vec<String> {
        let mut out = Vec::new();
        for table in MATERIAL_TABLES {
            let Some(t) = self.raw.get(table) else {
                continue;
            };
            for name in sorted_names(t) {
                let set = t[&name].get("element_set").and_then(Value::as_str).unwrap_or("all");
                if set == element_set {
                    out.push(format!("{table}.{name}"));
                }
            }
        }
        out
    }

    /// The material tables of the elements of `set`, in the order of first use; and those whose density is not finite
    /// and positive.
    fn set_materials(&self, setup: &SolidSetup, elements: &[usize]) -> (Vec<String>, Vec<String>) {
        let model = &setup.model;
        let (mut used, mut missing) = (Vec::new(), Vec::new());
        let Ok(index) = model.material_indices() else {
            return (used, missing);
        };
        let mut seen = vec![false; model.materials().len()];
        for &e in elements {
            let k = index[e];
            if seen[k] {
                continue;
            }
            seen[k] = true;
            let (on, material) = &model.materials()[k];
            let names = self.material_tables_on(on);
            let names = if names.is_empty() {
                vec![format!("(on element set '{on}')")]
            } else {
                names
            };
            let rho = material.density();
            if !(rho.is_finite() && rho > 0.0) {
                missing.extend(names.iter().cloned());
            }
            used.extend(names);
        }
        (used, missing)
    }

    /// The mass properties of the element set `set` of the built case (F-1068, ADR 1028 D3 and D4): refused, with the
    /// message, for an unknown set and for a material on the set without a positive density, named by its table.
    pub fn set_mass_properties(&self, setup: &SolidSetup, set: &str) -> Result<MassProperties, String> {
        let mesh = setup.model.mesh();
        let Some(elements) = mesh.element_set(set) else {
            let known: Vec<&str> = mesh.element_set_names().collect();
            return Err(format!(
                "element set '{set}' does not exist (element sets: {})",
                known.join(", ")
            ));
        };
        let (_, missing) = self.set_materials(setup, elements);
        if !missing.is_empty() {
            let list: Vec<String> = missing.iter().map(|m| format!("'{m}'")).collect();
            return Err(format!(
                "the mass properties of element set '{set}' need a density: material {} has none",
                list.join(", ")
            ));
        }
        set_mass_properties(&setup.model, set).map_err(|e| e.to_string())
    }

    /// The content of the mass properties file (D3), `None` without `[mass_properties]`; a refused set is a diagnostic at
    /// `mass_properties.sets`.
    pub fn mass_properties_report(&self, setup: &SolidSetup) -> Result<Option<Value>, Vec<Diagnostic>> {
        let Some(mp) = &self.mass_properties else {
            return Ok(None);
        };
        let t = self.text.as_str();
        let axis = three(&mp["axis"]);
        let origin = three(&mp["origin"]).unwrap_or([0.0; 3]);
        let mut sets = Vec::new();
        let mut errs = Vec::new();
        for set in mp["sets"].as_array().into_iter().flatten().filter_map(Value::as_str) {
            let props = match self.set_mass_properties(setup, set) {
                Ok(p) => p,
                Err(m) => {
                    errs.push(diag(t, "mass_properties.sets", m));
                    continue;
                }
            };
            let elements = setup.model.mesh().element_set(set).map_or(0, <[usize]>::len);
            let (materials, _) = self.set_materials(setup, setup.model.mesh().element_set(set).unwrap_or(&[]));
            let mut entry = json!({
                "set": set,
                "elements": elements,
                "materials": materials,
                "mass": props.mass,
                "centre": props.centre,
                "inertia": props.inertia,
            });
            if let Some(a) = axis {
                match props.inertia_about(a, origin) {
                    Ok(i) => {
                        entry["axis"] = json!(a);
                        entry["origin"] = json!(origin);
                        entry["inertia_about_axis"] = json!(i);
                    }
                    Err(e) => errs.push(diag(t, "mass_properties.axis", e.to_string())),
                }
            }
            sets.push(entry);
        }
        if !errs.is_empty() {
            return Err(errs);
        }
        Ok(Some(json!({
            "format": MASS_PROPERTIES_FORMAT,
            "title": setup.title,
            "sets": sets,
        })))
    }
}

/// Writes the mass properties file into `dir` when the case has `[mass_properties]` (D3); nothing otherwise.
pub(super) fn write(case: &SolidCase, setup: &SolidSetup, dir: &Path) -> Result<(), Vec<Diagnostic>> {
    let Some(report) = case.mass_properties_report(setup)? else {
        return Ok(());
    };
    let name = case.mass_properties.as_ref().map_or("", |m| str_at(m, "file"));
    let p = dir.join(name);
    let text = serde_json::to_string_pretty(&report).expect("a JSON value serialises");
    std::fs::write(&p, text).map_err(|e| {
        vec![diag(
            &case.text,
            "mass_properties.file",
            format!("{}: {e}", p.display()),
        )]
    })
}
