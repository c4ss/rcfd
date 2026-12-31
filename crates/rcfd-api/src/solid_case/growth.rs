//! F-1662 (ADR 1744): the table `[growth]` of the solid case file: a named surface moves outwards where its stress is above
//! a target and inwards where it is below, round after round, until the stress on it is even. [`shape`] has the geometry.
//!
//! The table is taken out of the parsed file and checked by a schema of its own ([`growth_schema`]). A case without it takes
//! the path it took before.

pub(super) mod shape;

use super::*;
use rcfd_core::cancel;
use rcfd_core::vec3::{norm, sub};
use rcfd_fem::recover::first_equal_materials;
use rcfd_io::native_mesh::{to_bytes, NativeMesh};
use shape::{Aim, Limits, Measured, Shape, Step};
use std::time::Instant;

pub(super) const TABLE: &str = "growth";
const STATE_FILE: &str = "growth.state";
const STATE_FORMAT: &str = "rcfd-growth-state/1";
const MESH_FILE: &str = "growth.rcfdmesh";
const NO_PROOF: &str =
    "The surface was evened out for the loads of this case. It is not a proof of strength: check the part \
                        with all its loads.";
/// The other tables a case with `[growth]` may have.
const TAKEN: [&str; 14] = [
    "title",
    "mesh",
    "mesh_map",
    "node_sets",
    "materials",
    "orthotropic_materials",
    "constraints",
    "loads",
    "analysis",
    "solver",
    "output",
    "temperature",
    "fatigue",
    TABLE,
];
/// A run whose free places come no nearer to the target in this many rounds is at rest.
const PATIENCE: usize = 10;
/// The keys that a run which goes on may change, and `[growth]` without them is part of the mark.
const MAY_CHANGE: [&str; 3] = ["rounds", "even_within", "continue_from"];

/// `[growth]` of a built case.
#[derive(Debug, Clone)]
pub struct GrowthSetup {
    shape: Shape,
    by_safety: bool,
    aim: Aim,
    rounds: usize,
    even_within: f64,
    continue_from: Option<PathBuf>,
    /// What a state must belong to: a name and its hash.
    marks: Map<String, Value>,
}

/// A run of `[growth]` (ADR 1744): the case on its last shape, the report and the files written.
#[derive(Debug, Clone)]
pub struct GrowthRun {
    /// The case built on the last shape.
    pub setup: SolidSetup,
    /// Whether it was asked to stop before its last round.
    pub stopped: bool,
    /// The JSON report.
    pub report: Value,
    /// The files written.
    pub written: Vec<PathBuf>,
}

