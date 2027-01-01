//! F-1658 (ADR 1740): `[damage]`, the damage of a part that sees blocks of different loads: each block has states of
//! `[fatigue.states]`, factors on single loads, a temperature field of its own if it needs one, and a number of cycles. Within a
//! block the worst pair of states counts, the damages of the blocks are added, and the largest cycle from one block to another
//! is counted once for each pass through all of them.
//!
//! A state with a factor or a field of its own is one more state to solve; what `[fatigue.states]` does with contacts, preloads
//! and temperatures it does with these too. The table is taken out of the parsed file and has a schema of its own.

use super::bodies::at_table;
use super::strength::{Heat, Hot, FIELD};
use super::*;
use rcfd_fem::fatigue::{evaluate_lines, StrengthLine};
use std::borrow::Cow;

const TABLE: &str = "damage";
const NOTE: &str = "in each block one cycle is that of its worst pair of states at the point; smaller cycles in a block are not \
                    added, the order of the blocks has no effect, and of the cycles from one block to another only the largest is \
                    counted, once for each pass";
/// Largest factor on the loads that is looked at.
const LARGEST: f64 = 1e9;
/// The equal steps up to the smallest factor so far, where the damage need not grow with the factor (D14).
const STEPS: usize = 16;
/// Names of blocks whose arrays would have the names of others.
const TAKEN: [&str; 2] = ["rate", "per_pass"];

/// A block of a built case.
#[derive(Debug, Clone, PartialEq)]
pub struct DamageBlock {
    /// The name.
    pub name: String,
    /// The indices of its states.
    pub states: Vec<usize>,
    /// Its cycles in one pass through all blocks.
    pub cycles: f64,
}

/// `[damage]` of a built case.
#[derive(Debug, Clone, PartialEq)]
pub struct DamageSetup {
    /// The blocks, in the order of their names.
    pub blocks: Vec<DamageBlock>,
    /// `below_endurance`; `None` without an endurance limit.
    pub below_endurance: Option<String>,
    /// The sum that is allowed.
    pub allowed_sum: f64,
    /// The number of states; those after them in the list to solve have no load (D13).
    pub states: usize,
    /// For each state the one without its loads; `None` where that has no stress.
    pub unloaded: Vec<Option<usize>>,
    /// Why there is no factor on the loads.
    pub no_factor: Option<String>,
}

/// The schema of `[damage]`, as the table `damage` of an object.
pub fn damage_schema() -> Schema {
    let block = Schema::object()
        .doc("States that the part goes through again and again")
        .field(
            "states",
            Schema::list(Schema::string("")).doc("Two or more states of [fatigue.states] (required)"),
        )
        .field(
            "cycles",
            Schema::float(0.0).doc("The cycles of this block in one pass through all blocks (required)"),
        )
        .field(
            "factors",
            Schema::named(Schema::float(1.0)).doc("Factors on single loads of these states, in this block alone"),
        )
        .field(
            "uniform_temperature",
            Schema::float(0.0)
                .dim(Dimension::TEMPERATURE)
                .doc("The same temperature everywhere in place of the field of [temperature], in this block alone"),
        )
        .field(
            "temperature_file",
            Schema::string("").doc("As temperature.file, in place of the field of [temperature], in this block alone"),
        );
    let table = Schema::object()
        .doc("The damage summed over blocks of different loads (F-1658, ADR 1740)")
        .field("blocks", Schema::named(block).doc("The blocks of one pass"))
        .field(
            "below_endurance",
            Schema::enumeration("same_slope", &["same_slope", "no_damage"]).doc(
                "Cycles below the endurance limit; required with one: same_slope = they count along the line, as after larger \
                 cycles, no_damage = they do not count",
            ),
        )
        .field(
            "allowed_sum",
            Schema::float(1.0).doc("The sum of the damage at which the life ends"),
        );
    Schema::object()
        .doc("The blocks of loads of a solid case file (F-1658, ADR 1740)")
        .field(TABLE, table)
}

/// The parsed file without `[damage]` and that table alone; `(None, None)` without it.
pub(super) fn split(raw: &Value) -> (Option<Value>, Option<Value>) {
    let mut main = raw.clone();
    match main.as_object_mut().and_then(|m| m.remove(TABLE)) {
        Some(v) => (Some(main), Some(json!({ TABLE: v }))),
        None => (None, None),
    }
}

