//! F-1640 (ADR 1721): strengths over temperature in `[temperature.materials.<name>]` for `[fatigue.states]`: the strengths of
//! a node at the temperatures of its states, and its safety against yield. A case without `[temperature]` has none of this.
//! F-1658 (ADR 1740): a slope of the strength line over temperature, and a state with a temperature field of its own.

use super::*;
use rcfd_fem::fatigue::{evaluate_lines, LinesResult, StrengthLine, StrengthTable};
use rcfd_fem::mat_table::{smallest_between, within};
use rcfd_fem::recover::von_mises;
use rcfd_fem::thermal::temperature_field;
use std::borrow::Cow;

/// The name that puts the field of `[temperature]` into a state (D3).
pub(super) const FIELD: &str = "temperature";

/// The strengths, as they are named in `[fatigue]` and in the tables of the materials.
pub(super) const KEYS: [&str; 4] = ["fatigue_strength", "endurance", "ultimate_strength", "yield_strength"];
const YIELD: usize = 3;
/// The key that says at how many cycles the column `fatigue_strength` holds (D13).
pub(super) const CYCLES: &str = "fatigue_strength_cycles";
/// The slope of the strength line, as in `[fatigue]` and in the tables of the materials (ADR 1740 D10).
pub(super) const EXPONENT: &str = "fatigue_exponent";
/// How often the stress of a point is halved until its mean is below the strength (ADR 1737 D21).
pub(super) const HALVINGS: i32 = 60;

/// The strengths of one material: a column of the table, or the number of `[fatigue]`.
#[derive(Debug, Clone, PartialEq)]
struct Material {
    /// Its name in the file and its element set.
    name: String,
    set: String,
    temperatures: Vec<f64>,
    columns: [Vec<f64>; 4],
    /// The lines of a material with a column [`EXPONENT`].
    table: Option<StrengthTable>,
}

/// The strengths of a built case (D1, D2).
#[derive(Debug, Clone, PartialEq)]
pub struct Strengths {
    exponent: f64,
    numbers: [Option<f64>; 4],
    materials: Vec<Material>,
}

/// The temperature of a state.
#[derive(Debug, Clone, Copy)]
pub(super) enum Heat<'a> {
    /// The reference temperature.
    Reference,
    /// The field of `[temperature]`.
    Common,
    /// A field of its own.
    Own(&'a [f64]),
}

impl<'a> Heat<'a> {
    /// That of a state with these loads and this field of its own.
    pub(super) fn of(loads: &[String], own: Option<&'a Vec<f64>>) -> Heat<'a> {
        match own {
            _ if !loads.iter().any(|l| l == FIELD) => Heat::Reference,
            Some(field) => Heat::Own(field),
            None => Heat::Common,
        }
    }
}

/// The strengths of a node in the order of [`KEYS`], each with the temperature where it was taken.
pub(super) type AtNode = [Option<(f64, f64)>; 4];

impl SolidCase {
    /// The column `key` of the table of the material `name`; empty without one.
    fn column(&self, name: &str, key: &str) -> Vec<f64> {
        let table = self.temperature.as_ref().and_then(|v| v["materials"].get(name));
        table.map(|v| floats(v, key)).unwrap_or_default()
    }

    /// The strengths `key` of the material `name`, those of the fatigue as sigma_f: `S / (2 N)^b` of a strength at N cycles.
    fn strength_column(&self, name: &str, key: &str) -> Vec<f64> {
        let mut values = self.column(name, key);
        let sloped = !self.column(name, EXPONENT).is_empty();
        if key == KEYS[0] && !sloped && self.given(&format!("temperature.materials.{name}.{CYCLES}")) {
            let table = self.temperature.as_ref().and_then(|v| v["materials"].get(name));
            let cycles = table.map_or(0.0, |v| f64_at(v, CYCLES));
            let part = (2.0 * cycles).powf(f64_at(&self.ext()["fatigue"], "fatigue_exponent"));
            values.iter_mut().for_each(|s| *s /= part);
        }
        values
    }

    /// Whether a material has the column `key`, and the first one without it.
    fn columns(&self, key: &str) -> (bool, Option<String>) {
        let (named, x) = (self.data(), self.ext());
        let (with, without): (Vec<String>, Vec<String>) = sorted_names(&named["materials"])
            .into_iter()
            .partition(|name| !self.column(name, key).is_empty());
        let others = ["orthotropic_materials", "viscoelastic_materials", "creep_materials"];
        let mut without = without.into_iter().map(|n| format!("materials.{n}")).chain(
            others
                .iter()
                .flat_map(|t| sorted_names(&x[t]).into_iter().map(move |n| format!("{t}.{n}"))),
        );
        (!with.is_empty(), without.next())
    }