/// The schema of `[growth]`, as the table `growth` of an object.
pub fn growth_schema() -> Schema {
    let length = |default: f64| Schema::float(default).dim(Dimension::LENGTH);
    let case = Schema::object().doc("Loads that act together").field(
        "loads",
        Schema::list(Schema::string("")).doc("The names of the loads (required)"),
    );
    let table = Schema::object()
        .doc("A surface that grows where its stress is high until the stress is even (ADR 1744)")
        .field(
            "surface",
            Schema::string("").doc("The surface set that moves (required)"),
        )
        .field(
            "by",
            Schema::enumeration("von_mises", &["von_mises", "fatigue"])
                .doc("What is made even: the von Mises stress, or the safety factor of [fatigue]"),
        )
        .field(
            "target",
            Schema::float(0.0)
                .dim(Dimension::PRESSURE)
                .doc("by = von_mises: the stress wanted; without it the mean over the surface"),
        )
        .field(
            "target_safety",
            Schema::float(0.0).doc("by = fatigue: the safety factor wanted; without it the mean over the surface"),
        )
        .field(
            "keep_volume",
            Schema::boolean(false).doc("The volume of the part stays, in place of a target"),
        )
        .field("rounds", Schema::int(30).range(1.0, 1000.0).doc("The most rounds"))
        .field(
            "even_within",
            Schema::float(0.02).doc("The run ends when every place is this near to the target, as a share of it"),
        )
        .field(
            "stay",
            Schema::list(Schema::string("")).doc("Surface sets whose nodes do not move"),
        )
        .field(
            "smallest_radius",
            length(0.0).doc("The smallest radius on the surface, hollow or bulging; 0 = no limit"),
        )
        .field(
            "smallest_wall",
            length(0.0).doc("The least distance to the wall opposite of the surface; 0 = no limit"),
        )
        .field(
            "largest_move",
            length(0.0).doc("The largest distance from the first mesh; 0 = no limit"),
        )
        .field(
            "smoothing",
            length(0.0).doc("The length over which a step is smooth; 0 = 3 times the mean edge on the surface"),
        )
        .field(
            "continue_from",
            Schema::string("").doc("The growth.state of an earlier run to go on from, relative to the case file"),
        )
        .field(
            "cases",
            Schema::named(case).doc("Sets of loads that act one after another; the largest stress of all counts"),
        );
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
    /// The refusals of the table (D11).
    pub(super) fn growth_errors(&self) -> Vec<Diagnostic> {
        let Some(v) = &self.growth else {
            return Vec::new();
        };
        let t = &self.text;
        let d = self.data();
        let mut out = Vec::new();
        let mut no = |key: &str, m: String| out.push(diag(t, key, m));
        for k in sorted_names(&self.raw) {
            if !TAKEN.contains(&k.as_str()) {
                no(&k, format!("does not apply with [{TABLE}]"));
            }
        }
        if self.given("mesh.excluded_sets") {
            no("mesh.excluded_sets", format!("does not apply with [{TABLE}]"));
        }
        let kind = str_at(&d["analysis"], "type");
        if self.given("analysis.type") && kind != "static" {
            no(TABLE, format!("does not apply to [analysis] type = \"{kind}\""));
        }
        let key = |k: &str| format!("{TABLE}.{k}");
        if str_at(v, "surface").is_empty() {
            no(&key("surface"), "required: a surface set".into());
        }
        let fatigue = str_at(v, "by") == "fatigue";
        if fatigue && !self.given("fatigue") {
            no(&key("by"), "needs the table [fatigue]".into());
        } else if fatigue && !self.given("fatigue.design_life") {
            no(
                &key("by"),
                "needs fatigue.design_life, which the safety factor is for".into(),
            );
        } else if !fatigue && self.given("fatigue") {
            no("fatigue", "goes with growth.by = \"fatigue\"".into());
        }
        for (k, of_fatigue) in [("target", false), ("target_safety", true)] {
            if !self.given(&key(k)) {
                continue;
            }
            let x = f64_at(v, k);
            if of_fatigue != fatigue {
                let by = if of_fatigue { "fatigue" } else { "von_mises" };
                no(&key(k), format!("goes with growth.by = \"{by}\""));
            } else if v["keep_volume"] == true {
                no(
                    &key(k),
                    "does not go with keep_volume, which gives the target: use one".into(),
                );
            } else if !(x > 0.0 && x.is_finite()) {
                no(&key(k), format!("{x} must be above 0"));
            }
        }
        for k in ["smallest_radius", "smallest_wall", "largest_move", "smoothing"] {
            let x = f64_at(v, k);
            if !(x >= 0.0 && x.is_finite()) {
                no(&key(k), format!("{x} must be 0 or more"));
            }
        }
        let within = f64_at(v, "even_within");
        if !(within > 0.0 && within < 1.0) {
            no(&key("even_within"), format!("{within} must be above 0 and below 1"));
        }
        let known = sorted_names(&d["loads"]);
        let cases = sorted_names(&v["cases"]);
        if fatigue && !cases.is_empty() {
            no(&key("cases"), "by = \"fatigue\" takes the loads of [fatigue]".into());
        }
        if known.is_empty() && !self.given("temperature") {
            no(TABLE, "no load: nothing gives a stress".into());
        }
        for name in &cases {
            let at = key(&format!("cases.{name}.loads"));
            let loads = strings(&v["cases"][name], "loads");
            if loads.is_empty() {
                no(&at, "required: names of loads".into());
            }
            for (i, l) in loads.iter().enumerate() {
                if !known.contains(l) {
                    no(&at, format!("load '{l}' does not exist (loads: {})", known.join(", ")));
                } else if loads[..i].contains(l) {
                    no(&at, format!("load '{l}' is named twice"));
                }
            }
        }
        for l in known.iter().filter(|_| !cases.is_empty()) {
            if !cases.iter().any(|c| strings(&v["cases"][c], "loads").contains(l)) {
                no(&key("cases"), format!("load '{l}' is in no case"));
            }
        }
        out
    }

    /// The models of `[growth.cases]`, by name; empty without them.
    pub(super) fn growth_cases(
        &self,
        unloaded: Option<&SolidModel>,
        loads: &[(String, Load)],
    ) -> Result<Vec<(String, SolidModel)>, Vec<Diagnostic>> {
        let (Some(v), Some(unloaded)) = (&self.growth, unloaded) else {
            return Ok(Vec::new());
        };
        let one = |name: String| {
            let named = strings(&v["cases"][&name], "loads");
            let mut model = unloaded.clone();
            for (_, load) in loads.iter().filter(|(n, _)| named.contains(n)) {
                let refused =
                    |e: FemError| vec![diag(&self.text, &format!("{TABLE}.cases.{name}.loads"), e.to_string())];
                model.add_load(load.clone()).map_err(refused)?;
            }
            Ok((name, model))
        };
        sorted_names(&v["cases"]).into_iter().map(one).collect()
    }

    /// The table of a case that is built as `setup` on the mesh `first`; `None` without it.
    pub(super) fn growth_setup(
        &self,
        first: SolidMesh,
        setup: &SolidSetup,
    ) -> Result<Option<GrowthSetup>, Vec<Diagnostic>> {
        let Some(v) = &self.growth else {
            return Ok(None);
        };
        let t = &self.text;
        let at = |k: &str| format!("{TABLE}.{k}");
        let refused = |key: &str, m: String| vec![diag(t, key, m)];
        let solid = first.blocks().iter().all(|b| b.kind().is_solid());
        if !solid {
            return Err(refused(TABLE, "takes a mesh of volume elements only".into()));
        }
        let known = |set: &str| {
            let names: Vec<&str> = first.surface_set_names().collect();
            format!(
                "surface set '{set}' does not exist (surface sets: {})",
                names.join(", ")
            )
        };
        let surface = str_at(v, "surface");
        let faces = first
            .surface_set(surface)
            .ok_or_else(|| refused(&at("surface"), known(surface)))?
            .to_vec();
        let mut stay = Vec::new();
        for set in strings(v, "stay") {
            stay.extend(
                first
                    .surface_set_nodes(&set)
                    .map_err(|_| refused(&at("stay"), known(&set)))?,
            );
        }
        let model = &setup.model;
        let same = first_equal_materials(model);
        let of = model
            .material_indices()
            .map_err(|e| refused("materials", e.to_string()))?;
        let material: Vec<usize> = of.iter().map(|&m| same[m]).collect();
        let limits = Limits {
            radius: f64_at(v, "smallest_radius"),
            wall: f64_at(v, "smallest_wall"),
            r#move: f64_at(v, "largest_move"),
        };
        let smoothing = Some(f64_at(v, "smoothing")).filter(|r| *r > 0.0);
        let marks = self.growth_marks(&first);
        let shape =
            Shape::new(first, &faces, &stay, &material, limits, smoothing).map_err(|m| refused(&at("surface"), m))?;
        let nodes = shape.first().nodes();
        let begin = shape.measure(nodes);
        for (key, limit, found) in [
            ("smallest_radius", limits.radius, begin.radius),
            ("smallest_wall", limits.wall, begin.wall),
        ] {
            if let Some(l) = found.filter(|l| l.value < limit) {
                let m = format!(
                    "the first mesh has {} m at node {}, {:?}, less than {limit} m: the surface cannot begin there",
                    l.value, l.node, nodes[l.node]
                );
                return Err(refused(&at(key), m));
            }
        }
        let by_safety = str_at(v, "by") == "fatigue";
        let (target, safety) = (f64_at(v, "target"), f64_at(v, "target_safety"));
        let aim = if v["keep_volume"] == true {
            Aim::Volume(shape.volume(nodes).map_err(|m| refused(TABLE, m))?)
        } else if by_safety && safety > 0.0 {
            Aim::Value(1.0 / safety)
        } else if !by_safety && target > 0.0 {
            Aim::Value(target)
        } else {
            Aim::Even
        };
        let from = str_at(v, "continue_from");
        let own = GrowthSetup {
            shape,
            by_safety,
            aim,
            rounds: v["rounds"].as_u64().unwrap_or(30) as usize,
            even_within: f64_at(v, "even_within"),
            continue_from: (!from.is_empty()).then(|| self.base_dir.join(from)),
            marks,
        };
        if let Some(path) = &own.continue_from {
            read_state(path, &own).map_err(|m| refused(&at("continue_from"), m))?;
        }
        Ok(Some(own))
    }

    /// The hashes of the first mesh and of every table that the shape depends on (D9).
    fn growth_marks(&self, first: &SolidMesh) -> Map<String, Value> {
        let mut out = Map::new();
        let mut mesh = Hash::default();
        first
            .nodes()
            .iter()
            .flatten()
            .for_each(|x| mesh.add(&x.to_bits().to_le_bytes()));
        for b in first.blocks() {
            mesh.add(b.kind().name().as_bytes());
            b.connectivity()
                .iter()
                .for_each(|&n| mesh.add(&(n as u64).to_le_bytes()));
        }
        out.insert("the mesh".into(), mesh.text());
        for k in sorted_names(&self.raw) {
            if ["title", "output"].contains(&k.as_str()) {
                continue;
            }
            let mut v = self.raw[&k].clone();
            if let Some(m) = v.as_object_mut().filter(|_| k == TABLE) {
                MAY_CHANGE.iter().for_each(|k| drop(m.remove(*k)));
            }
            let mut h = Hash::default();
            h.add(v.to_string().as_bytes());
            out.insert(format!("[{k}]"), h.text());
        }
        out
    }
}

