//! F-1041 (ADR 1293): the ply stresses of a layup section in material axes, the failure indices with their reserve factors, and
//! the key `torque_free` of the centrifugal load. The stresses are `laminate::layup_response`, the criteria
//! `laminate::failure_index`; this module reads the keys and writes the report block and the cell arrays.

use super::{warn, TABLE};
use crate::solid_case::{diag, f64_at, line_of, sorted_names, str_at, strings, Diagnostic, SolidCase, SolidSetup};
use rcfd_fem::laminate::{
    failure_index, laminate, layup_response, ply_constants, Criterion, FailureIndex, PlyStrengths,
};
use rcfd_fem::{BlockProperty, SolidModel, SolidResult};
use serde_json::{json, Map, Value};
use std::collections::BTreeSet;

/// The names of the criteria, in the order of every output.
const CRITERIA: [&str; 3] = ["max_stress", "tsai_hill", "tsai_wu"];
const COMPONENTS: [&str; 3] = ["sigma_1", "sigma_2", "tau_12"];
const FACES: [&str; 2] = ["bottom", "top"];
/// The keys of `strengths`.
const STRENGTHS: [&str; 5] = ["xt", "xc", "yt", "yc", "s"];
/// The plies of a section with arrays of their own in the `.vtu` when `vtu_plies` is not given (D5).
const VTU_PLIES: usize = 16;

fn criterion(k: usize) -> Criterion {
    match k {
        0 => Criterion::MaxStress,
        1 => Criterion::TsaiHill,
        _ => Criterion::tsai_wu(),
    }
}

/// The ply results one section asks for.
#[derive(Debug, Clone)]
struct Section {
    name: String,
    set: String,
    /// The material and the strengths of each ply, bottom first.
    plies: Vec<(String, Option<PlyStrengths>)>,
    /// Which of [`CRITERIA`] are computed for a ply with strengths.
    criteria: [bool; 3],
    /// The plies with arrays of their own, from 0.
    written: BTreeSet<usize>,
    /// Whether `vtu_plies` chose them.
    chosen: bool,
}

impl Section {
    /// Whether the criterion `c` is computed for the ply `k`.
    fn has(&self, k: usize, c: usize) -> bool {
        self.criteria[c] && self.plies.get(k).is_some_and(|p| p.1.is_some())
    }
}

/// The ply results a case asks for; empty without `ply_stresses`.
#[derive(Debug, Clone, Default)]
pub(in crate::solid_case) struct PlyRequest(Vec<Section>);

impl SolidCase {
    /// The strengths of a material as numbers, `None` where the file gives none.
    fn strengths_of(&self, material: &str) -> Option<PlyStrengths> {
        let v = super::MATERIALS
            .iter()
            .find_map(|t| self.ply_strengths[*t][material].get("strengths"))?;
        let [xt, xc, yt, yc, s] = STRENGTHS.map(|k| f64_at(v, k));
        PlyStrengths::new(xt, xc, yt, yc, s).ok()
    }

