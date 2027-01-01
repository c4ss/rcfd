//! F-1575 (ADR 1669): the table `[temperature]` of the solid case file: a temperature field as a load of the static analysis
//! (uniform, from a file, or from the case's own steady heat solution), and tables of the isotropic materials over
//! temperature.
//!
//! The table is taken out of the parsed file before the others and checked by a schema of its own ([`temperature_schema`]).
//! `build` puts the tables into the materials and a given field into the loads; a heat solution is computed by the run, and
//! its field becomes the load then. A case without the table takes every path it took before.

use super::*;
use rcfd_fem::conduction::{Boundary, Conduction, Conductivity, Fault, HeatContact};
use rcfd_fem::thermal::temperature_field;
use rcfd_io::vtk::FeArray;

/// The tables a temperature does not go with.
pub(super) const REFUSED_TABLES: [&str; 7] = [
    "cyclic",
    "load_only",
    "mode_stress",
    "radiated_sound",
    "reduction",
    "shell_sections",
    "superelements",
];

/// The columns of a material table: the key, and the column of [`Material::Tabulated`].
const COLUMNS: [(&str, &str); 3] = [
    ("youngs_modulus", "e"),
    ("poisson_ratio", "nu"),
    ("expansion", "expansion"),
];

/// The column of the hardening (ADR 1794).
const HARDENING: &str = "hardening";

/// `[temperature]` of a built case.
#[derive(Debug, Clone, PartialEq)]
pub struct TemperatureSetup {
    /// The temperature without thermal strain, K.
    pub reference: f64,
    /// The heat problem still to be solved, its boundaries and contacts in ascending order of their names; `None` for a
    /// given field, and after the run.
    pub heat: Option<Conduction>,
    /// How far the surfaces of each contact may lie apart, m, where the case says it (ADR 1763).
    pub tolerances: Vec<Option<f64>>,
    boundaries: Vec<String>,
    contacts: Vec<String>,
    /// What the report says of the heat solution.
    solved: Option<Value>,
}

impl TemperatureSetup {
    /// What the heat solution on `mesh` refuses before it begins.
    pub(super) fn faults(&self, mesh: &SolidMesh) -> Vec<Fault> {
        let heat = self.heat.as_ref();
        heat.map_or_else(Vec::new, |h| h.faults(mesh, &self.tolerances))
    }

    /// The table of contact `k` of the heat problem.
    pub(super) fn contact(&self, k: usize) -> String {
        format!("temperature.contacts.{}", self.contacts[k])
    }

    /// The table of boundary `k` of the heat problem.
    pub(super) fn boundary(&self, k: usize) -> String {
        format!("temperature.boundaries.{}", self.boundaries[k])
    }
}

