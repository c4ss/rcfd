//! F-1615 (ADR 1698): friction in the contacts of the solid case file, `[contacts.<name>] friction`, and the path of the
//! loading it depends on, `[contact_solver] stages`. The keys are in the schema of [`super::bodies`], which calls this
//! module; the solve is that of [`rcfd_fem::contact::friction`].

use super::*;
use rcfd_fem::contact::friction::{part_of, solve_stages, ContactState, FrictionNode, Stage};
use rcfd_fem::contact::{ContactNode, ContactOptions, ContactPair, ContactResult, ContactSet};
use rcfd_fem::half_section::HalfSection;
use rcfd_fem::loads::NodalForceAt;
use rcfd_io::vtk::FeArray;

/// The name of the load of `[temperature]` in `stages`.
const TEMPERATURE: &str = "temperature";

/// The stages of a loading by names.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Stages {
    /// The loads at the end of each stage; `None` for one stage with all.
    named: Option<Vec<Vec<String>>>,
    /// The names of the loads of the model, in its order; that of a temperature is the last.
    loads: Vec<String>,
    /// The constraints with a value: name, node set and components.
    moved: Vec<(String, String, Vec<usize>)>,
}

/// The friction at the nodes at the end of the path.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct FrictionFields {
    traction: Vec<f64>,
    slip: Vec<f64>,
    sliding: Vec<f64>,
}

impl FrictionFields {
    /// The point arrays.
    pub(super) fn arrays(&self) -> Vec<FeArray<'_>> {
        vec![
            FeArray {
                name: "contact_traction",
                components: 3,
                values: &self.traction,
            },
            FeArray {
                name: "contact_slip",
                components: 3,
                values: &self.slip,
            },
            FeArray {
                name: "contact_sliding",
                components: 1,
                values: &self.sliding,
            },
        ]
    }
}

/// The stages of the key; `None` where it is absent.
fn named_stages(solver: &Value) -> Vec<Vec<String>> {
    let names = |s: &Value| {
        let list = s.as_array().into_iter().flatten();
        list.filter_map(|n| n.as_str().map(str::to_string)).collect()
    };
    solver["stages"].as_array().into_iter().flatten().map(names).collect()
}

impl SolidCase {
    /// The names a stage may hold: the loads, the constraints with a value, and the temperature.
    fn stage_names(&self) -> (Vec<String>, Vec<String>) {
        let d = self.data();
        let mut loads = sorted_names(&d["loads"]);
        if self.temperature.is_some() {
            loads.push(TEMPERATURE.to_string());
        }
        let mut moved = sorted_names(&d["constraints"]);
        moved.retain(|n| f64_at(&d["constraints"][n], "value") != 0.0);
        (loads, moved)
    }

    /// The refusals of `[contact_solver] stages`.
    pub(super) fn stage_errors(&self, solver: &Value) -> Vec<Diagnostic> {
        const KEY: &str = "contact_solver.stages";
        if !self.given(KEY) {
            return Vec::new();
        }
        let refuse = |m: String| diag(&self.text, KEY, m);
        let stages = named_stages(solver);
        if stages.is_empty() {
            return vec![refuse(
                "required: at least one stage; leave the key out for one with all loads".into(),
            )];
        }
        let (loads, moved) = self.stage_names();
        // ADR 1794 A2
        let cut = (self.yielding.is_some() && self.cut_out.is_some()).then(|| cut_out::TABLE.to_string());
        let known: Vec<&String> = loads.iter().chain(&moved).chain(&cut).collect();
        let mut out = Vec::new();
        for (i, name) in known.iter().enumerate() {
            if known[..i].contains(name) {
                out.push(refuse(format!("'{name}' names two loads: rename one of them")));
            } else if !stages.iter().any(|s| s.contains(name)) {
                out.push(refuse(format!("'{name}' is in no stage, so it would never act")));
            }
        }
        for (i, stage) in stages.iter().enumerate() {
            for (j, name) in stage.iter().enumerate() {
                if stage[..j].contains(name) {
                    out.push(refuse(format!("stage {}: '{name}' is there twice", i + 1)));
                } else if !known.contains(&name) {
                    let known: Vec<&str> = known.iter().map(|n| n.as_str()).collect();
                    out.push(refuse(format!(
                        "stage {}: '{name}' is no load and no constraint with a value (there are: {})",
                        i + 1,
                        known.join(", ")
                    )));
                }
            }
        }
        out
    }