/// The states that the blocks need, before they have a model.
struct Wanted {
    name: String,
    loads: Vec<String>,
    factors: Vec<(String, f64)>,
    /// The index of the block whose field it has.
    own: Option<usize>,
}

impl SolidCase {
    fn block(&self, name: &str) -> &Value {
        self.damage.as_ref().map_or(&Value::Null, |v| &v["blocks"][name])
    }

    fn block_names(&self) -> Vec<String> {
        self.damage
            .as_ref()
            .map_or_else(Vec::new, |v| sorted_names(&v["blocks"]))
    }

    /// The files of the blocks, `(key, file)`, for a caller that confines them before the build.
    pub(super) fn damage_files(&self) -> Vec<(String, String)> {
        let file = |name: String| {
            let file = str_at(self.block(&name), "temperature_file").to_string();
            (!file.is_empty()).then(|| (format!("damage.blocks.{name}.temperature_file"), file))
        };
        self.block_names().into_iter().filter_map(file).collect()
    }

    /// Whether the case has an endurance limit.
    fn has_endurance(&self) -> bool {
        self.given("fatigue.endurance")
            || sorted_names(&self.data()["materials"])
                .iter()
                .any(|n| self.given(&format!("temperature.materials.{n}.endurance")))
    }

    /// The refusals of the table (ADR 1740).
    pub(super) fn damage_errors(&self) -> Vec<Diagnostic> {
        let Some(v) = &self.damage else {
            return Vec::new();
        };
        let t = &self.text;
        if !self.fatigue_states() {
            return vec![at_table(t, TABLE, "applies to [fatigue.states]")];
        }
        let mut out = Vec::new();
        if self.states_cycle() {
            let m = "contact_solver.state_path = \"cycle\" does not go with [damage]: each block would repeat on its own, and what \
                     the way from one block to the next leaves behind is not said by the file";
            out.push(at_table(t, TABLE, m));
        }
        let key = "damage.below_endurance";
        match (self.has_endurance(), self.given(key)) {
            (true, false) => {
                let m = "damage.below_endurance is required with an endurance limit: \"same_slope\" counts the cycles below it along \
                         the line, since after larger cycles small ones do damage; \"no_damage\" leaves them out";
                out.push(at_table(t, TABLE, m));
            }
            (false, true) => out.push(diag(t, key, "applies to an endurance limit, and the case has none")),
            _ => {}
        }
        let allowed = f64_at(v, "allowed_sum");
        if !(allowed > 0.0 && allowed.is_finite()) {
            out.push(diag(t, "damage.allowed_sum", format!("{allowed}: must be above 0")));
        }
        let names = self.block_names();
        if names.is_empty() {
            out.push(at_table(t, TABLE, "required: at least one [damage.blocks.<name>]"));
        }
        let states = self.state_loads();
        for name in &names {
            self.block_errors(name, &states, &mut out);
        }
        let used: Vec<String> = names.iter().flat_map(|n| strings(self.block(n), "states")).collect();
        for (state, _) in states.iter().filter(|(s, _)| !used.contains(s)) {
            out.push(diag(t, &format!("fatigue.states.{state}"), "in no block of [damage]"));
        }
        out
    }