/// The schema of `[temperature]`, as the table `temperature` of an object.
pub fn temperature_schema() -> Schema {
    let kelvin = || Schema::float(0.0).dim(Dimension::TEMPERATURE);
    let numbers = |item: Schema, doc: &str| Schema::list(item).doc(doc);
    // F-1640 (ADR 1721 D1)
    let strength = |doc: &str| {
        numbers(
            Schema::float(0.0).dim(Dimension::PRESSURE),
            &format!("{doc}; one value without `temperatures` is constant"),
        )
    };
    let material = Schema::object()
        .doc("Properties of the entry of [materials] of this name over temperature, linear between the entries")
        .field(
            "temperatures",
            numbers(kelvin(), "The temperatures of the columns, strictly increasing"),
        )
        .field(
            "youngs_modulus",
            numbers(Schema::float(0.0).dim(Dimension::PRESSURE), "Young's modulus"),
        )
        .field("poisson_ratio", numbers(Schema::float(0.0), "Poisson ratio"))
        .field(
            "expansion",
            numbers(
                Schema::float(0.0).unit("1/K"),
                "The local (tangent) expansion coefficient; the strain is its integral from the reference",
            ),
        )
        .field(
            "conductivity",
            numbers(
                Schema::float(0.0).dim(Dimension::CONDUCTIVITY),
                "The conductivity; one value without `temperatures` is constant",
            ),
        )
        .field(
            "fatigue_strength",
            strength("sigma_f of the Basquin curve in place of the number in [fatigue], or the strength at fatigue_strength_cycles"),
        )
        .field(
            strength::CYCLES,
            Schema::float(0.0).doc(
                "The cycles N (not reversals) at which the column fatigue_strength holds: sigma_f = S / (2 N)^b. Without it \
                 the column is sigma_f",
            ),
        )
        .field(
            strength::EXPONENT,
            numbers(
                Schema::float(0.0),
                "The exponent b of the Basquin curve in place of the number in [fatigue]; one value without `temperatures` \
                 is constant (F-1658, ADR 1740)",
            ),
        )
        .field(
            "endurance",
            strength("The endurance limit in place of the number in [fatigue]"),
        )
        .field(
            "ultimate_strength",
            strength("The ultimate strength of goodman and gerber in place of the number in [fatigue]"),
        )
        .field(
            "yield_strength",
            strength("The yield strength, for the safety against yield and for soderberg, and for [yielding]"),
        )
        .field(
            HARDENING,
            strength("The slope of the stress over the plastic strain, for [yielding]")
                .hash_omit_default()
                .write_omit_default(),
        );
    let boundary = Schema::object()
        .doc("A given temperature, a flux, or a film with a gas temperature on a surface")
        .field("surface", Schema::string("").doc("The surface set (required)"))
        .field("temperature", kelvin().doc("A given temperature"))
        .field(
            "flux",
            Schema::float(0.0)
                .dim(Dimension::HEAT_FLUX)
                .doc("A heat flux into the body"),
        )
        .field(
            "film_coefficient",
            Schema::float(0.0)
                .dim(Dimension([0, 1, -3, -1, 0, 0, 0]))
                .doc("The film coefficient, with gas_temperature"),
        )
        .field("gas_temperature", kelvin().doc("The temperature of the gas"));
    let contact = Schema::object()
        .doc("A resistance to heat between two surfaces that lie on each other")
        .field(
            "surfaces",
            Schema::list(Schema::string("")).doc("The two surface sets, the finer one first (required)"),
        )
        .field(
            "resistance",
            Schema::float(0.0)
                .dim(Dimension([0, -1, 3, 1, 0, 0, 0]))
                .doc("The resistance (required)"),
        )
        .field(
            "tolerance",
            Schema::float(0.0).dim(Dimension::LENGTH).doc(
                "The largest distance of a point of the first surface from the second; absent = 0.05 of the mean face size \
                 of the second",
            ),
        );
    let table = Schema::object()
        .doc("A temperature field as a load, and properties over temperature (F-1575, ADR 1669)")
        .field(
            "reference",
            kelvin().doc("The temperature without thermal strain (required)"),
        )
        .field("uniform", kelvin().doc("The same temperature everywhere"))
        .field(
            "file",
            Schema::string("").doc("A CSV file `node,temperature` with every node of the mesh, from 0, in K"),
        )
        .field(
            "cut_out",
            Schema::boolean(false).doc("true: the temperature of the finished run of [cut_out] at every node (F-1659)"),
        )
        .field("materials", Schema::named(material).doc("Tables of the materials"))
        .field(
            "boundaries",
            Schema::named(boundary)
                .doc("The boundaries of the heat solution; with them the case solves for the temperature"),
        )
        .field(
            "contacts",
            Schema::named(contact).doc("Contact resistances of the heat solution"),
        );
    Schema::object()
        .doc("The temperature of a solid case file (F-1575, ADR 1669)")
        .field("temperature", table)
}

/// The parsed file without `[temperature]` and that table alone (as `{"temperature": ...}`); `(None, None)` without it.
pub(super) fn split(raw: &Value) -> (Option<Value>, Option<Value>) {
    let Some(v) = raw.get("temperature") else {
        return (None, None);
    };
    let mut main = raw.clone();
    if let Some(m) = main.as_object_mut() {
        m.remove("temperature");
    }
    (Some(main), Some(json!({ "temperature": v })))
}