    /// The stages of a case that needs its path: one with friction or with the key. `None` for any other, which keeps the
    /// solve it had.
    pub(super) fn stages(&self, solver: &Value, contacts: &[(String, ContactPair)]) -> Option<Stages> {
        let given = self.given("contact_solver.stages");
        if !given && contacts.iter().all(|(_, p)| p.friction == 0.0) {
            return None;
        }
        let d = self.data();
        let (loads, moved) = self.stage_names();
        let of = |name: String| {
            let v = &d["constraints"][&name];
            let component = |c: &String| ["x", "y", "z"].iter().position(|k| k == c);
            let components = strings(v, "components").iter().filter_map(component).collect();
            (name, str_at(v, "set").to_string(), components)
        };
        Some(Stages {
            named: given.then(|| named_stages(solver)),
            loads,
            moved: moved.into_iter().map(of).collect(),
        })
    }
}

/// Goes through the stages that end with the loads of `models`, from `start` or from the bodies without load.
pub(super) fn solve(
    models: &[SolidModel],
    pairs: &[ContactPair],
    options: &ContactOptions,
    start: Option<&ContactState>,
) -> rcfd_fem::Result<ContactResult> {
    let stages: Vec<Stage> = models.iter().map(|m| Stage::new(m, options.steps)).collect();
    solve_stages(&stages, pairs, options, start)
}

/// The stage of the tightening: `model` under the forces `pull` on its sections.
pub(super) fn tighten(
    model: &SolidModel,
    pull: &[NodalForceAt],
    pairs: &[ContactPair],
    options: &ContactOptions,
) -> rcfd_fem::Result<ContactResult> {
    let stage = Stage::new(model, options.steps).forces(pull.to_vec());
    solve_stages(&[stage], pairs, options, None)
}

/// The end of the tightening as the start of the loads: the locked sections bear what the pull bore, and no other load
/// acts yet.
pub(super) fn released(tightened: &ContactResult) -> ContactState {
    let mut end = tightened.end.clone();
    end.load.fill(0.0);
    end
}

/// What friction does in one contact at the end of a stage.
struct Told {
    normal: f64,
    force: [f64; 3],
    limit: f64,
    closed: f64,
    slid: f64,
    slip: (f64, Option<usize>),
    dissipated: f64,
    skipped: usize,
}

impl Told {
    fn json(&self) -> Value {
        let share = |a: f64, b: f64| (b > 0.0).then(|| a / b);
        let size = self.force.iter().map(|f| f * f).sum::<f64>().sqrt();
        json!({
            "friction_force": self.force,
            "friction_share": share(size, self.limit),
            "sliding_share": share(self.slid, self.closed),
            "largest_slip": self.slip.0,
            "largest_slip_node": self.slip.1,
            "dissipated": self.dissipated,
            "closed_without_friction": self.skipped,
        })
    }
}

/// The friction nodes of pair `k` with their states and their place among all of them.
fn of_pair<'a>(
    nodes: &'a [ContactNode],
    friction: &'a [FrictionNode],
    k: usize,
) -> impl Iterator<Item = (usize, &'a FrictionNode, &'a ContactNode)> {
    let own = friction.iter().enumerate().filter(move |(_, f)| f.pair == k);
    own.zip(nodes.iter().filter(move |n| n.pair == k))
        .map(|((i, f), n)| (i, f, n))
}