/// FNV-1a.
struct Hash(u64);

impl Default for Hash {
    fn default() -> Self {
        Hash(0xcbf2_9ce4_8422_2325)
    }
}

impl Hash {
    fn add(&mut self, bytes: &[u8]) {
        for b in bytes {
            self.0 = (self.0 ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3);
        }
    }

    fn text(&self) -> Value {
        json!(format!("{:016x}", self.0))
    }
}

/// How far a run is: the places of the nodes after `round` rounds, and a row for each shape before.
#[derive(Debug, Clone)]
struct State {
    round: usize,
    nodes: Vec<Vec3>,
    history: Vec<Value>,
}

/// The bytes of a state: a line of JSON, then the places as 64-bit values.
fn state_bytes(state: &State, own: &GrowthSetup) -> Vec<u8> {
    let head = json!({"format": STATE_FORMAT, "mark": own.marks, "round": state.round, "nodes": state.nodes.len(),
        "history": state.history});
    let mut out = head.to_string().into_bytes();
    out.push(b'\n');
    state
        .nodes
        .iter()
        .flatten()
        .for_each(|x| out.extend_from_slice(&x.to_le_bytes()));
    out
}

fn read_state(path: &Path, own: &GrowthSetup) -> Result<State, String> {
    let name = path.display();
    let bytes = std::fs::read(path).map_err(|e| format!("cannot read {name}: {e}"))?;
    let end = bytes.iter().position(|&b| b == b'\n').unwrap_or(0);
    let head: Value = serde_json::from_slice(&bytes[..end]).unwrap_or(Value::Null);
    if head["format"] != STATE_FORMAT {
        return Err(format!("{name} is not a file of the kind {STATE_FORMAT}"));
    }
    let none = Map::new();
    let marks = head["mark"].as_object().unwrap_or(&none);
    let differs = |k: &&String| marks.get(*k) != own.marks.get(*k);
    if let Some(k) = own.marks.keys().chain(marks.keys()).find(differs) {
        return Err(format!(
            "{name} belongs to another case: {k} is not the same; only growth.rounds and growth.even_within may change"
        ));
    }
    let n = own.shape.first().nodes().len();
    let numbers = &bytes[end + 1..];
    if numbers.len() != 24 * n {
        return Err(format!("{name} is cut off"));
    }
    let number = |b: &[u8]| f64::from_le_bytes(b.try_into().expect("eight bytes"));
    let nodes: Vec<Vec3> = numbers
        .chunks_exact(24)
        .map(|b| [number(&b[..8]), number(&b[8..16]), number(&b[16..])])
        .collect();
    let history = head["history"].as_array().cloned().unwrap_or_default();
    let round = head["round"].as_u64().unwrap_or(0) as usize;
    if history.len() != round || nodes.iter().flatten().any(|x| !x.is_finite()) {
        return Err(format!("{name} is damaged"));
    }
    Ok(State { round, nodes, history })
}