/// The nodal temperatures of a CSV text with the header `node,temperature`, each of the `n` nodes once.
pub(super) fn read_field(text: &str, n: usize) -> Result<Vec<f64>, String> {
    let mut lines = text.lines().enumerate().filter(|(_, l)| !l.trim().is_empty());
    let header = lines.next().map_or("", |(_, l)| l);
    if header.split(',').map(str::trim).ne(["node", "temperature"]) {
        return Err(format!("the first line is '{header}', expected 'node,temperature'"));
    }
    let mut out = vec![f64::NAN; n];
    for (i, line) in lines {
        let at = |m: String| format!("line {}: {m}", i + 1);
        let read = line.split_once(',').and_then(|(a, t)| {
            let t: f64 = t.trim().parse().ok()?;
            t.is_finite().then_some((a.trim().parse::<usize>().ok()?, t))
        });
        let (node, t) = read.ok_or_else(|| at(format!("'{line}' is not a node and a finite temperature")))?;
        match out.get_mut(node) {
            None => return Err(at(format!("node {node}: the mesh has {n} nodes, from 0"))),
            Some(x) if !x.is_nan() => return Err(at(format!("node {node} is given twice"))),
            Some(x) => *x = t,
        }
    }
    match out.iter().position(|t| t.is_nan()) {
        Some(node) => Err(format!("node {node} has no temperature")),
        None => Ok(out),
    }
}

/// The key of an error of a static solve: `temperature` for a temperature outside a table, else `solver`.
pub(super) fn key_of(setup: &SolidSetup, e: &FemError) -> &'static str {
    let key = setup.temperature.as_ref().and_then(|_| table_of(e));
    key.unwrap_or("solver")
}

/// `temperature` for an error that says that a temperature is outside a table.
pub(super) fn table_of(e: &FemError) -> Option<&'static str> {
    match e {
        FemError::Element { source, .. } => table_of(source),
        FemError::InvalidValue { key: "temperature", .. } => Some("temperature"),
        _ => None,
    }
}

impl SolidCase {
    /// The file `[temperature]` reads, `(key, file)`, for a caller that confines it before the build.
    pub(super) fn temperature_file(&self) -> Option<(String, String)> {
        let file = str_at(self.temperature.as_ref()?, "file");
        (!file.is_empty()).then(|| ("temperature.file".to_string(), file.to_string()))
    }