impl Stages {
    /// The way to a state of `[fatigue.states]` with these loads, for the report (ADR 1737).
    pub(super) fn of_state(&self, loads: &[String]) -> Stages {
        Stages {
            named: Some(vec![loads.to_vec()]),
            ..self.clone()
        }
    }

    /// The names of the loads of each stage, where the case gives them.
    pub(super) fn named(&self) -> Option<&[Vec<String>]> {
        self.named.as_deref()
    }

    /// The number of the stages.
    pub(super) fn count(&self) -> usize {
        self.named.as_ref().map_or(1, Vec::len)
    }

    /// The stages with the places `path`, in that order (ADR 1794 D8).
    pub(super) fn along(&self, path: &[usize]) -> Stages {
        Stages {
            named: self
                .named
                .as_ref()
                .map(|n| path.iter().map(|&i| n[i].clone()).collect()),
            ..self.clone()
        }
    }

    /// The model at the end of each stage.
    pub(super) fn models(&self, model: &SolidModel) -> Vec<SolidModel> {
        let Some(named) = &self.named else {
            return vec![model.clone()];
        };
        let of = |stage: &Vec<String>| {
            let load = |i: usize| self.loads.get(i).is_none_or(|n| stage.contains(n));
            let value = |set: &str, component: usize| {
                let mut own = self.moved.iter().filter(|(_, s, c)| s == set && c.contains(&component));
                own.all(|(name, _, _)| stage.contains(name))
            };
            part_of(model, load, value)
        };
        named.iter().map(of).collect()
    }