/// A shape that was solved.
struct Solved {
    setup: SolidSetup,
    /// The largest stress over the cases, or 1 over the smallest safety factor, at every node of the mesh.
    values: Vec<f64>,
    /// The displacement of each case, 3 for each node.
    displacements: Vec<(String, Vec<f64>)>,
    /// Entries for the report.
    entries: Map<String, Value>,
}

/// Builds the case on the first mesh with its nodes at `nodes`, and solves it (D2).
fn solve(case: &SolidCase, own: &GrowthSetup, nodes: &[Vec3]) -> Result<Solved, Vec<Diagnostic>> {
    let t = &case.text;
    let failed = |e: FemError| vec![diag(t, TABLE, e.to_string())];
    let mesh = own.shape.first().with_nodes(nodes.to_vec()).map_err(failed)?;
    let mut setup = case.build_on(mesh)?;
    let mut entries = Map::new();
    if own.by_safety {
        let run = solve_part2(setup)?;
        let field = match &run.outcome {
            Part2Outcome::Fatigue { field, .. } => field,
            Part2Outcome::FatigueStates { result, .. } => &result.field,
            _ => return Err(vec![diag(t, "fatigue", "gives no safety factor")]),
        };
        let one = |(n, p): (usize, &PointFatigue)| match p.safety_factor {
            Some(s) if s > 0.0 => Ok(1.0 / s),
            s => Err(vec![diag(
                t,
                "fatigue",
                format!("the safety factor at node {n} is {s:?}"),
            )]),
        };
        let values = field.points.iter().enumerate().map(one).collect::<Result<_, _>>()?;
        for k in ["smallest_safety_factor", "assumptions"] {
            if let Some(v) = run.report.get(k) {
                entries.insert(k.into(), v.clone());
            }
        }
        return Ok(Solved {
            setup: run.setup,
            values,
            displacements: Vec::new(),
            entries,
        });
    }
    temperature::solve_heat(&mut setup)?;
    let SolidAnalysis::Static(options) = &setup.analysis else {
        return Err(vec![diag(t, TABLE, "needs a static analysis")]);
    };
    let mut models = std::mem::take(&mut setup.growth_cases);
    let heats = |l: &&Load| matches!(l, Load::Temperature { .. });
    if let Some(heat) = setup.model.loads().iter().find(heats) {
        for (_, m) in &mut models {
            m.add_load(heat.clone()).map_err(failed)?;
        }
    }
    let named = !models.is_empty();
    if !named {
        models.push((String::new(), setup.model.clone()));
    }
    let places = Places::of(&setup.model).map_err(failed)?;
    let mut values = vec![0.0f64; nodes.len()];
    let mut displacements = Vec::new();
    let mut of_cases = Map::new();
    let mut kept = KeptFactor::default();
    for (name, model) in &models {
        let result = solve_static_kept(model, options, &mut kept)
            .map_err(|e| vec![diag(t, temperature::key_of(&setup, &e), e.to_string())])?;
        let field = IntegrationPointField::from_result(model, &result).map_err(failed)?;
        let stress = places
            .stress(model, &field, field.stress())
            .map_err(|m| vec![diag(t, TABLE, m)])?;
        let mut largest = (0.0, 0);
        for (p, s) in stress.iter().enumerate() {
            let (s, n) = (von_mises(s), places.node(p));
            values[n] = values[n].max(s);
            if s > largest.0 {
                largest = (s, n);
            }
        }
        of_cases.insert(
            name.clone(),
            json!({"von_mises_max": largest.0, "von_mises_max_node": largest.1,
                   "displacement": largest_displacement(model, result.displacement_values())}),
        );
        displacements.push((name.clone(), node_array(model, result.displacement_values())));
    }
    let (most, node) = max_by_index(values.iter().copied());
    entries.insert(
        "stress".into(),
        json!({"von_mises_max": most, "von_mises_max_node": node}),
    );
    if named {
        entries.insert("cases".into(), Value::Object(of_cases));
    }
    Ok(Solved {
        setup,
        values,
        displacements,
        entries,
    })
}