    /// The refusals of the table (ADR 1669, "The key").
    pub(super) fn temperature_errors(&self) -> Vec<Diagnostic> {
        let Some(v) = &self.temperature else {
            return Vec::new();
        };
        let t = &self.text;
        let mut out = Vec::new();
        let d = self.data();
        let kind = str_at(&d["analysis"], "type");
        if self.given("analysis.type") && kind != "static" {
            out.push(diag(
                t,
                "temperature",
                format!("does not apply to [analysis] type = \"{kind}\""),
            ));
        }
        // F-1640 (ADR 1721 D3): the states of [fatigue.states] take the field.
        let taken = |k: &str| k == "fatigue" && self.fatigue_states();
        let refused = ALL_ANALYSES.iter().chain(&REFUSED_TABLES);
        for k in refused.filter(|k| self.given(k) && !taken(k)) {
            out.push(diag(t, "temperature", format!("does not apply with [{k}]")));
        }
        if self.given("mesh.excluded_sets") {
            out.push(diag(t, "temperature", "does not apply with mesh.excluded_sets"));
        }
        let has = |k: &str| self.given(&format!("temperature.{k}"));
        if !has("reference") {
            out.push(diag(
                t,
                "temperature.reference",
                "required: the temperature without thermal strain",
            ));
        }
        let sources: Vec<&str> = ["uniform", "file", "boundaries", "cut_out"]
            .into_iter()
            .filter(|k| if *k == "cut_out" { v[k] == true } else { has(k) })
            .collect();
        match sources[..] {
            [] => out.push(diag(
                t,
                "temperature",
                "required: uniform, file, or boundaries (the case then solves for the temperature)",
            )),
            [_] => {}
            [_, second, ..] => out.push(diag(
                t,
                &format!("temperature.{second}"),
                format!("one field: '{}' is given", sources[0]),
            )),
        }
        if has("file") && str_at(v, "file").is_empty() {
            out.push(diag(t, "temperature.file", "required: a file name"));
        }
        if has("contacts") && !has("boundaries") {
            out.push(diag(
                t,
                "temperature.contacts",
                "applies to a heat solution (boundaries)",
            ));
        }
        for name in sorted_names(&v["materials"]) {
            self.table_errors(&name, &v["materials"][&name], &d, &mut out);
        }
        if has("boundaries") {
            for name in sorted_names(&d["materials"]) {
                let key = format!("temperature.materials.{name}.conductivity");
                if !self.given(&key) {
                    out.push(diag(t, &key, "required by the heat solution"));
                }
            }
        }
        for name in sorted_names(&v["boundaries"]) {
            let at = |k: &str| format!("temperature.boundaries.{name}.{k}");
            if !self.given(&at("surface")) {
                out.push(diag(t, &at("surface"), "required: the surface set"));
            }
            let given = ["temperature", "flux", "film_coefficient"].map(|k| self.given(&at(k)));
            if given.iter().filter(|g| **g).count() != 1 {
                out.push(diag(
                    t,
                    &format!("temperature.boundaries.{name}"),
                    "one of: temperature, flux, film_coefficient with gas_temperature",
                ));
            }
            match (given[2], self.given(&at("gas_temperature"))) {
                (true, false) => out.push(diag(t, &at("gas_temperature"), "required with film_coefficient")),
                (false, true) => out.push(diag(t, &at("gas_temperature"), "applies to film_coefficient")),
                _ => {}
            }
        }
        for name in sorted_names(&v["contacts"]) {
            let c = &v["contacts"][&name];
            let at = |k: &str| format!("temperature.contacts.{name}.{k}");
            if strings(c, "surfaces").len() != 2 {
                out.push(diag(t, &at("surfaces"), "required: two surface sets"));
            }
            let r = f64_at(c, "resistance");
            if !(r > 0.0 && r.is_finite()) {
                out.push(diag(t, &at("resistance"), format!("required: above 0, got {r}")));
            }
            let d = f64_at(c, "tolerance");
            if self.given(&at("tolerance")) && !(d > 0.0 && d.is_finite()) {
                out.push(diag(t, &at("tolerance"), format!("{d}: must be above 0")));
            }
        }
        out
    }