    /// The problems of the keys of this module (ADR 1293 D7).
    pub(super) fn ply_result_errors(&self, out: &mut Vec<Diagnostic>) {
        let sections = self.sections();
        let of_plies: BTreeSet<&str> = sections
            .iter()
            .flat_map(|(_, v)| v["plies"].as_array().into_iter().flatten())
            .map(|p| str_at(p, "material"))
            .collect();
        for table in super::MATERIALS {
            for name in sorted_names(&self.ply_strengths[table]) {
                let path = format!("{table}.{name}.strengths");
                if !of_plies.contains(name.as_str()) {
                    let m = "does not apply: no ply of [shell_sections] names this material";
                    out.push(diag(&self.text, &path, m));
                    continue;
                }
                let v = &self.ply_strengths[table][&name]["strengths"];
                for k in STRENGTHS {
                    let x = f64_at(v, k);
                    // Tsai-Hill and Tsai-Wu divide by the square
                    let square = 1.0 / (x * x);
                    let problem = if self.raw[table][&name]["strengths"].get(k).is_none() {
                        "required: the criteria need all of xt, xc, yt, yc and s".to_string()
                    } else if !(x > 0.0 && x.is_finite()) {
                        format!("{x} Pa: a strength is positive and finite, a compressive one as its magnitude")
                    } else if !(square > 0.0 && square.is_finite()) {
                        format!("{x} Pa: out of range, the criteria square it")
                    } else {
                        continue;
                    };
                    let key = format!("{path}.{k}");
                    // an inline table has its keys on the line of `strengths`
                    let line = line_of(&self.text, &key).max(line_of(&self.text, &path));
                    out.push(Diagnostic {
                        path: key,
                        line,
                        message: problem,
                    });
                }
            }
        }
        for (name, v) in &sections {
            let given = |k: &str| self.given(&format!("{TABLE}.{name}.{k}"));
            let mut refuse = |k: &str, m: String| out.push(diag(&self.text, &format!("{TABLE}.{name}.{k}"), m));
            let plies = v["plies"].as_array().map_or(&[][..], Vec::as_slice);
            let on = v["ply_stresses"] == true;
            if on && !given("plies") {
                refuse("ply_stresses", "applies to a layup: this section has no plies".into());
                continue;
            }
            if !on {
                for k in ["criteria", "vtu_plies"].into_iter().filter(|k| given(k)) {
                    refuse(k, "applies with ply_stresses = true".into());
                }
                continue;
            }
            if given("criteria") {
                let names = strings(v, "criteria");
                let unknown = names.iter().find(|n| !CRITERIA.contains(&n.as_str()));
                let twice = names.iter().enumerate().find(|(i, n)| names[..*i].contains(n));
                let bare = plies.iter().position(|p| {
                    let m = str_at(p, "material");
                    super::MATERIALS.iter().all(|t| self.ply_strengths[*t].get(m).is_none())
                });
                if names.is_empty() {
                    refuse("criteria", format!("at least one of {}", CRITERIA.join(", ")));
                } else if let Some(n) = unknown {
                    refuse(
                        "criteria",
                        format!("'{n}' is no criterion (criteria: {})", CRITERIA.join(", ")),
                    );
                } else if let Some((_, n)) = twice {
                    refuse("criteria", format!("'{n}' is named twice"));
                } else if let Some(k) = bare {
                    let m = str_at(&plies[k], "material");
                    refuse(
                        "criteria",
                        format!("ply {} from the bottom: its material '{m}' has no strengths", k + 1),
                    );
                }
            }
            let written = numbers(v);
            let outside = written.iter().find(|&&k| k < 1 || k > plies.len() as i64);
            let twice = written.iter().enumerate().find(|(i, k)| written[..*i].contains(k));
            if let Some(k) = outside {
                refuse(
                    "vtu_plies",
                    format!("{k} is no ply: the plies are 1 (the bottom) to {}", plies.len()),
                );
            } else if let Some((_, k)) = twice {
                refuse("vtu_plies", format!("ply {k} is named twice"));
            }
        }
        self.torque_free_errors(&sections, out);
    }

    fn torque_free_errors(&self, sections: &[(String, &Value)], out: &mut Vec<Diagnostic>) {
        let loads = &self.raw["loads"];
        let on = |n: &String| loads[n]["torque_free"] == true;
        let (spins, others): (Vec<String>, Vec<String>) = sorted_names(loads)
            .into_iter()
            .partition(|n| str_at(&loads[n], "kind") == "centrifugal");
        let path = |n: &String| format!("loads.{n}.torque_free");
        for n in others.iter().filter(|n| loads[*n].get("torque_free").is_some()) {
            let m = format!("does not apply to kind = {}", str_at(&loads[n], "kind"));
            out.push(diag(&self.text, &path(n), m));
        }
        let Some(first) = spins.iter().find(|n| on(n)) else {
            return;
        };
        if sections
            .iter()
            .all(|(_, v)| v["plies"].as_array().is_none_or(Vec::is_empty))
        {
            let m = "applies to a layup of [shell_sections]: the file has none";
            out.push(diag(&self.text, &path(first), m));
        } else if let Some(other) = spins.iter().find(|n| !on(n)) {
            let m = format!("is one choice for the model: set it on the centrifugal load '{other}' too");
            out.push(diag(&self.text, &path(first), m));
        }
    }