    fn block_errors(&self, name: &str, states: &[(String, Vec<String>)], out: &mut Vec<Diagnostic>) {
        let t = &self.text;
        let b = self.block(name);
        let path = format!("damage.blocks.{name}");
        let at = |k: &str| format!("{path}.{k}");
        if TAKEN.contains(&name) {
            let m = format!("the array damage_{name} of the .vtu would mean another thing: take another name");
            out.push(diag(t, &path, m));
        }
        let own = strings(b, "states");
        if own.len() < 2 {
            let key = if self.given(&at("states")) {
                at("states")
            } else {
                path.clone()
            };
            out.push(diag(t, &key, "required: states, two or more of [fatigue.states]"));
        }
        for (i, s) in own.iter().enumerate() {
            if !states.iter().any(|(n, _)| n == s) {
                let known: Vec<&str> = states.iter().map(|s| s.0.as_str()).collect();
                let m = format!("state '{s}' does not exist (states: {})", known.join(", "));
                out.push(diag(t, &at("states"), m));
            } else if own[..i].contains(s) {
                out.push(diag(t, &at("states"), format!("state '{s}' is twice in this block")));
            }
        }
        let cycles = f64_at(b, "cycles");
        if !(cycles > 0.0 && cycles.is_finite()) {
            let key = if self.given(&at("cycles")) {
                at("cycles")
            } else {
                path.clone()
            };
            out.push(diag(t, &key, "required: cycles, a number above 0"));
        }
        let loads: Vec<&String> = states
            .iter()
            .filter(|(n, _)| own.contains(n))
            .flat_map(|(_, l)| l)
            .collect();
        for load in sorted_names(&b["factors"]) {
            let key = format!("{path}.factors.{load}");
            let factor = f64_at(&b["factors"], &load);
            if load == FIELD && self.temperature.is_some() {
                let m = "a temperature is not a load to multiply: use uniform_temperature or temperature_file";
                out.push(diag(t, &key, m));
            } else if !loads.contains(&&load) {
                out.push(diag(t, &key, format!("load '{load}' is in no state of this block")));
            } else if !factor.is_finite() {
                out.push(diag(t, &key, format!("{factor}: must be finite")));
            }
        }
        let fields: Vec<&str> = ["uniform_temperature", "temperature_file"]
            .into_iter()
            .filter(|k| self.given(&at(k)))
            .collect();
        let Some(first) = fields.first() else { return };
        if fields.len() == 2 {
            let m = "one field: 'uniform_temperature' is given";
            out.push(diag(t, &at("temperature_file"), m));
        }
        if self.temperature.is_none() {
            out.push(diag(
                t,
                &at(first),
                "takes the place of the field of [temperature]: the case has none",
            ));
        } else if !loads.iter().any(|l| *l == FIELD) {
            out.push(diag(t, &at(first), "no state of this block names \"temperature\""));
        }
        if *first == "uniform_temperature" && !f64_at(b, first).is_finite() {
            out.push(diag(t, &at(first), "must be finite"));
        }
        if fields.contains(&"temperature_file") && str_at(b, "temperature_file").is_empty() {
            out.push(diag(t, &at("temperature_file"), "required: a file name"));
        }
    }

    /// The field of its own of a block, for the `n` nodes of the mesh.
    fn block_field(&self, name: &str, n: usize) -> Result<Option<Vec<f64>>, Diagnostic> {
        let b = self.block(name);
        let key = |k: &str| format!("damage.blocks.{name}.{k}");
        if self.given(&key("uniform_temperature")) {
            return Ok(Some(vec![f64_at(b, "uniform_temperature"); n]));
        }
        let file = str_at(b, "temperature_file");
        if file.is_empty() {
            return Ok(None);
        }
        let path = self.base_dir.join(file);
        std::fs::read_to_string(&path)
            .map_err(|e| e.to_string())
            .and_then(|text| temperature::read_field(&text, n))
            .map(Some)
            .map_err(|m| diag(&self.text, &key("temperature_file"), format!("{}: {m}", path.display())))
    }