    /// The refusals of `[temperature.materials.<name>]`.
    fn table_errors(&self, name: &str, table: &Value, d: &Value, out: &mut Vec<Diagnostic>) {
        let t = &self.text;
        let path = format!("temperature.materials.{name}");
        if d["materials"].get(name).is_none() {
            let known = sorted_names(&d["materials"]).join(", ");
            let m = format!("[materials.{name}] does not exist (materials: {known})");
            out.push(diag(t, &path, m));
            return;
        }
        let temperatures = floats(table, "temperatures");
        let mut columns = 0;
        let constant = |key: &str| {
            ["conductivity", "expansion", strength::EXPONENT, HARDENING].contains(&key) || strength::KEYS.contains(&key)
        };
        for key in COLUMNS
            .iter()
            .map(|c| c.0)
            .chain(["conductivity"])
            .chain(strength::KEYS)
            .chain([strength::EXPONENT, HARDENING])
        {
            let at = format!("{path}.{key}");
            if !self.given(&at) {
                continue;
            }
            columns += 1;
            let yields = self.yields(name) && [HARDENING, "yield_strength"].contains(&key);
            if key == HARDENING && !yields {
                out.push(diag(t, &at, format!("applies to [yielding.materials.{name}]")));
            }
            if (strength::KEYS.contains(&key) || key == strength::EXPONENT) && !self.fatigue_states() && !yields {
                out.push(diag(t, &at, "applies to [fatigue.states]"));
            }
            let values = floats(table, key);
            let n = match temperatures.len() {
                0 if constant(key) => 1,
                n => n,
            };
            if values.len() != n || n == 0 {
                let m = format!("{} values for {} temperatures", values.len(), temperatures.len());
                out.push(diag(t, &at, m));
            }
            let (ok, what) = match key {
                "poisson_ratio" => (values.iter().all(|v| *v > -1.0 && *v < 0.5), "between -1 and 0.5"),
                "expansion" => (values.iter().all(|v| v.is_finite()), "finite"),
                HARDENING => (values.iter().all(|v| *v >= 0.0 && v.is_finite()), "0 or above"),
                strength::EXPONENT => (values.iter().all(|v| *v < 0.0 && v.is_finite()), "below 0"),
                _ => (values.iter().all(|v| *v > 0.0 && v.is_finite()), "above 0"),
            };
            if key == "expansion" && temperatures.is_empty() && self.given(&format!("materials.{name}.expansion")) {
                out.push(diag(
                    t,
                    &at,
                    format!("one value, and materials.{name}.expansion is given too: give one of them"),
                ));
            }
            if !ok {
                out.push(diag(t, &at, format!("{values:?}: every value must be {what}")));
            }
        }
        let at = format!("{path}.{}", strength::CYCLES);
        if self.given(&at) {
            let n = f64_at(table, strength::CYCLES);
            if !(n > 0.0 && n.is_finite()) {
                out.push(diag(t, &at, format!("{n}: a number of cycles above 0")));
            }
            if !self.given(&format!("{path}.fatigue_strength")) {
                out.push(diag(t, &at, "applies to the column fatigue_strength of this table"));
            }
        }
        if columns == 0 {
            out.push(diag(t, &path, "no property"));
        }
        let at = format!("{path}.temperatures");
        let rising = temperatures.windows(2).all(|w| w[1] > w[0]) && temperatures.iter().all(|t| t.is_finite());
        if self.given(&at) && !(rising && temperatures.len() >= 2) {
            out.push(diag(t, &at, "at least 2, strictly increasing"));
        }
    }

    /// `material` of `[materials.<name>]` with its tables of stiffness and expansion.
    pub(super) fn with_tables(&self, name: &str, material: Material) -> Result<Material, Diagnostic> {
        let Some(table) = self.temperature.as_ref().and_then(|v| v["materials"].get(name)) else {
            return Ok(material);
        };
        let path = format!("temperature.materials.{name}");
        let columns: Vec<(String, Vec<f64>)> = COLUMNS
            .iter()
            .filter(|(key, _)| self.given(&format!("{path}.{key}")))
            .map(|(key, column)| (column.to_string(), floats(table, key)))
            .collect();
        if columns.is_empty() {
            return Ok(material);
        }
        let temperatures = floats(table, "temperatures");
        // ADR 1720 D6: one value is the constant of the material
        if let (Material::IsotropicElastic { e, nu, density, .. }, [(column, values)], true) =
            (&material, &columns[..], temperatures.is_empty())
        {
            if let ("expansion", [expansion]) = (column.as_str(), &values[..]) {
                return Material::isotropic_elastic(*e, *nu, *density, *expansion)
                    .map_err(|e| diag(&self.text, &path, e.to_string()));
            }
        }
        Material::tabulated(material, temperatures, columns).map_err(|e| diag(&self.text, &path, e.to_string()))
    }