    /// Adds to each contact with friction what it does at the end of the path and, under `stages`, at the end of each
    /// stage; gives the nodal arrays. `earlier` is the tightening before the first stage. `None` without friction.
    pub(super) fn fields(
        &self,
        (set, half): (&ContactSet, Option<&HalfSection>),
        bodies: &BodiesSetup,
        solved: &ContactResult,
        earlier: Option<&ContactResult>,
        contacts: &mut Map<String, Value>,
    ) -> rcfd_fem::Result<Option<FrictionFields>> {
        let Some(last) = solved.steps.last().filter(|s| !s.friction.is_empty()) else {
            return Ok(None);
        };
        // the slip and the work of the solve in service go on from those of the tightening
        let before: Vec<([f64; 3], f64)> = match earlier.and_then(|e| e.steps.last()) {
            Some(s) => s.friction.iter().map(|f| (f.slip, f.dissipated)).collect(),
            None => vec![([0.0; 3], 0.0); last.friction.len()],
        };
        let nothing = vec![([0.0; 3], 0.0); before.len()];
        // ADR 1843 D8: forces of the full turn, and places among the nodes of the section
        let whole = half.map_or(1.0, |h| h.factor());
        let in_section = |node: usize| half.is_none_or(|h| node < h.nodes());
        let mut path = Vec::new();
        for (r, base) in earlier.map(|e| (e, &nothing)).into_iter().chain([(solved, &before)]) {
            let stages = r.steps.last().map_or(0, |s| s.stage);
            for stage in 1..=stages {
                let name = match (&self.named, earlier.is_some_and(|e| std::ptr::eq(e, r))) {
                    (_, true) => json!("tightening"),
                    (Some(named), false) => json!(named[stage - 1]),
                    (None, false) => json!(self.all()),
                };
                path.push((name, r.steps.iter().filter(move |s| s.stage == stage), base));
            }
        }
        let slip_of = |f: &FrictionNode, base: &[f64; 3]| -> [f64; 3] { std::array::from_fn(|c| f.slip[c] + base[c]) };
        for (k, (name, _)) in bodies
            .contacts
            .iter()
            .enumerate()
            .filter(|(_, (_, p))| p.friction > 0.0)
        {
            let mut skipped = 0;
            let mut told = Vec::new();
            for (loads, steps, base) in &path {
                let mut t = None;
                for step in steps.clone() {
                    let nodes = || of_pair(&step.nodes, &step.friction, k);
                    skipped += nodes().filter(|(_, f, n)| f.skipped && in_section(n.node)).count();
                    let area = |only: bool| -> f64 {
                        let own = nodes().filter(|(_, f, n)| n.force > 0.0 && (f.sliding || !only));
                        own.map(|(_, _, n)| n.area).sum()
                    };
                    let size = |(i, f, _): (usize, &FrictionNode, &ContactNode)| {
                        slip_of(f, &base[i].0).iter().map(|c| c * c).sum::<f64>().sqrt()
                    };
                    let (largest, at) =
                        max_by_index(nodes().map(|p| if in_section(p.1.node) { size(p) } else { f64::NAN }));
                    let force: [f64; 3] = std::array::from_fn(|c| nodes().map(|(_, f, _)| f.force[c]).sum());
                    t = Some(Told {
                        normal: whole * nodes().map(|(_, _, n)| n.force).sum::<f64>(),
                        force: half.map_or(force, |h| h.whole_force(force)),
                        limit: whole * nodes().map(|(_, f, _)| f.limit).sum::<f64>(),
                        closed: area(false),
                        slid: area(true),
                        slip: (
                            if at.is_some() { largest } else { 0.0 },
                            at.and_then(|i| nodes().nth(i)).map(|(_, f, _)| f.node),
                        ),
                        dissipated: whole * nodes().map(|(i, f, _)| f.dissipated + base[i].1).sum::<f64>(),
                        skipped,
                    });
                }
                if let Some(t) = t {
                    let mut said = t.json();
                    said["loads"] = loads.clone();
                    said["normal_force"] = json!(t.normal);
                    told.push((t, said));
                }
            }
            if let (Some((end, _)), Some(entry)) = (told.last(), contacts.get_mut(name).and_then(Value::as_object_mut))
            {
                entry.extend(end.json().as_object().cloned().unwrap_or_default());
                entry.insert("stages".into(), told.iter().map(|(_, s)| s.clone()).collect());
            }
        }

        let n = set.n_nodes();
        let mut out = FrictionFields {
            traction: vec![0.0; 3 * n],
            slip: vec![0.0; 3 * n],
            sliding: vec![0.0; n],
        };
        // The traction by the rule of the pressure, one component after the other.
        let mut rows: Vec<ContactNode> = solved.nodes.clone();
        let mut force = vec![[0.0; 3]; rows.len()];
        let mut place = vec![None; rows.len()];
        for k in 0..bodies.contacts.len() {
            let own = (0..rows.len()).filter(|&r| rows[r].pair == k);
            for (r, (i, f, _)) in own.zip(of_pair(&last.nodes, &last.friction, k)) {
                (force[r], place[r]) = (f.force, Some(i));
            }
        }
        // a node on the first surfaces of two contacts keeps the state of one that is closed
        let mut closed = vec![false; n];
        let mut keep = vec![false; rows.len()];
        for (r, node) in solved.nodes.iter().enumerate() {
            if place[r].is_some() && !closed[node.node] {
                keep[r] = true;
                closed[node.node] = node.force > 0.0;
            }
        }
        for c in 0..3 {
            for (row, f) in rows.iter_mut().zip(&force) {
                (row.force, row.pressure) = (f[c], f[c] / row.area);
            }
            let values = set.nodal_pressures(&rows)?;
            for (r, row) in rows.iter().enumerate().filter(|(r, _)| keep[*r]) {
                out.traction[3 * row.node + c] = values[r];
            }
        }
        for (r, row) in rows.iter().enumerate().filter(|(r, _)| keep[*r]) {
            if let Some(i) = place[r] {
                let f = &last.friction[i];
                out.slip[3 * row.node..3 * row.node + 3].copy_from_slice(&slip_of(f, &before[i].0));
                out.sliding[row.node] = f64::from(f.sliding && solved.nodes[r].force > 0.0);
            }
        }
        Ok(Some(out))
    }

    /// The names of all loads.
    fn all(&self) -> Vec<&String> {
        self.loads.iter().chain(self.moved.iter().map(|m| &m.0)).collect()
    }
}
