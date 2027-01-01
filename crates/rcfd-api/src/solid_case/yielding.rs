//! F-1738 (ADR 1794): the table `[yielding]` of the solid case file: metal that yields, over the stages of the loading and
//! cycles of them. The solve is that of [`rcfd_fem::contact::yielding`]; a case without the table does not come here.
//!
//! The table is taken out of the parsed file and checked by a schema of its own ([`yielding_schema`]). The yield strength
//! over temperature is the column of `[temperature.materials]` that `[fatigue.states]` has too.

use super::bodies::{at_table, contact_fields, BodiesSetup};
use super::yield_verdict::Judged;
use super::*;
use rcfd_fem::constraint::Prescribed;
use rcfd_fem::contact::friction::Stage;
use rcfd_fem::contact::keep::Keep;
use rcfd_fem::contact::yielding::{solve_stages, Curve, Hardening, Law, Solved, Yielded};
use rcfd_fem::contact::{ContactSet, ContactStep};
use rcfd_fem::mat_table::interpolate;
use rcfd_fem::preload::{self, CutModel};
use rcfd_fem::thermal::temperature_field;
use std::collections::BTreeSet;

pub(super) const TABLE: &str = "yielding";

/// The load steps of a stage without `[contact_solver] steps`: what yields depends on the way.
const STEPS: usize = 5;
/// The share of its force that a section has while the bodies are pressed in (ADR 1794 A1).
const SNUG: f64 = 0.01;

/// `[yielding]` of a built case.
#[derive(Debug, Clone, PartialEq)]
pub struct YieldingSetup {
    /// How often the last stages are gone through.
    pub cycles: usize,
    /// How many stages make a cycle; `None` for all.
    pub cycle_stages: Option<usize>,
    /// For each material that yields its name, its place in the model, its law, and the strain at first yield at the
    /// reference temperature.
    materials: Vec<(String, usize, Law, f64)>,
    found: Option<Found>,
}

/// What the run found.
#[derive(Debug, Clone, PartialEq)]
struct Found {
    /// The largest equivalent plastic strain at the points of the cells around each node.
    nodal: Vec<f64>,
    entry: Value,
    warnings: Vec<String>,
}

/// The schema of `[yielding]`, as the table `yielding` of an object.
pub fn yielding_schema() -> Schema {
    let new = |s: Schema, doc: &str| s.doc(doc).hash_omit_default().write_omit_default();
    let material = Schema::object()
        .doc("When and how the entry of [materials] of this name yields (von Mises)")
        .field(
            "yield_strength",
            new(
                Schema::float(0.0).dim(Dimension::PRESSURE),
                "The yield strength; over temperature it is the column of [temperature.materials.<name>]",
            ),
        )
        .field(
            "hardening",
            new(
                Schema::float(0.0).dim(Dimension::PRESSURE),
                "The slope of the stress over the plastic strain; absent = the metal does not harden",
            ),
        )
        .field(
            "hardening_rule",
            new(
                Schema::enumeration("kinematic", &["kinematic", "isotropic"]),
                "Required with hardening. kinematic: the range between yielding in tension and in compression keeps its \
                 width, for loads that come and go; isotropic: the range grows, for a load that comes once",
            ),
        );
    let table = Schema::object()
        .doc("Metal that yields, over the stages of [contact_solver] (F-1738, ADR 1794)")
        .field(
            "cycles",
            new(
                Schema::int(1).at_least(1.0),
                "How often the last stages are gone through",
            ),
        )
        .field(
            "cycle_stages",
            new(
                Schema::int(0),
                "How many of the last stages make a cycle; absent = all of them",
            ),
        )
        .field("materials", Schema::named(material).doc("The materials that yield"));
    Schema::object().field(TABLE, table)
}

/// The file without the table, and the table alone; both `None` for a case without it.
pub(super) fn split(raw: &Value) -> (Option<Value>, Option<Value>) {
    let Some(v) = raw.get(TABLE) else {
        return (None, None);
    };
    let mut main = raw.clone();
    if let Some(m) = main.as_object_mut() {
        m.remove(TABLE);
    }
    (Some(main), Some(json!({ TABLE: v })))
}

impl SolidCase {
    /// Whether the material `name` yields.
    pub(super) fn yields(&self, name: &str) -> bool {
        self.yielding
            .as_ref()
            .is_some_and(|v| v["materials"].get(name).is_some())
    }