    /// Whether the number `fatigue.<key>` is needed: a material has no column of its own.
    pub(super) fn strength_number_needed(&self, key: &str) -> bool {
        let (some, without) = self.columns(key);
        !some || without.is_some()
    }

    /// The number `fatigue.<key>`, or without it the smallest value of the columns.
    pub(super) fn any_strength(&self, key: &str) -> f64 {
        let number = f64_at(&self.ext()["fatigue"], key);
        if self.temperature.is_none() || self.given(&format!("fatigue.{key}")) {
            return number;
        }
        let names = sorted_names(&self.data()["materials"]);
        let all = names.iter().flat_map(|n| self.strength_column(n, key));
        all.reduce(f64::min).unwrap_or(number)
    }

    /// The number `fatigue.fatigue_exponent`, or without it the smallest value of the columns.
    pub(super) fn any_exponent(&self) -> f64 {
        let number = f64_at(&self.ext()["fatigue"], EXPONENT);
        if self.temperature.is_none() || self.given("fatigue.fatigue_exponent") {
            return number;
        }
        let names = sorted_names(&self.data()["materials"]);
        let all = names.iter().flat_map(|n| self.column(n, EXPONENT));
        all.reduce(f64::min).unwrap_or(number)
    }

    /// The refusals of D2 and D8 that need `[fatigue]`.
    pub(super) fn strength_errors(&self) -> Vec<Diagnostic> {
        if self.temperature.is_none() {
            return Vec::new();
        }
        let t = &self.text;
        let mut out = Vec::new();
        let x = self.ext();
        let kind = str_at(&x["fatigue"], "mean_stress");
        let names = sorted_names(&self.data()["materials"]);
        for key in KEYS.into_iter().chain([EXPONENT]) {
            let number = format!("fatigue.{key}");
            if self.given(&number) && !self.strength_number_needed(key) {
                out.push(diag(
                    t,
                    &number,
                    "no material uses it: every material has a table of its own",
                ));
            }
        }
        for name in &names {
            let at = |key: &str| format!("temperature.materials.{name}.{key}");
            if !self.column(name, "ultimate_strength").is_empty() && !["goodman", "gerber"].contains(&kind) {
                let m = format!("does not apply to mean_stress = {kind}");
                out.push(diag(t, &at("ultimate_strength"), m));
            }
            let changes = ["fatigue_strength", EXPONENT]
                .iter()
                .any(|k| self.column(name, k).len() > 1);
            if changes && self.given("fatigue.endurance") && self.column(name, "endurance").is_empty() {
                out.push(diag(
                    t,
                    "fatigue.endurance",
                    format!(
                        "one limit under a fatigue strength that changes with temperature would hide its fall: give {}",
                        at("endurance")
                    ),
                ));
            }
        }
        if let ((true, Some(without)), false) = (self.columns("yield_strength"), kind == "soderberg") {
            let (key, what) = if without.starts_with("materials.") {
                (format!("temperature.{without}.yield_strength"), "required")
            } else {
                ("temperature.materials".to_string(), "yield_strength")
            };
            let m = format!("{what}: a material has a yield strength and [{without}] has none");
            out.push(diag(t, &key, m));
        }
        out
    }