    /// Adds a given field to the loads of `model`, or prepares the heat problem; `None` without the table. `taken` is the field
    /// of a finished run (ADR 1741).
    pub(super) fn temperature_setup(
        &self,
        model: &mut SolidModel,
        taken: Option<Vec<f64>>,
    ) -> Result<Option<TemperatureSetup>, Vec<Diagnostic>> {
        let Some(v) = &self.temperature else {
            return Ok(None);
        };
        let t = &self.text;
        let one = |key: &str, m: String| vec![diag(t, key, m)];
        let mut setup = TemperatureSetup {
            reference: f64_at(v, "reference"),
            heat: None,
            tolerances: Vec::new(),
            boundaries: sorted_names(&v["boundaries"]),
            contacts: sorted_names(&v["contacts"]),
            solved: None,
        };
        let n = own_nodes(model.mesh());
        let field = if let Some(field) = taken {
            field
        } else if self.given("temperature.uniform") {
            vec![f64_at(v, "uniform"); n]
        } else if let Some((key, file)) = self.temperature_file() {
            let path = self.base_dir.join(file);
            std::fs::read_to_string(&path)
                .map_err(|e| e.to_string())
                .and_then(|text| read_field(&text, n))
                .map_err(|m| one(&key, format!("{}: {m}", path.display())))?
        } else {
            setup.heat = Some(self.heat_problem(v, model.mesh(), &setup)?);
            let given = |name: &String| self.given(&format!("temperature.contacts.{name}.tolerance"));
            let of = |name: &String| given(name).then(|| f64_at(&v["contacts"][name], "tolerance"));
            setup.tolerances = setup.contacts.iter().map(of).collect();
            return Ok(Some(setup));
        };
        // ADR 1843 D3: a copy has the temperature of its node
        let field = match half_section::of(model) {
            Some(h) => (0..model.mesh().nodes().len()).map(|k| field[h.source(k)]).collect(),
            None => field,
        };
        model
            .add_load(Load::temperature(field, setup.reference))
            .map_err(|e| one("temperature", e.to_string()))?;
        Ok(Some(setup))
    }

    fn heat_problem(
        &self,
        v: &Value,
        mesh: &SolidMesh,
        setup: &TemperatureSetup,
    ) -> Result<Conduction, Vec<Diagnostic>> {
        let t = &self.text;
        let d = self.data();
        let mut errs = Vec::new();
        let mut heat = Conduction::default();
        for name in sorted_names(&d["materials"]) {
            let table = &v["materials"][&name];
            let values = floats(table, "conductivity");
            let temperatures = floats(table, "temperatures");
            let k = match values[..] {
                [k] if temperatures.is_empty() => Conductivity::constant(k),
                _ => Conductivity::table(temperatures, values),
            };
            match k {
                Ok(k) => heat
                    .conductivity
                    .push((str_at(&d["materials"][&name], "element_set").to_string(), k)),
                Err(e) => {
                    let key = format!("temperature.materials.{name}.conductivity");
                    errs.push(diag(t, &key, e.to_string()));
                }
            }
        }
        let mut surface = |set: &str, key: String| {
            if mesh.surface_set(set).is_none() {
                let known: Vec<&str> = mesh.surface_set_names().collect();
                let m = format!(
                    "surface set '{set}' does not exist (surface sets: {})",
                    known.join(", ")
                );
                errs.push(diag(t, &key, m));
            }
            set.to_string()
        };
        for name in &setup.boundaries {
            let b = &v["boundaries"][name];
            let path = format!("temperature.boundaries.{name}");
            let boundary = if self.given(&format!("{path}.temperature")) {
                Boundary::Temperature(f64_at(b, "temperature"))
            } else if self.given(&format!("{path}.flux")) {
                Boundary::Flux(f64_at(b, "flux"))
            } else {
                Boundary::Film {
                    coefficient: f64_at(b, "film_coefficient"),
                    gas_temperature: f64_at(b, "gas_temperature"),
                }
            };
            let set = surface(str_at(b, "surface"), format!("{path}.surface"));
            heat.boundaries.push((set, boundary));
        }
        for name in &setup.contacts {
            let c = &v["contacts"][name];
            let sets = strings(c, "surfaces");
            let [first, second] = [0, 1].map(|i| surface(&sets[i], format!("temperature.contacts.{name}.surfaces")));
            heat.contacts.push(HeatContact {
                first,
                second,
                resistance: f64_at(c, "resistance"),
            });
        }
        match errs.is_empty() {
            true => Ok(heat),
            false => Err(errs),
        }
    }
}