/// A time for a reader.
fn time_text(seconds: f64) -> String {
    if seconds < 90.0 {
        format!("{seconds:.0} s")
    } else if seconds < 5400.0 {
        format!("{:.0} min", seconds / 60.0)
    } else {
        format!("{:.1} h", seconds / 3600.0)
    }
}

/// The numbers of a shape for the history, and how far the places that no limit holds are from the target.
fn row(own: &GrowthSetup, nodes: &[Vec3], values: &[f64], step: &Step) -> Result<(Value, [f64; 2]), String> {
    let shape = &own.shape;
    let free = shape.free(nodes);
    let most = values
        .iter()
        .zip(&free)
        .filter(|v| *v.1)
        .fold(0.0f64, |m, v| m.max(*v.0));
    let mean = shape.mean(nodes, values);
    let target = step.target;
    let off = |with_held: bool| {
        let held = |i: usize| step.limited[i];
        let of = (0..values.len()).filter(|&i| free[i] && (with_held || !held(i)));
        of.fold(0.0f64, |m, i| m.max((values[i] / target - 1.0).abs()))
    };
    let first = shape.first().nodes();
    let moved = shape.patch.nodes().iter().map(|&n| norm(sub(nodes[n], first[n])));
    let mut v = json!({
        "uneven": off(true),
        "uneven_where_free": off(false),
        "largest_move": moved.fold(0.0, f64::max),
        "volume": shape.volume(nodes)?,
        "held_places": step.limited.iter().zip(&free).filter(|(l, f)| **l && **f).count(),
    });
    let of = |x: f64| json!(if own.by_safety { 1.0 / x } else { x });
    let names = if own.by_safety {
        ["smallest_safety", "mean_safety", "target_safety"]
    } else {
        ["largest_stress", "mean_stress", "target"]
    };
    for (name, x) in names.into_iter().zip([most, mean, target]) {
        v[name] = of(x);
    }
    Ok((v, [off(true), off(false)]))
}