    /// The states to solve and the blocks (D3, D13); `None` without the table.
    pub(super) fn damage_setup(
        &self,
        unloaded: &SolidModel,
        named_loads: &[(String, Load)],
    ) -> Result<Option<(Vec<FatigueState>, DamageSetup)>, Diagnostic> {
        let Some(v) = &self.damage else {
            return Ok(None);
        };
        let names = self.block_names();
        let of_file = self.state_loads();
        let n = unloaded.mesh().nodes().len();
        let mut fields = Vec::with_capacity(names.len());
        let mut wanted: Vec<Wanted> = Vec::new();
        for (k, name) in names.iter().enumerate() {
            let b = self.block(name);
            fields.push(self.block_field(name, n)?);
            for state in strings(b, "states") {
                let loads = of_file.iter().find(|(s, _)| *s == state).map(|s| s.1.clone());
                let loads = loads.unwrap_or_default();
                let factors: Vec<(String, f64)> = sorted_names(&b["factors"])
                    .into_iter()
                    .filter(|l| loads.contains(l))
                    .map(|l| (l.clone(), f64_at(&b["factors"], &l)))
                    .collect();
                let own = (fields[k].is_some() && loads.iter().any(|l| l == FIELD)).then_some(k);
                let name = match own.is_some() || !factors.is_empty() {
                    true => format!("{name}.{state}"),
                    false => state,
                };
                if !wanted.iter().any(|w| w.name == name) {
                    wanted.push(Wanted {
                        name,
                        loads,
                        factors,
                        own,
                    });
                }
            }
        }
        wanted.sort_by(|a, b| a.name.cmp(&b.name));
        let mut states = Vec::with_capacity(wanted.len());
        for w in &wanted {
            let mut model = unloaded.clone();
            for (name, load) in named_loads.iter().filter(|(l, _)| w.loads.contains(l)) {
                let factor = w.factors.iter().find(|(l, _)| l == name).map(|f| f.1);
                let load = factor.map_or_else(|| Ok(load.clone()), |f| load.scaled(f));
                if let Err(e) = load.and_then(|l| model.add_load(l)) {
                    let key = match (factor, w.name.split_once('.')) {
                        (Some(_), Some((block, _))) => format!("damage.blocks.{block}.factors.{name}"),
                        _ => format!("fatigue.states.{}", w.name),
                    };
                    return Err(diag(&self.text, &key, e.to_string()));
                }
            }
            states.push(FatigueState {
                name: w.name.clone(),
                loads: w.loads.clone(),
                model: Box::new(model),
                field: w.own.and_then(|k| fields[k].clone()),
                prescribed: Vec::new(),
            });
        }
        let index = |block: &str, state: String| {
            let own = format!("{block}.{state}");
            let at = |name: &str| wanted.iter().position(|w| w.name == name);
            at(&own).or_else(|| at(&state))
        };
        let block = |name: &String| DamageBlock {
            states: strings(self.block(name), "states")
                .into_iter()
                .filter_map(|s| index(name, s))
                .collect(),
            cycles: f64_at(self.block(name), "cycles"),
            name: name.clone(),
        };
        let blocks: Vec<DamageBlock> = names.iter().map(block).collect();
        let mut setup = DamageSetup {
            blocks,
            below_endurance: self.has_endurance().then(|| str_at(v, "below_endurance").to_string()),
            allowed_sum: f64_at(v, "allowed_sum"),
            states: states.len(),
            unloaded: vec![None; states.len()],
            no_factor: None,
        };
        if self.given("contacts") {
            let m = "with [contacts] the stress does not grow in a straight line with the loads";
            setup.no_factor = Some(m.into());
            return Ok(Some((states, setup)));
        }
        // the states without their loads: one for each temperature
        let moved = |c: &Constraint| match c {
            Constraint::Displacement { value, .. } | Constraint::Linear { value, .. } => *value != 0.0,
            _ => false,
        };
        // the given force of a flat face acts in every state and is no load of a block (ADR 1748)
        let faces = self.flat_faces.as_ref();
        let forced = faces.is_some_and(|v| sorted_names(v).iter().any(|n| f64_at(&v[n], "force") != 0.0));
        let stressed = forced || self.given("preloads") || unloaded.constraints().iter().any(moved);
        let mut kinds: Vec<(bool, Option<usize>)> = Vec::new();
        for (k, w) in wanted.iter().enumerate() {
            let kind = (w.loads.iter().any(|l| l == FIELD), w.own);
            if !(kind.0 || stressed) {
                continue;
            }
            let found = kinds.iter().position(|x| *x == kind).unwrap_or_else(|| {
                kinds.push(kind);
                states.push(FatigueState {
                    name: match kind {
                        (false, _) => "without loads".into(),
                        (true, None) => "temperature without loads".into(),
                        (true, Some(b)) => format!("temperature of {} without loads", names[b]),
                    },
                    loads: if kind.0 { vec![FIELD.to_string()] } else { Vec::new() },
                    model: Box::new(unloaded.clone()),
                    field: kind.1.and_then(|b| fields[b].clone()),
                    prescribed: Vec::new(),
                });
                kinds.len() - 1
            });
            setup.unloaded[k] = Some(setup.states + found);
        }
        Ok(Some((states, setup)))
    }
}