    /// Whether the centrifugal loads take the term of the first mass moment (D6).
    pub(in crate::solid_case) fn torque_free(&self) -> bool {
        let loads = self.raw["loads"].as_object();
        loads.is_some_and(|t| t.values().any(|v| v["torque_free"] == true))
    }

    /// The ply results the sections ask for (D1).
    pub(in crate::solid_case) fn ply_request(&self) -> PlyRequest {
        let mut out = Vec::new();
        for (name, v) in self.sections() {
            if v["ply_stresses"] != true {
                continue;
            }
            let plies: Vec<(String, Option<PlyStrengths>)> = v["plies"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|p| str_at(p, "material").to_string())
                .map(|m| (m.clone(), self.strengths_of(&m)))
                .collect();
            let named = strings(v, "criteria");
            let chosen = self.given(&format!("{TABLE}.{name}.vtu_plies"));
            let written = if chosen {
                numbers(v).into_iter().map(|k| k as usize - 1).collect()
            } else {
                (0..plies.len().min(VTU_PLIES)).collect()
            };
            out.push(Section {
                set: str_at(v, "element_set").to_string(),
                criteria: CRITERIA.map(|c| named.is_empty() || named.iter().any(|n| n == c)),
                name,
                plies,
                written,
                chosen,
            });
        }
        PlyRequest(out)
    }
}

/// `vtu_plies` as given, from 1.
fn numbers(v: &Value) -> Vec<i64> {
    let list = v["vtu_plies"].as_array().into_iter().flatten();
    list.filter_map(Value::as_i64).collect()
}

/// The values at one face of one ply of one element.
struct Point {
    section: usize,
    element: usize,
    ply: usize,
    face: usize,
    stress: [f64; 3],
    failure: [Option<FailureIndex>; 3],
}

/// Calls `f` at every face of every ply of the elements of the sections, in ascending order of element, ply and face.
fn for_each(
    model: &SolidModel,
    result: &SolidResult,
    request: &PlyRequest,
    mut f: impl FnMut(&Point),
) -> rcfd_fem::Result<()> {
    let mesh = model.mesh();
    let mut owner = vec![None; mesh.n_elements()];
    let mut constants = Vec::with_capacity(request.0.len());
    for (i, s) in request.0.iter().enumerate() {
        let elements = mesh.element_set(&s.set).unwrap_or_default();
        elements.iter().for_each(|&e| owner[e] = Some(i));
        let of_plies = match elements.first().map(|&e| mesh.blocks()[mesh.block_of(e)].property()) {
            Some(Some(BlockProperty::Layup { plies, .. })) => plies
                .iter()
                .enumerate()
                .map(|(k, p)| ply_constants(p, k))
                .collect::<rcfd_fem::Result<Vec<_>>>()?,
            _ => Vec::new(),
        };
        constants.push(of_plies);
    }
    for r in layup_response(model, result.displacement_values())? {
        let Some(i) = owner[r.element] else {
            continue;
        };
        let s = &request.0[i];
        for p in &r.plies {
            for face in 0..2 {
                let mut failure = [None; 3];
                if let Some(strengths) = &s.plies[p.ply].1 {
                    for c in (0..3).filter(|&c| s.criteria[c]) {
                        let of_ply = &constants[i][p.ply];
                        failure[c] = Some(failure_index(
                            criterion(c),
                            strengths,
                            of_ply,
                            p.stress[face],
                            p.strain[face],
                        ));
                    }
                }
                f(&Point {
                    section: i,
                    element: r.element,
                    ply: p.ply,
                    face,
                    stress: p.stress[face],
                    failure,
                });
            }
        }
    }
    Ok(())
}

/// A value and where it is.
#[derive(Clone, Copy)]
struct At {
    value: f64,
    section: usize,
    element: usize,
    ply: usize,
    face: usize,
}

/// The extremes of a set of points: per component the smallest and the largest stress, per criterion the smallest reserve
/// factor and the largest index; the first of equal values, `None` without a finite one.
#[derive(Clone, Copy, Default)]
struct Extremes {
    stress: [[Option<At>; 2]; 3],
    failure: [[Option<At>; 2]; 3],
}