/// Whether the free places came no nearer to the target in the last [`PATIENCE`] shapes, of which `now` is the newest.
fn no_better(history: &[Value], now: f64) -> bool {
    let of = |rows: &[Value]| {
        let all = rows.iter().map(|h| f64_at(h, "uneven_where_free"));
        all.fold(f64::INFINITY, f64::min)
    };
    let Some(before) = (history.len() + 1).checked_sub(PATIENCE).filter(|n| *n > 0) else {
        return false;
    };
    of(&history[before..]).min(now) > 0.99 * of(&history[..before])
}

/// How a run ended.
enum Ended {
    Even,
    Rounds,
    Limits,
    NoBetter,
    Cell(usize, Vec3),
    Stopped,
}

impl Ended {
    fn name(&self) -> &'static str {
        match self {
            Ended::Even => "even",
            Ended::Rounds => "rounds",
            Ended::Limits => "limits",
            Ended::NoBetter => "no_better",
            Ended::Cell(..) => "cell",
            Ended::Stopped => "stopped",
        }
    }
}

/// Runs the rounds, writes the state after each, and the files at the end.
pub(super) fn run(case: &SolidCase, mut setup: SolidSetup, out: &mut Output) -> Result<GrowthRun, Vec<Diagnostic>> {
    let t = case.text.as_str();
    let own = setup.growth.take().expect("the caller looked");
    let shape = &own.shape;
    let failed = |m: String| vec![diag(t, TABLE, m)];
    let mut state = match &own.continue_from {
        Some(path) => read_state(path, &own).map_err(|m| vec![diag(t, "growth.continue_from", m)])?,
        None => State {
            round: 0,
            nodes: shape.first().nodes().to_vec(),
            history: Vec::new(),
        },
    };
    // from here on a stop ends the work after a solve, with its files (D9)
    cancel::by_steps();
    let keep = out.path(STATE_FILE);
    if let Some(dir) = keep.parent() {
        std::fs::create_dir_all(dir).map_err(|e| failed(format!("{}: {e}", dir.display())))?;
    }
    let save = |state: &State| {
        write_whole_bytes(&keep, &state_bytes(state, &own)).map_err(|e| failed(format!("{}: {e}", keep.display())))
    };
    save(&state)?;
    let bytes = cost::Cost::of(&setup).map(|c| c.memory_bytes);
    let size = bytes.map_or(String::new(), |b| format!(", {:.2} GB", b as f64 / 1e9));
    let (cells, moving) = (shape.first().n_elements(), shape.patch.nodes().len());
    progress::say(
        format!(
            "growth: {cells} cells, {moving} nodes on the surface, at most {} rounds{size}",
            own.rounds.saturating_sub(state.round)
        ),
        json!({"stage": TABLE, "round": state.round, "rounds": own.rounds, "seconds_left": null, "bytes": bytes}),
    );
    drop(setup);

    let clock = Instant::now();
    let begun = state.round;
    let (solved, step, last, ended) = loop {
        let solved = solve(case, &own, &state.nodes)?;
        let values: Vec<f64> = shape.patch.nodes().iter().map(|&n| solved.values[n]).collect();
        let step = shape.step(&state.nodes, &values, own.aim).map_err(failed)?;
        let (numbers, [uneven, uneven_free]) = row(&own, &state.nodes, &values, &step).map_err(failed)?;
        // the free places are even, and those at a limit have come to rest there
        let settled = uneven_free <= own.even_within && step.largest <= own.even_within * shape.smoothing;
        let next = (shape.first().with_nodes(step.nodes.clone())).map_err(|e| failed(e.to_string()))?;
        let ended = if uneven <= own.even_within {
            Some(Ended::Even)
        } else if state.round >= own.rounds {
            Some(Ended::Rounds)
        } else if cancel::asked() {
            Some(Ended::Stopped)
        } else if settled || step.largest == 0.0 {
            Some(Ended::Limits)
        } else if no_better(&state.history, uneven_free) {
            Some(Ended::NoBetter)
        } else {
            shape.bad_cell(&next).map(|(e, at)| Ended::Cell(e, at))
        };
        if let Some(ended) = ended {
            break (solved, step, numbers, ended);
        }
        state.nodes = step.nodes;
        state.history.push(numbers.clone());
        state.round += 1;
        save(&state)?;
        let took = clock.elapsed().as_secs_f64();
        let left = took / (state.round - begun) as f64 * (own.rounds + 1 - state.round) as f64;
        let what = if own.by_safety {
            format!("smallest safety {:.4}", f64_at(&numbers, "smallest_safety"))
        } else {
            format!("largest stress {:.4e} Pa", f64_at(&numbers, "largest_stress"))
        };
        let text = format!(
            "growth: round {} of {}: {what}, {:.1} % from even, then moved by at most {:.3e} m, {}, at most about {} left",
            state.round,
            own.rounds,
            100.0 * uneven,
            step.largest,
            time_text(took),
            time_text(left)
        );
        let mut value = numbers;
        value["stage"] = json!(TABLE);
        value["round"] = json!(state.round);
        value["rounds"] = json!(own.rounds);
        value["seconds_left"] = json!(left);
        value["step"] = json!(step.largest);
        progress::say(text, value);
    };

    let measured = shape.measure(&state.nodes);
    let mut report = report(&own, &state, &solved, &last, &measured, &ended);
    let mut written = vec![keep.clone()];
    let mut outputs = Map::new();
    outputs.insert("state".into(), json!(keep.to_string_lossy()));
    if !solved.setup.vtu.is_empty() {
        let path = out.path(&solved.setup.vtu);
        let text = vtu(&own, &state, &solved, &step.ratio).map_err(|e| vec![diag(t, "output.vtu", e.to_string())])?;
        out.write(&path, &text, t, "output.vtu")?;
        outputs.insert("vtu".into(), json!(path.to_string_lossy()));
        written.push(path);
    }
    out.open()?;
    let path = out.path(MESH_FILE);
    let mesh = NativeMesh {
        solid: Some(
            shape
                .first()
                .with_nodes(state.nodes.clone())
                .map_err(|e| failed(e.to_string()))?,
        ),
        ..NativeMesh::default()
    };
    let bytes = to_bytes(&mesh).map_err(|e| failed(e.to_string()))?;
    write_whole_bytes(&path, &bytes).map_err(|e| failed(format!("{}: {e}", path.display())))?;
    outputs.insert("mesh".into(), json!(path.to_string_lossy()));
    written.push(path);
    let name = solved.setup.report.clone();
    write_report_any(&mut report, outputs, &name, out, t, &mut written)?;
    Ok(GrowthRun {
        setup: solved.setup,
        stopped: matches!(ended, Ended::Stopped),
        report,
        written,
    })
}