/// The cycle of a block, or between blocks, at a place.
#[derive(Debug, Clone, PartialEq)]
struct Part {
    pair: [usize; 2],
    point: PointFatigue,
    temperature: f64,
}

/// The damage at a place.
#[derive(Debug, Clone, PartialEq)]
struct AtPlace {
    /// The cycle of each block.
    blocks: Vec<Part>,
    /// The cycle between the blocks, where it is larger than theirs.
    between: Option<Part>,
    sum: f64,
}

/// Two states and the specifications they are judged by.
struct Pair<'a> {
    states: [usize; 2],
    /// The blocks with both; none for a pair between blocks.
    blocks: Vec<usize>,
    lines: Cow<'a, [StrengthLine]>,
}

/// The damage of the blocks.
#[derive(Debug, Clone, PartialEq)]
pub struct DamageResult {
    /// The damage of one pass at every node.
    pub per_pass: Vec<f64>,
    /// The part of each block in it.
    pub of_blocks: Vec<Vec<f64>>,
    /// The factor on all loads at which the first point has the allowed sum.
    pub factor_on_loads: Option<f64>,
    note: Option<String>,
    /// The place that decides at every node.
    places: Vec<usize>,
    /// The node of the largest damage with its cycles.
    worst: Option<(usize, AtPlace)>,
}

struct Judge<'a> {
    setup: &'a DamageSetup,
    spec: Vec<StrengthLine>,
    hot: Option<&'a Hot<'a>>,
    solved: &'a [SolvedState],
    unloaded: &'a [SolvedState],
}

impl<'a> Judge<'a> {
    /// The pairs of a place.
    fn pairs(&self, place: usize) -> Result<Vec<Pair<'_>>, FemError> {
        let n = self.solved.len();
        let mut out = Vec::with_capacity(n * (n - 1) / 2);
        for i in 0..n {
            for j in i + 1..n {
                let both = |b: &DamageBlock| b.states.contains(&i) && b.states.contains(&j);
                let blocks = self.setup.blocks.iter().enumerate();
                let lines = match self.hot {
                    Some(h) => {
                        let mut lines = h.lines(&self.spec[0].spec, place, [i, j])?;
                        lines.iter_mut().for_each(|l| self.below(&mut l.spec));
                        Cow::Owned(lines)
                    }
                    None => Cow::Borrowed(&self.spec[..]),
                };
                out.push(Pair {
                    states: [i, j],
                    blocks: blocks.filter(|(_, b)| both(b)).map(|(k, _)| k).collect(),
                    lines,
                });
            }
        }
        Ok(out)
    }

    /// Takes the endurance limit away where cycles below it count (D6).
    fn below(&self, spec: &mut FatigueSpec) {
        if self.setup.below_endurance.as_deref() == Some("same_slope") {
            spec.curve = spec.curve.clone().without_endurance();
        }
    }

    /// The stress of a state at a place with all loads multiplied by `factor` (D13).
    fn stress(&self, state: usize, place: usize, factor: f64) -> [f64; 6] {
        let s = &self.solved[state].stress[place];
        match self.setup.unloaded[state] {
            _ if factor == 1.0 => *s,
            None => s.map(|x| factor * x),
            Some(k) => {
                let s0 = &self.unloaded[k - self.setup.states].stress[place];
                std::array::from_fn(|c| s0[c] + factor * (s[c] - s0[c]))
            }
        }
    }

    /// The damage of a pass at a place (D4, D5).
    fn at(&self, pairs: &[Pair], place: usize, factor: f64) -> Result<AtPlace, FemError> {
        let mut blocks: Vec<Option<Part>> = vec![None; self.setup.blocks.len()];
        let mut between: Option<Part> = None;
        for p in pairs {
            let [a, b] = p.states.map(|s| self.stress(s, place, factor));
            let r = evaluate_lines(&p.lines, &a, &b)?;
            let part = Part {
                pair: p.states,
                point: r.point,
                temperature: p.lines[r.line].temperature,
            };
            let worse = |old: &Option<Part>| !old.as_ref().is_some_and(|o| !part.point.is_worse_than(&o.point));
            if p.blocks.is_empty() {
                if worse(&between) {
                    between = Some(part);
                }
                continue;
            }
            for &k in &p.blocks {
                if worse(&blocks[k]) {
                    blocks[k] = Some(part.clone());
                }
            }
        }
        // each block has two states or more, so a pair
        let blocks: Vec<Part> = blocks.into_iter().flatten().collect();
        let between = between.filter(|b| blocks.iter().all(|o| b.point.life < o.point.life));
        let cycles = self.setup.blocks.iter().map(|b| b.cycles);
        let sum: f64 = blocks.iter().zip(cycles).map(|(p, n)| n / p.point.life).sum();
        let sum = sum + between.as_ref().map_or(0.0, |b| 1.0 / b.point.life);
        Ok(AtPlace { blocks, between, sum })
    }

    /// The sum alone; endless where a mean is at or above the strength (D14).
    fn sum(&self, pairs: &[Pair], place: usize, factor: f64) -> Result<f64, FemError> {
        match self.at(pairs, place, factor) {
            Ok(x) => Ok(x.sum),
            Err(FemError::InvalidValue { key: "mean stress", .. }) => Ok(f64::INFINITY),
            Err(e) => Err(e),
        }
    }
}