    /// The strengths of the case; `None` without `[temperature]`.
    pub(super) fn strengths(&self) -> Option<Strengths> {
        self.temperature.as_ref()?;
        let x = self.ext();
        let v = &x["fatigue"];
        let d = self.data();
        let numbers = KEYS.map(|k| self.given(&format!("fatigue.{k}")).then(|| f64_at(v, k)));
        let mean = if str_at(v, "mean_stress") == "soderberg" {
            YIELD
        } else {
            2
        };
        let material = |name: String| {
            let temperatures = self.column(&name, "temperatures");
            let columns = KEYS.map(|k| self.strength_column(&name, k));
            let own = |k: usize| match (&columns[k], numbers[k]) {
                (c, Some(x)) if c.is_empty() => vec![x],
                (c, _) => c.clone(),
            };
            let exponent = self.column(&name, EXPONENT);
            let table = (!exponent.is_empty()).then(|| StrengthTable {
                temperatures: temperatures.clone(),
                strength: own(0),
                cycles: (self.given(&format!("temperature.materials.{name}.{CYCLES}"))).then(|| {
                    f64_at(
                        &self.temperature.as_ref().unwrap_or(&Value::Null)["materials"][&name],
                        CYCLES,
                    )
                }),
                exponent,
                endurance: own(1),
                mean_strength: own(mean),
            });
            Material {
                set: str_at(&d["materials"][&name], "element_set").to_string(),
                temperatures,
                columns,
                table,
                name,
            }
        };
        Some(Strengths {
            exponent: self.any_exponent(),
            numbers,
            materials: sorted_names(&d["materials"]).into_iter().map(material).collect(),
        })
    }
}

/// The stress in two states.
type Stress = [[f64; 6]; 2];

/// The strengths of the nodes of a case with its temperature field.
pub(super) struct Hot<'a> {
    strengths: &'a Strengths,
    /// The field and the reference temperature.
    pub(super) field: &'a [f64],
    pub(super) reference: f64,
    /// Where the part is judged.
    places: &'a Places,
    /// For each entry of the model's materials its index in `strengths.materials`; `usize::MAX` for one without a table.
    of_set: Vec<usize>,
    /// Which states have the field.
    heated: Vec<bool>,
    /// The temperature of each state.
    heats: Vec<Heat<'a>>,
}