/// The moved mesh with the move, the stress or the safety, the displacements and, on the surface, the ratio to the target.
fn vtu(own: &GrowthSetup, state: &State, solved: &Solved, ratio: &[f64]) -> rcfd_core::Result<String> {
    let first = own.shape.first().nodes();
    let moved = state.nodes.iter().zip(first).flat_map(|(p, q)| sub(*p, *q)).collect();
    let mut names = vec!["move".to_string()];
    let mut values: Vec<Vec<f64>> = vec![moved];
    for (name, u) in &solved.displacements {
        let of = if name.is_empty() {
            String::new()
        } else {
            format!("_{name}")
        };
        names.push(format!("displacement{of}"));
        values.push(u.clone());
    }
    let (name, field) = if own.by_safety {
        ("safety_factor", solved.values.iter().map(|v| 1.0 / v).collect())
    } else {
        ("von_mises", solved.values.clone())
    };
    // only the surface has a target
    let mut all = vec![f64::NAN; first.len()];
    own.shape
        .patch
        .nodes()
        .iter()
        .zip(ratio)
        .for_each(|(&n, r)| all[n] = *r);
    let scalars = [(name, field), ("over_target", all)];
    point_arrays_scalars_vtu(&solved.setup.model, &names, &values, &scalars)
}