    /// The refusals of the table (ADR 1794 D9 and "Keys").
    pub(super) fn yielding_errors(&self) -> Vec<Diagnostic> {
        let Some(v) = &self.yielding else {
            return Vec::new();
        };
        let t = &self.text;
        let d = self.data();
        let mut out = Vec::new();
        let kind = str_at(&d["analysis"], "type");
        if self.given("analysis.type") && kind != "static" {
            let m = format!("does not apply to [analysis] type = \"{kind}\"");
            out.push(at_table(t, TABLE, m));
        }
        let others = ALL_ANALYSES.iter().chain(&temperature::REFUSED_TABLES);
        let others = others
            .chain(&bodies::NOT_WITH_CONTACTS)
            .chain(&["growth", "layout", "damage"]);
        let others: BTreeSet<&str> = others.copied().filter(|k| self.given(k)).collect();
        for k in others {
            out.push(at_table(t, TABLE, format!("does not apply with [{k}]")));
        }
        if self.given("mesh.excluded_sets") {
            out.push(at_table(t, TABLE, "does not apply with mesh.excluded_sets"));
        }
        let empty = Value::Null;
        let b = self.bodies.as_ref().unwrap_or(&empty);
        let solver = &b["contact_solver"];
        if solver["open_start"] == true {
            out.push(diag(t, "contact_solver.open_start", "does not apply with [yielding]"));
        }
        if solver["condense"] == "on" {
            let m = "does not apply with [yielding]: the stiffness of metal that yields changes in every iteration";
            out.push(diag(t, "contact_solver.condense", m));
        }
        if let Some(faces) = self.raw["flat_faces"].as_object() {
            for name in faces.keys() {
                let key = format!("flat_faces.{name}.force");
                if self.given(&key) {
                    out.push(diag(t, &key, "does not apply with [yielding]"));
                }
            }
        }
        let names = sorted_names(&v["materials"]);
        if names.is_empty() {
            let m = "required: at least one [yielding.materials.<name>]";
            out.push(at_table(t, TABLE, m));
        }
        for name in names {
            let own = &v["materials"][&name];
            let at = |k: &str| format!("{TABLE}.materials.{name}.{k}");
            let column = |k: &str| format!("temperature.materials.{name}.{k}");
            let Some(material) = d["materials"].get(&name) else {
                let known = sorted_names(&d["materials"]).join(", ");
                let m = format!("[materials.{name}] does not exist (materials: {known})");
                out.push(diag(t, &format!("{TABLE}.materials.{name}"), m));
                continue;
            };
            if str_at(material, "element_set").is_empty() {
                continue; // [materials] says it
            }
            match (self.given(&at("yield_strength")), self.given(&column("yield_strength"))) {
                (true, true) => {
                    let m = format!("{} is given too: give one of them", column("yield_strength"));
                    out.push(diag(t, &at("yield_strength"), m));
                }
                (false, false) => {
                    let m = format!("required: here, or over temperature as {}", column("yield_strength"));
                    out.push(diag(t, &at("yield_strength"), m));
                }
                (true, false) => {
                    let s = f64_at(own, "yield_strength");
                    if !(s > 0.0 && s.is_finite()) {
                        out.push(diag(t, &at("yield_strength"), format!("{s}: must be above 0")));
                    }
                }
                (false, true) => {}
            }
            let h = f64_at(own, "hardening");
            if !(h >= 0.0 && h.is_finite()) {
                out.push(diag(t, &at("hardening"), format!("{h}: must not be negative")));
            }
            let hardens = [at("hardening"), column("hardening")].map(|k| self.given(&k));
            if hardens == [true, true] {
                let m = format!("{} is given too: give one of them", column("hardening"));
                out.push(diag(t, &at("hardening"), m));
            }
            if (h > 0.0 || hardens[1]) && !self.given(&at("hardening_rule")) {
                let m =
                    "required with a hardening: \"kinematic\" for loads that come and go, \"isotropic\" for one that \
                         comes once";
                out.push(diag(t, &at("hardening_rule"), m));
            }
        }
        let stages = solver["stages"].as_array().map_or(0, Vec::len);
        for k in ["cycles", "cycle_stages"].map(|k| format!("{TABLE}.{k}")) {
            if self.given(&k) && stages == 0 {
                out.push(diag(
                    t,
                    &k,
                    "needs [contact_solver] stages, which are gone through again",
                ));
            }
        }
        let n = v["cycle_stages"].as_i64().unwrap_or(0);
        if self.given("yielding.cycle_stages") && stages > 0 && !(1..=stages as i64).contains(&n) {
            let m = format!("{n}: from 1 to the {stages} stages of [contact_solver]");
            out.push(diag(t, "yielding.cycle_stages", m));
        }
        out
    }