impl<'a> Hot<'a> {
    /// `None` without a temperature field.
    pub(super) fn of(
        model: &'a SolidModel,
        places: &'a Places,
        strengths: &'a Strengths,
        heats: Vec<Heat<'a>>,
    ) -> Result<Option<Hot<'a>>, FemError> {
        let Some((field, reference)) = temperature_field(model)? else {
            return Ok(None);
        };
        let index = |set: &String| strengths.materials.iter().position(|m| m.set == *set);
        let of_set: Vec<usize> = model
            .materials()
            .iter()
            .map(|(set, _)| index(set).unwrap_or(usize::MAX))
            .collect();
        Ok(Some(Hot {
            strengths,
            field,
            reference,
            places,
            of_set,
            heated: heats.iter().map(|h| matches!(h, Heat::Common)).collect(),
            heats,
        }))
    }

    /// The yield strength of a place in a state and the temperature it holds at; `None` without one (ADR 1771 D5).
    pub(super) fn yield_strength(&self, place: usize, state: usize) -> Result<Option<(f64, f64)>, FemError> {
        Ok(self.strengths(place, [state, state])?[YIELD])
    }

    /// The strengths of the materials at a place, `None` for one without a table.
    fn materials(&self, place: usize) -> impl Iterator<Item = Option<&Material>> {
        let entries = self.places.entries(place).iter();
        entries.map(|&e| self.strengths.materials.get(self.of_set[e]))
    }

    /// Whether the material `entry` of the model takes a number of `[fatigue]`.
    pub(super) fn uses_numbers(&self, entry: usize) -> bool {
        let own = self.strengths.materials.get(self.of_set[entry]);
        let without = |k: usize| own.is_none_or(|m| m.columns[k].is_empty());
        (0..KEYS.len()).any(|k| self.strengths.numbers[k].is_some() && without(k))
    }

    /// The temperature of a node in a state.
    fn temperature(&self, node: usize, state: usize) -> f64 {
        if self.heated[state] {
            self.field[node]
        } else {
            self.reference
        }
    }

    /// The same, for a state with a field of its own too (ADR 1740 D3).
    fn temperature_in(&self, node: usize, state: usize) -> f64 {
        match self.heats[state] {
            Heat::Own(field) => field[node],
            _ => self.temperature(node, state),
        }
    }

    /// The temperature load of a state (D3).
    pub(super) fn load(&self, state: usize) -> Load {
        let nodes = 0..self.field.len();
        Load::temperature(nodes.map(|n| self.temperature_in(n, state)).collect(), self.reference)
    }

    /// Refuses a temperature outside a table (D5): the key and the message.
    pub(super) fn check(&self, model: &SolidModel, states: &[FatigueState]) -> Result<(), (String, String)> {
        for place in 0..self.places.len() {
            let node = self.places.node(place);
            for m in self.materials(place).flatten() {
                let (Some(first), Some(last)) = (m.temperatures.first(), m.temperatures.last()) else {
                    continue;
                };
                for (k, state) in states.iter().enumerate() {
                    let t = self.temperature_in(node, k);
                    if within(*first, *last, t).is_none() {
                        return Err((
                            format!("temperature.materials.{}.temperatures", m.name),
                            format!(
                                "node {node} at {:?} has {t:.6} K in the state '{}', outside the table [{first:.6}, \
                                 {last:.6}] K: nothing is extrapolated",
                                model.mesh().nodes()[node],
                                state.name
                            ),
                        ));
                    }
                }
            }
        }
        Ok(())
    }

    /// The smallest strengths of a place on the way between two states (D4, D6).
    pub(super) fn strengths(&self, place: usize, [i, j]: [usize; 2]) -> Result<AtNode, FemError> {
        let node = self.places.node(place);
        let (a, b) = (self.temperature_in(node, i), self.temperature_in(node, j));
        self.least(self.materials(place), a, b)
    }

    /// The smallest strengths of `materials` on the way between two temperatures.
    fn least<'m>(
        &self,
        materials: impl Iterator<Item = Option<&'m Material>>,
        a: f64,
        b: f64,
    ) -> Result<AtNode, FemError> {
        let mut out: AtNode = [None; 4];
        for material in materials {
            for (k, least) in out.iter_mut().enumerate() {
                let own = material.map(|m| (&m.temperatures, &m.columns[k]));
                let one = match own {
                    Some((_, v)) if v.len() == 1 => Some((v[0], a.max(b))),
                    Some((t, v)) if !v.is_empty() => Some(smallest_between(t, v, a, b)?),
                    _ => self.strengths.numbers[k].map(|x| (x, a.max(b))),
                };
                if let (Some(x), true) = (one, least.is_none() || one < *least) {
                    *least = Some(x);
                }
            }
        }
        Ok(out)
    }

    /// The specification of a place for a pair: `base` with the strengths of the place.
    pub(super) fn spec(
        &self,
        base: &FatigueSpec,
        place: usize,
        pair: [usize; 2],
    ) -> Result<Cow<'static, FatigueSpec>, FemError> {
        self.with(base, &self.strengths(place, pair)?).map(Cow::Owned)
    }

    /// `base` with these strengths.
    fn with(&self, base: &FatigueSpec, strengths: &AtNode) -> Result<FatigueSpec, FemError> {
        let [fatigue, endurance, ultimate, yielding] = strengths.map(|s| s.map(|s| s.0));
        let mut spec = base.clone();
        if let Some(s) = fatigue {
            spec.curve = SnCurve::basquin(s, self.strengths.exponent)?;
            if let Some(e) = endurance {
                spec.curve = spec.curve.with_endurance(e)?;
            }
        }
        match &mut spec.mean.kind {
            MeanStress::None => {}
            MeanStress::Goodman { ultimate: s } | MeanStress::Gerber { ultimate: s } => *s = ultimate.unwrap_or(*s),
            MeanStress::Soderberg { yield_strength: s } => *s = yielding.unwrap_or(*s),
        }
        Ok(spec)
    }

    /// Whether a material of the case has a slope over temperature.
    pub(super) fn sloped(&self) -> bool {
        self.strengths.materials.iter().any(|m| m.table.is_some())
    }

    /// The specifications a pair is judged by at a place, each with its temperature: one with the smallest strengths, or
    /// where a slope has a table those on the way (ADR 1740 D11).
    pub(super) fn lines(
        &self,
        base: &FatigueSpec,
        place: usize,
        [i, j]: [usize; 2],
    ) -> Result<Vec<StrengthLine>, FemError> {
        let node = self.places.node(place);
        let (a, b) = (self.temperature_in(node, i), self.temperature_in(node, j));
        let one = |strengths: AtNode| {
            Ok(StrengthLine {
                temperature: strengths[0].map_or(a.max(b), |s| s.1),
                spec: self.with(base, &strengths)?,
            })
        };
        if !self.sloped_at(place) {
            return Ok(vec![one(self.strengths(place, [i, j])?)?]);
        }
        let mut out = Vec::new();
        for material in self.materials(place) {
            match material.and_then(|m| m.table.as_ref()) {
                Some(table) => out.extend(table.lines(base, a, b)?),
                None => out.push(one(self.least(std::iter::once(material), a, b)?)?),
            }
        }
        Ok(out)
    }

    fn sloped_at(&self, place: usize) -> bool {
        self.materials(place).flatten().any(|m| m.table.is_some())
    }

    /// Adds the numbers of the line that decides for a pair of `stress`: on the safety or on the life.
    fn add_line(&self, entry: &mut Value, base: &FatigueSpec, lines: &[StrengthLine], stress: Stress, safety: bool) {
        let part = |k: i32| stress.map(|s| s.map(|x| x * 0.5_f64.powi(k)));
        let found: Option<LinesResult> = (0..HALVINGS).find_map(|k| {
            let [a, b] = part(k);
            evaluate_lines(lines, &a, &b).ok()
        });
        let Some(r) = found else { return };
        let line = &lines[if safety { r.safety_line } else { r.line }];
        entry["temperature"] = json!(line.temperature);
        if let Some((sigma_f, b)) = line.spec.curve.basquin_numbers() {
            entry["sigma_f"] = json!(sigma_f);
            entry[EXPONENT] = json!(b);
        }
        if let Some(e) = line.spec.curve.endurance() {
            entry["endurance"] = json!(e);
        }
        match line.spec.mean.kind {
            MeanStress::None => {}
            MeanStress::Goodman { ultimate: s } | MeanStress::Gerber { ultimate: s } => {
                entry["ultimate_strength"] = json!(s)
            }
            MeanStress::Soderberg { yield_strength: s } => entry["yield_strength"] = json!(s),
        }
        if let Some(n) = base.design_life {
            entry["strength_at_design_life"] = json!(line.spec.curve.strength_at(n).ok());
        }
    }

    /// The smallest safety against yield of each place with its state (D8); empty without a yield strength.
    pub(super) fn yield_safety(&self, states: &[SolvedState]) -> Result<Vec<(f64, usize)>, FemError> {
        let mut out = Vec::with_capacity(self.places.len());
        for place in 0..self.places.len() {
            let mut least: Option<(f64, usize)> = None;
            for (k, state) in states.iter().enumerate() {
                let Some((strength, _)) = self.strengths(place, [k, k])?[YIELD] else {
                    return Ok(Vec::new());
                };
                let safety = strength / von_mises(&state.stress[place]);
                if !least.is_some_and(|(s, _)| safety >= s) {
                    least = Some((safety, k));
                }
            }
            out.extend(least);
        }
        Ok(out)
    }

    /// Adds to an entry of the report the strengths of a place for the pair it was judged by (D10); `safety`: the entry is
    /// that of the smallest safety, not of the shortest life.
    pub(super) fn add_strengths(
        &self,
        entry: &mut Value,
        base: &FatigueSpec,
        states: &[SolvedState],
        (place, pair): (usize, [usize; 2]),
        safety: bool,
    ) {
        if self.sloped_at(place) {
            if let Ok(lines) = self.lines(base, place, pair) {
                self.add_line(entry, base, &lines, pair.map(|k| states[k].stress[place]), safety);
            }
            return;
        }
        let Ok(strengths) = self.strengths(place, pair) else {
            return;
        };
        let used = |key: &str| match base.mean.kind {
            MeanStress::Goodman { .. } | MeanStress::Gerber { .. } => key != "yield_strength",
            MeanStress::Soderberg { .. } => key != "ultimate_strength",
            MeanStress::None => !["ultimate_strength", "yield_strength"].contains(&key),
        };
        entry["temperature"] = json!(strengths[0].map(|s| s.1));
        for (key, s) in KEYS.iter().zip(strengths).filter(|(k, _)| used(k)) {
            if let Some((s, _)) = s {
                // not the name of the file, where the value can be that at a number of cycles
                let name = if *key == KEYS[0] { "sigma_f" } else { *key };
                entry[name] = json!(s);
            }
        }
        if let Some(n) = base.design_life {
            let spec = self.spec(base, place, pair).ok();
            entry["strength_at_design_life"] = json!(spec.and_then(|s| s.curve.strength_at(n).ok()));
        }
    }

    /// `smallest_yield_safety_factor` of the report (D10); `safety` at the nodes, `places` those that decide there.
    pub(super) fn yield_entry(
        &self,
        mesh: &SolidMesh,
        states: &[SolvedState],
        safety: &[(f64, usize)],
        places: &[usize],
    ) -> Option<Value> {
        let mut best: Option<usize> = None;
        for (n, (s, _)) in safety.iter().enumerate() {
            if !best.is_some_and(|b| *s >= safety[b].0) {
                best = Some(n);
            }
        }
        let node = best?;
        let ((factor, k), place) = (safety[node], *places.get(node)?);
        let (strength, temperature) = self.strengths(place, [k, k]).ok()?[YIELD]?;
        Some(
            json!({"node": node, "position": mesh.nodes()[node], "safety_factor": factor, "state": states[k].name,
                    "temperature": temperature, "yield_strength": strength,
                    "von_mises": von_mises(&states[k].stress[place])}),
        )
    }
}