fn report(
    own: &GrowthSetup,
    state: &State,
    solved: &Solved,
    last: &Value,
    measured: &Measured,
    ended: &Ended,
) -> Value {
    let mesh = solved.setup.model.mesh();
    let least = |l: &Option<rcfd_mesh::reshape::Least>, limit: f64| {
        let mut v = json!({ "limit": limit });
        if let Some(l) = l {
            v["value"] = json!(l.value);
            v["node"] = json!(l.node);
            v["position"] = json!(state.nodes[l.node]);
        }
        v
    };
    let limits = own.shape.limits;
    let first = state.history.first().unwrap_or(last);
    let mut growth = json!({
        "by": if own.by_safety { "fatigue" } else { "von_mises" },
        "rounds": state.round,
        "rounds_asked": own.rounds,
        "ended": ended.name(),
        "even_within": own.even_within,
        "first": first,
        "last": last,
        "smoothing": own.shape.smoothing,
        "smallest_radius": least(&measured.radius, limits.radius),
        "smallest_wall": least(&measured.wall, limits.wall),
        "largest_move": {"limit": limits.r#move, "value": measured.r#move},
        "history": state.history,
    });
    let mut warnings = vec![NO_PROOF.to_string()];
    let uneven = 100.0 * f64_at(last, "uneven");
    let more = "raise growth.rounds and go on with growth.continue_from";
    match ended {
        Ended::Even => {}
        Ended::Rounds => warnings.push(format!(
            "The surface is not even yet: a place is {uneven:.1} % from the target after {} rounds; {more}.",
            state.round
        )),
        Ended::Limits => warnings.push(format!(
            "The limits hold the surface back: a place is {uneven:.1} % from the target."
        )),
        Ended::NoBetter => warnings.push(format!(
            "The surface came no nearer to the target in the last {PATIENCE} rounds: a place is {uneven:.1} % from it. A \
             larger growth.smoothing, about the thickness of a thin part, or a finer mesh on the surface may help."
        )),
        Ended::Cell(element, at) => {
            growth["cell"] = json!({"element": element, "position": at, "round": state.round + 1});
            warnings.push(format!(
                "Round {} would spoil cell {element} at {at:?}, so the run ended after round {} with a place {uneven:.1} % \
                 from the target. Mesh the part again in its new shape to go on, or set growth.largest_move.",
                state.round + 1,
                state.round
            ));
        }
        Ended::Stopped => warnings.push(format!(
            "The run was stopped after round {} of {}. Go on with growth.continue_from.",
            state.round, own.rounds
        )),
    }
    // under limits the places that are held can end higher than on the way
    let worst = |h: &Value| match own.by_safety {
        true => 1.0 / f64_at(h, "smallest_safety"),
        false => f64_at(h, "largest_stress"),
    };
    let least = state
        .history
        .iter()
        .enumerate()
        .min_by(|a, b| worst(a.1).total_cmp(&worst(b.1)));
    if let Some((k, h)) = least.filter(|(_, h)| worst(last) > 1.02 * worst(h)) {
        let more = 100.0 * (worst(last) / worst(h) - 1.0);
        warnings.push(format!(
            "The highest place is {more:.0} % higher than it was after round {k}: with growth.rounds = {k} the run gives \
             that shape."
        ));
    }
    let mut r = solved.entries.clone();
    r.insert("format".into(), json!(REPORT_FORMAT));
    r.insert("title".into(), json!(solved.setup.title));
    r.insert(
        "mesh".into(),
        json!({"nodes": mesh.nodes().len(), "elements": mesh.n_elements()}),
    );
    r.insert("analysis".into(), json!(TABLE));
    r.insert(TABLE.into(), growth);
    r.insert("warnings".into(), json!(warnings));
    Value::Object(r)
}
