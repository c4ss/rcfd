//! F-1640 (ADR 1721): strengths over temperature in `[temperature.materials.<name>]` for `[fatigue.states]`: the strengths of
//! a node at the temperatures of its states, and its safety against yield. A case without `[temperature]` has none of this.

use super::*;
use rcfd_fem::mat_table::smallest_between;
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

/// The strengths of one material: a column of the table, or the number of `[fatigue]`.
#[derive(Debug, Clone, PartialEq)]
struct Material {
    /// Its name in the file and its element set.
    name: String,
    set: String,
    temperatures: Vec<f64>,
    columns: [Vec<f64>; 4],
}

/// The strengths of a built case (D1, D2).
#[derive(Debug, Clone, PartialEq)]
pub struct Strengths {
    exponent: f64,
    numbers: [Option<f64>; 4],
    materials: Vec<Material>,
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
        if key == KEYS[0] && self.given(&format!("temperature.materials.{name}.{CYCLES}")) {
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
        for key in KEYS {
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
            let changes = self.column(name, "fatigue_strength").len() > 1;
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
        let material = |name: String| Material {
            set: str_at(&d["materials"][&name], "element_set").to_string(),
            temperatures: self.column(&name, "temperatures"),
            columns: KEYS.map(|k| self.strength_column(&name, k)),
            name,
        };
        Some(Strengths {
            exponent: f64_at(v, "fatigue_exponent"),
            numbers: KEYS.map(|k| self.given(&format!("fatigue.{k}")).then(|| f64_at(v, k))),
            materials: sorted_names(&d["materials"]).into_iter().map(material).collect(),
        })
    }
}

/// The strengths of the nodes of a case with its temperature field.
pub(super) struct Hot<'a> {
    strengths: &'a Strengths,
    /// The field and the reference temperature.
    pub(super) field: &'a [f64],
    pub(super) reference: f64,
    /// The materials at each node, as indices of `strengths.materials`; `usize::MAX` for one without a table.
    at_node: Vec<Vec<usize>>,
    /// Which states have the field.
    heated: Vec<bool>,
}

impl<'a> Hot<'a> {
    /// `None` without a temperature field.
    pub(super) fn of(
        model: &'a SolidModel,
        strengths: &'a Strengths,
        states: &[FatigueState],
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
        let mesh = model.mesh();
        let mut at_node = vec![Vec::new(); mesh.nodes().len()];
        for (e, &m) in model.material_indices()?.iter().enumerate() {
            for &n in mesh.element_nodes(e) {
                if !at_node[n].contains(&of_set[m]) {
                    at_node[n].push(of_set[m]);
                }
            }
        }
        Ok(Some(Hot {
            strengths,
            field,
            reference,
            at_node,
            heated: states.iter().map(|s| s.loads.iter().any(|l| l == FIELD)).collect(),
        }))
    }

    /// The strengths of the material of `set` alone, at every node (F-1687, ADR 1771 D5).
    pub(super) fn of_material(&self, set: &str) -> Hot<'a> {
        let index = self.strengths.materials.iter().position(|m| m.set == set);
        Hot {
            strengths: self.strengths,
            field: self.field,
            reference: self.reference,
            at_node: vec![vec![index.unwrap_or(usize::MAX)]; self.at_node.len()],
            heated: self.heated.clone(),
        }
    }

    /// The yield strength of a node in a state and the temperature it holds at; `None` without one.
    pub(super) fn yield_strength(&self, node: usize, state: usize) -> Result<Option<(f64, f64)>, FemError> {
        Ok(self.strengths(node, [state, state])?[YIELD])
    }

    /// The temperature of a node in a state.
    fn temperature(&self, node: usize, state: usize) -> f64 {
        if self.heated[state] {
            self.field[node]
        } else {
            self.reference
        }
    }

    /// The temperature load of a state (D3).
    pub(super) fn load(&self, state: usize) -> Load {
        let nodes = 0..self.field.len();
        Load::temperature(nodes.map(|n| self.temperature(n, state)).collect(), self.reference)
    }

    /// Refuses a temperature outside a table (D5): the key and the message.
    pub(super) fn check(&self, model: &SolidModel, states: &[FatigueState]) -> Result<(), (String, String)> {
        for (node, materials) in self.at_node.iter().enumerate() {
            for m in materials.iter().filter_map(|&m| self.strengths.materials.get(m)) {
                let (Some(first), Some(last)) = (m.temperatures.first(), m.temperatures.last()) else {
                    continue;
                };
                for (k, state) in states.iter().enumerate() {
                    let t = self.temperature(node, k);
                    if !(t >= *first && t <= *last) {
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

    /// The smallest strengths of a node on the way between two states (D4, D6).
    pub(super) fn strengths(&self, node: usize, [i, j]: [usize; 2]) -> Result<AtNode, FemError> {
        let (a, b) = (self.temperature(node, i), self.temperature(node, j));
        let mut out: AtNode = [None; 4];
        for &m in &self.at_node[node] {
            let material = self.strengths.materials.get(m);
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

    /// The specification of a node for a pair: `base` with the strengths of the node.
    pub(super) fn spec(
        &self,
        base: &FatigueSpec,
        node: usize,
        pair: [usize; 2],
    ) -> Result<Cow<'static, FatigueSpec>, FemError> {
        let [fatigue, endurance, ultimate, yielding] = self.strengths(node, pair)?.map(|s| s.map(|s| s.0));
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
        Ok(Cow::Owned(spec))
    }

    /// The smallest safety against yield of each node with its state (D8); empty without a yield strength.
    pub(super) fn yield_safety(&self, states: &[SolvedState]) -> Result<Vec<(f64, usize)>, FemError> {
        let mut out = Vec::with_capacity(self.at_node.len());
        for node in 0..self.at_node.len() {
            let mut least: Option<(f64, usize)> = None;
            for (k, state) in states.iter().enumerate() {
                let Some((strength, _)) = self.strengths(node, [k, k])?[YIELD] else {
                    return Ok(Vec::new());
                };
                let safety = strength / von_mises(&state.stress[node]);
                if !least.is_some_and(|(s, _)| safety >= s) {
                    least = Some((safety, k));
                }
            }
            out.extend(least);
        }
        Ok(out)
    }

    /// Adds to an entry of the report the strengths of a node for the pair it was judged by (D10).
    pub(super) fn add_strengths(&self, entry: &mut Value, base: &FatigueSpec, node: usize, pair: [usize; 2]) {
        let Ok(strengths) = self.strengths(node, pair) else {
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
            let spec = self.spec(base, node, pair).ok();
            entry["strength_at_design_life"] = json!(spec.and_then(|s| s.curve.strength_at(n).ok()));
        }
    }

    /// `smallest_yield_safety_factor` of the report (D10).
    pub(super) fn yield_entry(
        &self,
        mesh: &SolidMesh,
        states: &[SolvedState],
        safety: &[(f64, usize)],
    ) -> Option<Value> {
        let mut best: Option<usize> = None;
        for (n, (s, _)) in safety.iter().enumerate() {
            if !best.is_some_and(|b| *s >= safety[b].0) {
                best = Some(n);
            }
        }
        let node = best?;
        let (factor, k) = safety[node];
        let (strength, temperature) = self.strengths(node, [k, k]).ok()?[YIELD]?;
        Some(
            json!({"node": node, "position": mesh.nodes()[node], "safety_factor": factor, "state": states[k].name,
                    "temperature": temperature, "yield_strength": strength,
                    "von_mises": von_mises(&states[k].stress[node])}),
        )
    }
}