/// The largest factor up to `best` below which `sum` stays within `allowed`; `scan`: the sum need not grow with the factor
/// (D14). `best` may be infinite; the result is then infinite if nothing up to [`LARGEST`] reaches the sum.
fn largest_factor(
    sum: impl Fn(f64) -> Result<f64, FemError>,
    allowed: f64,
    best: f64,
    scan: bool,
) -> Result<f64, FemError> {
    let mut up = best;
    if best.is_infinite() {
        up = 1.0;
        while sum(up)? <= allowed {
            up *= 2.0;
            if up > LARGEST {
                return Ok(best);
            }
        }
    } else if !scan && sum(best)? <= allowed {
        return Ok(best);
    }
    let mut low = 0.0;
    if scan {
        let step = up / STEPS as f64;
        let mut first = None;
        for k in 1..=STEPS {
            let at = if k == STEPS { up } else { k as f64 * step };
            if sum(at)? > allowed {
                first = Some(at);
                break;
            }
            low = at;
        }
        match first {
            Some(at) => up = at,
            None => return Ok(best),
        }
    }
    for _ in 0..200 {
        let middle = 0.5 * (low + up);
        if up - low <= 1e-12 * up || middle <= low || middle >= up {
            break;
        }
        if sum(middle)? > allowed {
            up = middle;
        } else {
            low = middle;
        }
    }
    Ok(low)
}

/// The damage of the solved states (D4 to D14); `unloaded`: those without loads.
pub(super) fn judge(
    setup: &DamageSetup,
    spec: &FatigueSpec,
    hot: Option<&Hot>,
    (solved, unloaded): (&[SolvedState], &[SolvedState]),
    places: &Places,
) -> Result<DamageResult, FemError> {
    let mut spec = spec.clone();
    spec.design_life = None;
    let mut judge = Judge {
        setup,
        spec: Vec::new(),
        hot,
        solved,
        unloaded,
    };
    if hot.is_none() {
        judge.below(&mut spec);
    }
    judge.spec.push(StrengthLine {
        temperature: f64::NAN,
        spec,
    });
    let count = places.len();
    let mut sums = Vec::with_capacity(count);
    let mut parts: Vec<Vec<f64>> = vec![Vec::with_capacity(count); setup.blocks.len()];
    let mut best = f64::INFINITY;
    let mut note = setup.no_factor.clone();
    let stressed = setup.unloaded.iter().any(Option::is_some);
    for place in 0..count {
        let pairs = judge.pairs(place)?;
        let found = judge.at(&pairs, place, 1.0)?;
        sums.push(found.sum);
        for ((out, p), b) in parts.iter_mut().zip(&found.blocks).zip(&setup.blocks) {
            out.push(b.cycles / p.point.life);
        }
        if note.is_some() {
            continue;
        }
        let sum = |f: f64| judge.sum(&pairs, place, f);
        if stressed && sum(0.0)? > setup.allowed_sum {
            note = Some(
                "the allowed sum is passed without any load, by temperature, preload, the force of a flat face or given displacements alone"
                    .into(),
            );
            continue;
        }
        let scan = stressed || pairs.iter().any(|p| p.blocks.is_empty());
        best = largest_factor(sum, setup.allowed_sum, best, scan)?;
    }
    if note.is_none() && best.is_infinite() {
        note = Some(format!("no factor up to {LARGEST:e} reaches the allowed sum"));
    }
    let deciding = places.decide(|a, b| sums[b] > sums[a]);
    let at_nodes = |values: &[f64]| -> Vec<f64> { deciding.iter().map(|&p| values[p]).collect() };
    let per_pass = at_nodes(&sums);
    let mut node: Option<usize> = None;
    for (n, d) in per_pass.iter().enumerate() {
        if !node.is_some_and(|b| *d <= per_pass[b]) {
            node = Some(n);
        }
    }
    let worst = match node {
        Some(n) => Some((n, judge.at(&judge.pairs(deciding[n])?, deciding[n], 1.0)?)),
        None => None,
    };
    Ok(DamageResult {
        of_blocks: parts.iter().map(|p| at_nodes(p)).collect(),
        per_pass,
        factor_on_loads: note.is_none().then_some(best),
        note,
        places: deciding,
        worst,
    })
}