/// Solves the heat problem of `setup`, if it has one, and adds its field to the loads.
pub(super) fn solve_heat(setup: &mut SolidSetup) -> Result<(), Vec<Diagnostic>> {
    let Some(temperature) = &mut setup.temperature else {
        return Ok(());
    };
    let Some(heat) = temperature.heat.take() else {
        return Ok(());
    };
    let failed = |e: FemError| vec![diag(&setup.text, "temperature", e.to_string())];
    let r = heat
        .solve_within(setup.model.mesh(), &temperature.tolerances)
        .map_err(failed)?;
    // ADR 1843 D8: the heat of the full turn
    let half = setup.model.mesh().half_section();
    let whole = half.map_or(1.0, |h| h.factor());
    let named = |names: &[String], heats: &[f64]| -> Map<String, Value> {
        let heats = heats.iter().map(|q| json!(whole * q));
        names.iter().cloned().zip(heats).collect()
    };
    let (heat_in, heat_out) = (whole * r.heat_in(), whole * r.heat_out());
    let largest = heat_in.max(heat_out);
    let difference = if largest > 0.0 {
        (heat_in - heat_out).abs() / largest
    } else {
        0.0
    };
    temperature.solved = Some(json!({
        "boundaries": named(&temperature.boundaries, &r.heat),
        "contacts": named(&temperature.contacts, &r.contact_heat),
        "heat_in": heat_in,
        "heat_out": heat_out,
        "relative_difference": difference,
        "steps": r.steps,
    }));
    if let (Some(_), Some(said)) = (half, &mut temperature.solved) {
        said["of"] = json!(half_section::TURN);
    }
    let load = Load::temperature(r.temperature, temperature.reference);
    setup.model.add_load(load).map_err(failed)
}

/// Adds the entry `temperature` of the report; nothing without the table.
pub(super) fn add_to_report(r: &mut Map<String, Value>, setup: &SolidSetup) {
    let (Some(t), Ok(Some((field, _)))) = (&setup.temperature, temperature_field(&setup.model)) else {
        return;
    };
    let field = &field[..own_nodes(setup.model.mesh())];
    let (max, max_node) = max_by_index(field.iter().copied());
    let (min, min_node) = max_by_index(field.iter().map(|t| -t));
    let mut entry =
        json!({"reference": t.reference, "min": -min, "min_node": min_node, "max": max, "max_node": max_node});
    if let Some(s) = &t.solved {
        entry["heat"] = s.clone();
    }
    r.insert("temperature".into(), entry);
}

/// The `.vtu` text of a static result with the point array `temperature`, those of the contacts (ADR 1677) and those of the
/// error of the stress (ADR 1739); `None` without any.
pub(super) fn static_vtu(setup: &SolidSetup, result: &SolidResult) -> Option<rcfd_core::Result<String>> {
    let mut arrays = Vec::new();
    if setup.temperature.is_some() {
        let (values, _) = temperature_field(&setup.model).ok()??;
        arrays.push(FeArray {
            name: "temperature",
            components: 1,
            values,
        });
    }
    arrays.extend(setup.bodies.iter().flat_map(|b| b.arrays()));
    // F-1657 (ADR 1739 D7)
    let errors = setup.stress_error.iter().flat_map(|s| s.arrays());
    let errors = errors.chain(setup.yielding.iter().filter_map(|y| y.array()));
    arrays.extend(errors.map(|(name, values)| FeArray {
        name,
        components: 1,
        values,
    }));
    if arrays.is_empty() {
        return None;
    }
    Some(rcfd_post::solid_output::solid_vtu_string_with(
        &setup.model,
        result,
        &arrays,
    ))
}