fn smaller(best: &mut Option<At>, at: At) {
    if at.value.is_finite() && best.is_none_or(|b| at.value < b.value) {
        *best = Some(at);
    }
}

fn larger(best: &mut Option<At>, at: At) {
    if at.value.is_finite() && best.is_none_or(|b| at.value > b.value) {
        *best = Some(at);
    }
}

impl Extremes {
    fn take(&mut self, p: &Point) {
        let at = |value: f64| At {
            value,
            section: p.section,
            element: p.element,
            ply: p.ply,
            face: p.face,
        };
        for (e, &s) in self.stress.iter_mut().zip(&p.stress) {
            smaller(&mut e[0], at(s));
            larger(&mut e[1], at(s));
        }
        for (e, f) in self.failure.iter_mut().zip(&p.failure) {
            if let Some(f) = f {
                smaller(&mut e[0], at(f.reserve));
                larger(&mut e[1], at(f.index));
            }
        }
    }

    /// The JSON of the extremes; `has` says which criteria were computed.
    fn json(&self, request: &PlyRequest, has: impl Fn(usize) -> bool) -> Map<String, Value> {
        let place = |a: &Option<At>| match a {
            None => Value::Null,
            Some(a) => json!({"value": a.value, "element": a.element, "ply": a.ply + 1, "face": FACES[a.face],
                              "section": request.0[a.section].name, "element_set": request.0[a.section].set}),
        };
        let mut stress = Map::new();
        for (name, e) in COMPONENTS.iter().zip(&self.stress) {
            stress.insert(name.to_string(), json!({"min": place(&e[0]), "max": place(&e[1])}));
        }
        let mut failure = Map::new();
        for c in (0..3).filter(|&c| has(c)) {
            let e = &self.failure[c];
            failure.insert(
                CRITERIA[c].into(),
                json!({"reserve_factor_min": place(&e[0]), "index_max": place(&e[1])}),
            );
        }
        let mut out = Map::new();
        out.insert("stress".into(), Value::Object(stress));
        if !failure.is_empty() {
            out.insert("failure".into(), Value::Object(failure));
        }
        out
    }
}

/// `ply_results` of a static report (D4); `None` when no section asks for it.
pub(in crate::solid_case) fn report(setup: &SolidSetup, result: &SolidResult) -> Result<Option<Value>, String> {
    let request = &setup.ply_request;
    if request.0.is_empty() {
        return Ok(None);
    }
    let mut all = Extremes::default();
    let mut by_ply: Vec<Vec<Extremes>> = request
        .0
        .iter()
        .map(|s| vec![Extremes::default(); s.plies.len()])
        .collect();
    for_each(&setup.model, result, request, |p| {
        all.take(p);
        by_ply[p.section][p.ply].take(p);
    })
    .map_err(|e| e.to_string())?;
    let any = |c: usize| request.0.iter().any(|s| (0..s.plies.len()).any(|k| s.has(k, c)));
    let mut out = all.json(request, any);
    if any(2) {
        if let Criterion::TsaiWu { f12_star, .. } = criterion(2) {
            out.insert("tsai_wu_f12_star".into(), json!(f12_star));
        }
    }
    let mut sections = Map::new();
    for (s, extremes) in request.0.iter().zip(&by_ply) {
        let plies: Vec<Value> = extremes
            .iter()
            .enumerate()
            .map(|(k, e)| {
                let mut v = e.json(request, |c| s.has(k, c));
                v.insert("ply".into(), json!(k + 1));
                v.insert("material".into(), json!(s.plies[k].0));
                Value::Object(v)
            })
            .collect();
        sections.insert(s.name.clone(), json!({"element_set": s.set, "plies": plies}));
    }
    out.insert("sections".into(), Value::Object(sections));
    Ok(Some(Value::Object(out)))
}

/// A cell array: name, components, values.
pub(super) type CellArray = (String, usize, Vec<f64>);