    /// The table of the built case.
    pub(super) fn yielding_setup(&self, model: &SolidModel) -> Result<Option<YieldingSetup>, Vec<Diagnostic>> {
        let Some(v) = &self.yielding else {
            return Ok(None);
        };
        let d = self.data();
        let mut materials = Vec::new();
        for name in sorted_names(&v["materials"]) {
            let own = &v["materials"][&name];
            let table = self
                .temperature
                .as_ref()
                .map_or(&Value::Null, |t| &t["materials"][&name]);
            let temperatures = floats(table, "temperatures");
            let curve = |key: &str| match self.given(&format!("temperature.materials.{name}.{key}")) {
                false => Curve::constant(f64_at(own, key)),
                true => match floats(table, key)[..] {
                    [one] => Curve::constant(one),
                    _ => Curve::table(temperatures.clone(), floats(table, key)),
                },
            };
            let reference = self.temperature.as_ref().map(|t| f64_at(t, "reference"));
            let at_reference = |key: &str, number: f64| match (floats(table, key), reference) {
                (values, Some(t)) if values.len() > 1 => interpolate(&temperatures, &values, t),
                (values, _) => Ok(values.first().copied().unwrap_or(number)),
            };
            let first = at_reference("yield_strength", f64_at(own, "yield_strength")).and_then(|s| {
                let e = at_reference("youngs_modulus", f64_at(&d["materials"][&name], "youngs_modulus"))?;
                Ok(s / e)
            });
            let path = format!("{TABLE}.materials.{name}");
            let first = first.map_err(|e| {
                let m = format!("the reference temperature: {e}");
                vec![diag(&self.text, &path, m)]
            })?;
            let set = str_at(&d["materials"][&name], "element_set");
            let Some(place) = model.materials().iter().position(|(s, _)| s == set) else {
                return Err(vec![diag(&self.text, &path, format!("no material on the set '{set}'"))]);
            };
            let mesh = model.mesh();
            let locks = |e: &usize| mesh.element_kind(*e) == ElementKind::Wedge6;
            if half_section::of(model).is_some() && mesh.element_set(set).unwrap_or(&[]).iter().any(locks) {
                let m =
                    "triangles of 3 nodes lock where metal flows: with [half_section] a material that yields takes \
                         triangles of 6 nodes or quadrilaterals";
                return Err(vec![diag(&self.text, &path, m)]);
            }
            let rule = match str_at(own, "hardening_rule") {
                "isotropic" => Hardening::Isotropic,
                _ => Hardening::Kinematic,
            };
            let law = Law {
                strength: curve("yield_strength"),
                hardening: curve("hardening"),
                rule,
            };
            materials.push((name, place, law, first));
        }
        Ok(Some(YieldingSetup {
            cycles: v["cycles"].as_i64().unwrap_or(1).max(1) as usize,
            cycle_stages: v["cycle_stages"].as_i64().filter(|n| *n > 0).map(|n| n as usize),
            materials,
            found: None,
        }))
    }

    /// The load steps of a stage.
    pub(super) fn yielding_steps(&self) -> Option<usize> {
        (self.yielding.is_some() && !self.given("contact_solver.steps")).then_some(STEPS)
    }
}

impl YieldingSetup {
    /// The stages of the case, the last ones as often as `cycles` says, and the number in a cycle.
    fn path<T: Clone>(&self, stages: &[T]) -> (Vec<T>, usize) {
        let n = self.cycle_stages.unwrap_or(stages.len()).min(stages.len());
        let mut all = stages.to_vec();
        for _ in 1..self.cycles {
            all.extend_from_slice(&stages[stages.len() - n..]);
        }
        (all, n)
    }

    /// The load steps of all solves, for the estimate of the work.
    pub(super) fn load_steps(&self, bodies: &BodiesSetup) -> usize {
        let stages = bodies.stages.as_ref().map_or(1, |s| s.count());
        let before = match (bodies.preloads.is_empty(), bodies.contacts.is_empty()) {
            (true, _) => 0,
            (false, true) => 1,
            (false, false) => 2,
        };
        (before + self.path(&vec![(); stages]).0.len()) * bodies.options.steps
    }