/// A number of the report that may be endless.
fn number(x: f64) -> Value {
    if x.is_finite() {
        json!(x)
    } else {
        json!("infinite")
    }
}

impl DamageResult {
    /// The passes through all blocks at a damage of `d` for each.
    fn passes(setup: &DamageSetup, d: f64) -> f64 {
        setup.allowed_sum / d
    }

    /// The entry `damage` of the report (D9).
    pub(super) fn entry(
        &self,
        setup: &DamageSetup,
        mesh: &SolidMesh,
        states: &[SolvedState],
        hot: bool,
        material: impl Fn(usize) -> Option<String>,
    ) -> Option<Value> {
        let (node, at) = self.worst.as_ref()?;
        let share = |d: f64| if at.sum > 0.0 { d / at.sum } else { 0.0 };
        let part = |p: &Part, cycles: f64| {
            let mut v = json!({"share": share(cycles / p.point.life), "cycles": cycles, "life": number(p.point.life),
                               "amplitude": p.point.amplitude, "mean": p.point.mean,
                               "states": p.pair.map(|k| states[k].name.as_str())});
            if hot {
                v["temperature"] = json!(p.temperature);
            }
            v
        };
        let of = setup.blocks.iter().zip(&at.blocks);
        let blocks: Map<String, Value> = of.map(|(b, p)| (b.name.clone(), part(p, b.cycles))).collect();
        let mut v = json!({"per_pass": number(at.sum), "node": node, "position": mesh.nodes()[*node], "blocks": blocks,
                           "between": at.between.as_ref().map(|p| part(p, 1.0)),
                           "passes": number(DamageResult::passes(setup, at.sum)), "allowed_sum": setup.allowed_sum,
                           "below_endurance": setup.below_endurance, "factor_on_loads": self.factor_on_loads,
                           "assumptions": NOTE});
        if let Some(m) = &self.note {
            v["factor_note"] = json!(m);
        }
        if let Some(m) = material(self.places[*node]) {
            v["material"] = json!(m);
        }
        Some(v)
    }

    /// The point arrays (D9).
    pub(super) fn arrays(&self, setup: &DamageSetup) -> Vec<(String, Vec<f64>)> {
        let passes = self.per_pass.iter().map(|d| DamageResult::passes(setup, *d)).collect();
        let mut out = vec![
            ("damage_per_pass".to_string(), self.per_pass.clone()),
            ("passes".to_string(), passes),
        ];
        let of = setup.blocks.iter().zip(&self.of_blocks);
        out.extend(of.map(|(b, d)| (format!("damage_{}", b.name), d.clone())));
        out
    }
}

/// The temperatures of states.
pub(super) fn heats<'a>(states: impl Iterator<Item = (&'a [String], Option<&'a Vec<f64>>)>) -> Vec<Heat<'a>> {
    states.map(|(loads, own)| Heat::of(loads, own)).collect()
}