/// The cell arrays of the ply results (D5), NaN on a cell without the ply and for a reserve factor of a zero stress.
pub(super) fn cell_arrays(setup: &SolidSetup, result: &SolidResult) -> rcfd_fem::Result<Vec<CellArray>> {
    let request = &setup.ply_request;
    if request.0.is_empty() {
        return Ok(Vec::new());
    }
    let n = setup.model.mesh().n_elements();
    let mut out: Vec<CellArray> = Vec::new();
    let mut add = |name: String, components: usize| {
        out.push((name, components, vec![f64::NAN; components * n]));
        out.len() - 1
    };
    let any = |k: usize, c: usize| request.0.iter().any(|s| s.has(k, c));
    let most = request.0.iter().map(|s| s.plies.len()).max().unwrap_or(0);
    // the envelope over all plies: the smallest reserve factor and its ply
    let envelope = [0, 1, 2].map(|c| {
        (0..most).any(|k| any(k, c)).then(|| {
            let reserve = add(format!("{}_reserve_min", CRITERIA[c]), 1);
            (reserve, add(format!("{}_critical_ply", CRITERIA[c]), 1))
        })
    });
    let written: BTreeSet<usize> = request.0.iter().flat_map(|s| s.written.iter().copied()).collect();
    let mut of_ply = vec![None; most];
    for &k in &written {
        let name = |what: &str| format!("ply_{}_{what}", k + 1);
        let stress = FACES.map(|f| add(name(&format!("stress_{f}")), 3));
        let failure = [0, 1, 2].map(|c| {
            let has = request.0.iter().any(|s| s.written.contains(&k) && s.has(k, c));
            has.then(|| ["index", "reserve"].map(|what| add(name(&format!("{}_{what}", CRITERIA[c])), 2)))
        });
        of_ply[k] = Some((stress, failure));
    }
    for_each(&setup.model, result, request, |p| {
        for (slot, f) in envelope.iter().zip(&p.failure) {
            if let (Some((reserve, ply)), Some(f)) = (slot, f) {
                let best = out[*reserve].2[p.element];
                if f.reserve.is_finite() && (best.is_nan() || f.reserve < best) {
                    out[*reserve].2[p.element] = f.reserve;
                    out[*ply].2[p.element] = (p.ply + 1) as f64;
                }
            }
        }
        let Some((stress, failure)) = &of_ply[p.ply] else {
            return;
        };
        if !request.0[p.section].written.contains(&p.ply) {
            return;
        }
        out[stress[p.face]].2[3 * p.element..3 * p.element + 3].copy_from_slice(&p.stress);
        for (slots, f) in failure.iter().zip(&p.failure) {
            if let (Some([index, reserve]), Some(f)) = (slots, f) {
                out[*index].2[2 * p.element + p.face] = f.index;
                if f.reserve.is_finite() {
                    out[*reserve].2[2 * p.element + p.face] = f.reserve;
                }
            }
        }
    })?;
    Ok(out)
}

/// What the reports of every analysis say of the keys: `layup_torque_free` and the warnings of D8.
pub(super) fn add_to_report(r: &mut Map<String, Value>, setup: &SolidSetup) {
    if setup.model.layup_first_moment_force() {
        r.insert("layup_torque_free".into(), json!(true));
        let moment = setup.model.mesh().blocks().iter().any(|b| match b.property() {
            Some(BlockProperty::Layup { plies, .. }) => {
                laminate(plies).is_ok_and(|l| l.mass[1].abs() > 1e-12 * l.mass[0] * l.thickness)
            }
            _ => false,
        });
        if !moment {
            let m =
                "loads.<name>.torque_free has no effect: no layup has a first mass moment (its plies are symmetric)";
            warn(r, m.into());
        }
    }
    let is_static =
        setup.intermediate.is_none() && matches!(setup.analysis, crate::solid_case::SolidAnalysis::Static(_));
    for s in &setup.ply_request.0 {
        let key = format!("{TABLE}.{}", s.name);
        if !is_static {
            let m = "has no effect: ply stresses are written for a static analysis only";
            warn(r, format!("{key}.ply_stresses {m}"));
            continue;
        }
        let left_out = s.plies.len() - s.written.len();
        if left_out > 0 && !s.chosen && !setup.vtu.is_empty() {
            let m = format!(
                "{key}: the .vtu has the plies 1 to {VTU_PLIES} of {}, {left_out} are left out; vtu_plies chooses the \
                 plies, and the report and the smallest reserve factors are over all of them",
                s.plies.len()
            );
            warn(r, m);
        }
    }
}