    /// The point array.
    pub(super) fn array(&self) -> Option<(&'static str, &Vec<f64>)> {
        self.found.as_ref().map(|f| ("plastic_strain", &f.nodal))
    }
}

/// Adds the entry `yielding` of the report; nothing without the table.
pub(super) fn add_to_report(r: &mut Map<String, Value>, setup: &SolidSetup) {
    if let Some(f) = setup.yielding.as_ref().and_then(|y| y.found.as_ref()) {
        r.insert(TABLE.into(), f.entry.clone());
        f.warnings.iter().for_each(|m| shell_sections::warn(r, m.clone()));
    }
}

/// A stage as the report tells it: its loads, the step at its end, and the plastic strain before and after it.
struct Told<'a> {
    name: Value,
    end: &'a ContactStep,
    model: &'a SolidModel,
    before: &'a [f64],
    after: &'a [f64],
}

/// The stages of a solve; `names` and `models` go with them.
fn stages_of<'a>(solved: &'a Solved, names: &[Value], models: &[&'a SolidModel]) -> Vec<Told<'a>> {
    let y = &solved.yielded;
    let mut out = Vec::new();
    for (i, after) in y.stages.iter().enumerate() {
        let end = solved.contact.steps.iter().rfind(|s| s.stage == i + 1);
        if let Some(end) = end {
            out.push(Told {
                name: names[i].clone(),
                end,
                model: models[i],
                before: if i == 0 { &y.before } else { &y.stages[i - 1] },
                after,
            });
        }
    }
    out
}

/// Solves a case with `[yielding]`. The model of the setup becomes that at the end of the last stage, with its plastic
/// strain.
pub(super) fn solve(setup: &mut SolidSetup) -> Result<(SolidResult, SolveReport), Vec<Diagnostic>> {
    let (Some(own), Some(bodies)) = (&setup.yielding, &setup.bodies) else {
        return Err(vec![at_table(&setup.text, TABLE, "the case has no contact solve")]);
    };
    let failed = |e: FemError| {
        let key = match temperature::key_of(setup, &e) {
            "solver" => TABLE,
            key => key,
        };
        vec![at_table(
            &setup.text,
            key,
            bodies::name_bodies(&setup.model, bodies.told(&e)),
        )]
    };
    let (pairs, names) = (bodies.pairs(), bodies.names());
    let options = bodies.options.clone().keep(Keep::default());
    let laws: Vec<(usize, Law)> = own.materials.iter().map(|(_, m, l, _)| (*m, l.clone())).collect();

    let mut tightened = None;
    let mut base = setup.model.clone();
    let sections: Vec<_> = bodies.preloads.iter().map(|p| p.preload.section.clone()).collect();
    if !sections.is_empty() {
        let forces: Vec<f64> = bodies.preloads.iter().map(|p| p.preload.force).collect();
        let snug: Vec<f64> = forces.iter().map(|f| SNUG * f).collect();
        let cut = CutModel::new(&setup.model, &sections).map_err(failed)?;
        let free = cut.tightening();
        let run = |m: &SolidModel, full: &[rcfd_fem::loads::NodalForceAt]| {
            let mut stages = vec![Stage::new(m, options.steps).forces(full.to_vec())];
            if !pairs.is_empty() {
                stages.insert(0, Stage::new(m, options.steps).forces(cut.pull(&snug)));
            }
            progress::told(&names, Some("tightening"), m, || {
                solve_stages(&stages, &pairs, &options, &laws, None, false)
            })
        };
        let t = preload::tighten(&cut, &forces, run, |s| &s.contact.result).map_err(failed)?;
        base = cut.locked(&t.shortenings);
        tightened = Some((cut, free, t));
    }

    let (mut models, mut loads) = (vec![base.clone()], vec![json!("all")]);
    let mut on_cut = vec![true];
    if let Some(s) = &bodies.stages {
        models = s.models(&base);
        if let Some(named) = s.named() {
            loads = named.iter().map(|n| json!(n)).collect();
            on_cut = named.iter().map(|n| n.iter().any(|l| l == cut_out::TABLE)).collect();
        }
    }
    if let Some(t) = &setup.temperature {
        // a stage without the temperature is at the reference
        for m in &mut models {
            if temperature_field(m).map_err(failed)?.is_none() {
                let n = m.mesh().nodes().len();
                m.add_load(Load::temperature(vec![t.reference; n], t.reference))
                    .map_err(failed)?;
            }
        }
    }
    let held = cut_out::prescribed(setup);
    let let_go: Vec<Prescribed> = held.iter().map(|p| Prescribed::new(p.node, p.component, 0.0)).collect();
    let (path, in_cycle) = own.path(&(0..models.len()).collect::<Vec<_>>());
    let stages: Vec<Stage> = path
        .iter()
        .map(|&i| {
            let cut = if on_cut[i] { held } else { &let_go };
            Stage::new(&models[i], options.steps).prescribed(cut.to_vec())
        })
        .collect();
    let start = tightened.as_ref().map(|(_, _, t)| &t.solve);
    let part = start.map(|_| "under load");
    let solved = progress::told(&names, part, &base, || {
        solve_stages(&stages, &pairs, &options, &laws, start, true)
    })
    .map_err(failed)?;

    let mut told = Vec::new();
    if let Some((_, free, t)) = &tightened {
        let names = [json!("press in"), json!("bolt up")];
        let n = t.solve.yielded.stages.len();
        told.extend(stages_of(&t.solve, &names[2 - n..], &vec![free; n]));
    }
    let of_path: Vec<Value> = path.iter().map(|&i| loads[i].clone()).collect();
    let on_path: Vec<&SolidModel> = path.iter().map(|&i| &models[i]).collect();
    told.extend(stages_of(&solved, &of_path, &on_path));
    let cut: BTreeSet<usize> = held.iter().map(|p| p.node).collect();
    let cut = Some(&cut).filter(|c| !c.is_empty());
    let mut found = judge(setup, own, &told, &solved.yielded, in_cycle, cut).map_err(failed)?;
    if let Some(cut) = cut {
        let y = &solved.yielded;
        let strains = y.stages.last().unwrap_or(&y.before);
        let at_cut = |e: usize| base.mesh().element_nodes(e).iter().any(|n| cut.contains(n));
        // the verdict on cycles says more about the same place
        let said = found.warnings.iter().any(|m| m.contains("yields at the cut"));
        if !said && y.cells.iter().zip(strains).any(|(&e, a)| *a > 0.0 && at_cut(e)) {
            let m =
                "yielding: metal yields at a cut face, whose displacements come from an elastic run: cut further away";
            found.warnings.push(m.into());
        }
    }

    let mut model = models[path[path.len() - 1]].clone();
    model
        .set_plastic_strain(solved.yielded.plastic.clone())
        .map_err(failed)?;
    let fields = if pairs.is_empty() {
        None
    } else {
        let stages = bodies.stages.as_ref().map(|s| s.along(&path));
        let earlier = tightened.as_ref().map(|(_, _, t)| &t.solve.contact);
        let of_path = earlier.filter(|_| stages.is_some());
        let mut f =
            contact_fields(&model, bodies, stages.as_ref(), &pairs, &solved.contact, of_path).map_err(failed)?;
        f.circles = bodies::circles(earlier, &solved.contact, true);
        Some(f)
    };
    let report = bodies::contact_report(&solved.contact.result, bodies);
    let states = match &tightened {
        Some((cut, _, t)) => t.sections(cut, &solved.contact.result).map_err(failed)?,
        None => Vec::new(),
    };
    setup.model = model;
    if let Some(b) = &mut setup.bodies {
        b.solved = fields;
        b.preloads.iter_mut().zip(states).for_each(|(p, s)| p.state = Some(s));
    }
    if let Some(y) = &mut setup.yielding {
        y.found = Some(found);
    }
    Ok((solved.contact.result, report))
}

/// The largest of `values` with its place; 0 at the first for none above 0.
fn largest(values: impl Iterator<Item = f64>) -> (f64, usize) {
    values
        .enumerate()
        .fold((0.0, 0), |m, (i, v)| if v > m.0 { (v, i) } else { m })
}

/// The entry of the report and the nodal array; the last stages of `told` make the cycles, `in_cycle` each. `cut` holds the
/// nodes of the cut faces.
fn judge(
    setup: &SolidSetup,
    own: &YieldingSetup,
    told: &[Told],
    y: &Yielded,
    in_cycle: usize,
    cut: Option<&BTreeSet<usize>>,
) -> rcfd_fem::Result<Found> {
    let mesh = setup.model.mesh();
    let of_cell = setup.model.material_indices()?;
    let law_of = |q: usize| own.materials.iter().find(|m| m.1 == of_cell[y.cells[q]]);
    let end = y.stages.last().unwrap_or(&y.before);
    // ADR 1843 D8: of a half section the numbers of the full turn
    let half = half_section::of(&setup.model);
    let whole = half.map_or(1.0, |h| h.factor());

    let bodies = setup.bodies.as_ref();
    let mut stages = Vec::new();
    for s in told {
        let mut contacts = Map::new();
        if let Some(b) = bodies.filter(|b| !b.contacts.is_empty()) {
            let set = ContactSet::new(s.model, &b.pairs(), &b.options)?;
            let pressures = set.nodal_pressures(&s.end.nodes)?;
            for (k, (name, _)) in b.contacts.iter().enumerate() {
                let of_pair = || s.end.nodes.iter().zip(&pressures).filter(|(n, _)| n.pair == k);
                let entry = json!({
                    "normal_force": whole * of_pair().map(|(n, _)| n.force).sum::<f64>(),
                    "largest_pressure": of_pair().map(|(_, p)| *p).fold(0.0, f64::max),
                });
                contacts.insert(name.clone(), entry);
            }
        }
        let added = s.after.iter().zip(s.before).map(|(a, b)| a - b);
        stages.push(json!({
            "loads": s.name,
            "added_plastic_strain": largest(added).0,
            "largest_plastic_strain": largest(s.after.iter().copied()).0,
            "contacts": contacts,
        }));
    }

    let mut materials = Map::new();
    let mut coarse = false;
    for (name, place, _, first) in &own.materials {
        let points = || (0..end.len()).filter(|&q| of_cell[y.cells[q]] == *place);
        let (strain, at) = largest(points().map(|q| end[q]));
        let volume = |yielded: bool| -> f64 {
            points()
                .filter(|&q| !yielded || end[q] > 0.0)
                .map(|q| whole * y.volumes[q])
                .sum()
        };
        let point = points().nth(at).filter(|_| strain > 0.0);
        let linear = |q: usize| matches!(mesh.element_kind(y.cells[q]), ElementKind::Tet4 | ElementKind::Hex8);
        // D10 of ADR 1843: the cells of a half section that yield do not lock
        coarse |= half.is_none() && points().any(|q| end[q] > 0.0 && linear(q));
        materials.insert(
            name.clone(),
            json!({
                "largest_plastic_strain": strain,
                "largest_over_strain_at_first_yield": strain / first,
                "at": point.map(|q| half.map_or(y.positions[q], |h| h.place(y.positions[q]))),
                "element": point.map(|q| y.cells[q]),
                "yielded_volume": volume(true),
                "yielded_share": volume(true) / volume(false),
            }),
        );
    }
    let mut entry = json!({ "materials": materials, "stages": stages });
    let mut warnings = Vec::new();
    if own.cycles > 1 {
        let service = &told[told.len() - in_cycle * own.cycles..];
        let added = |c: &[Told]| -> Vec<f64> {
            let (after, before) = (c[in_cycle - 1].after, c[0].before);
            after.iter().zip(before).map(|(a, b)| a - b).collect()
        };
        let cycles: Vec<Vec<f64>> = service.chunks(in_cycle).map(added).collect();
        let judged = Judged {
            mesh,
            yielded: y,
            law: &|q| law_of(q).map(|m| (m.0.as_str(), m.3)),
            cycles: &cycles,
            cut,
        };
        warnings = judged.tell(&mut entry);
    }

    if coarse {
        let m = "yielding: cells with 4 or 8 nodes yield here; they are too stiff where much of a part flows, so its \
                 limit load and the contact pressure come out too high: cells with 10 or 20 nodes do better";
        warnings.push(m.to_string());
    }
    let mut nodal = vec![0.0f64; mesh.nodes().len()];
    // the nodes of a section that was cut are more than those of the mesh of the case
    for (&e, &a) in y.cells.iter().zip(end) {
        for &n in told.last().map_or(mesh, |s| s.model.mesh()).element_nodes(e) {
            if n >= nodal.len() {
                nodal.resize(n + 1, 0.0);
            }
            nodal[n] = nodal[n].max(a);
        }
    }
    nodal.resize(told.last().map_or(mesh, |s| s.model.mesh()).nodes().len(), 0.0);
    Ok(Found { nodal, entry, warnings })
}
