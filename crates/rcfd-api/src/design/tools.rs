//! `design.*` service methods (ADR 0067): study definition, variants, operating maps, evaluation, recording, comparison and
//! proposal of candidates. The state of a study lives in its directory: `study.json` (definition) and `evaluations.jsonl`
//! (the store of [`super::store`]); every method is a function of the arguments and those files, so the methods are
//! stateless and survive a restart of the server.
//!
//! All paths go through [`Service::sandbox_path`]; names are restricted to `[A-Za-z0-9_.-]` without a leading dot.
//!
//! [`call_with`] is [`call`] with another evaluator for `design.run_study` and `design.evaluate`, chosen per study by an
//! [`EvaluatorSource`] (ADR 0189 S2), and for `design.run_map`, chosen per map ([`EvaluatorSource::map_evaluator`], ADR 0200
//! S8): the project workspace evaluates on the project's runner that way. Everything else of those methods (loading the
//! study, the allowance, the store and its signature, the map's table and cache, the result) is the same code.
//!
//! A study may have a build parameter (`recipe:<mesh>.<param>`, F-1292, ADR 1371): its candidates' meshes are built by
//! [`EvaluatorSource::meshes`], so only [`call_with`] with a source that has a builder evaluates it.

use super::case_eval::{CaseEvaluator, FilingMapEvaluator, RunLimits, WarmStart};
use super::case_rules::{add_points, CaseRules};
use super::cmaes;
use super::ledger;
use super::meshes::{self, CandidateMeshes};
use super::nsga2::Crossover;
use super::opmap::{self, Axis, MapOptions, MapPoint, OnFailure, PointEvaluator, PointResult};
use super::optim::{Coefficients, InitialSimplex, Stop};
use super::shape;
use super::store::{CondResult, Store};
use super::study::{
    Cmp, Condition, ConstraintDef, Doe, Evaluator, Method, ObjectiveDef, ParamDef, Proposal, Robust, Sense, Study,
    StudyDef, Target,
};
use super::tool_ledger::ToolLedger;
use crate::case::Case;
use crate::service::{code, Rpc, RpcError, Service};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// `format` member of `study.json`.
pub const STUDY_FORMAT: &str = "rcfd-design-study";

pub(super) fn bad(msg: impl Into<String>) -> RpcError {
    RpcError::params(msg)
}

fn limit(msg: impl Into<String>) -> RpcError {
    RpcError::new(code::LIMIT, msg)
}

/// Whether `s` is an allowed name: `[A-Za-z0-9_.-]`, at least one character, no leading dot.
pub fn name_ok(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && !s.starts_with('.')
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'))
}

fn check_name(what: &str, s: &str) -> Rpc<()> {
    if name_ok(s) {
        Ok(())
    } else {
        Err(bad(format!(
            "{what} '{s}': names use letters, digits, '_', '.' and '-' (at most 64) and do not start with a dot"
        )))
    }
}

fn hash_text(text: &str) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in text.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{h:016x}")
}

fn f64_of(v: &Value, what: &str) -> Rpc<f64> {
    match v.as_f64() {
        Some(x) if x.is_finite() => Ok(x),
        _ => Err(bad(format!("{what}: expected a finite number"))),
    }
}

fn str_arg<'a>(p: &'a Value, key: &str) -> Rpc<&'a str> {
    p.get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| bad(format!("missing string parameter '{key}'")))
}

fn opt_str<'a>(p: &'a Value, key: &str) -> Rpc<Option<&'a str>> {
    match p.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) => Ok(Some(s)),
        Some(_) => Err(bad(format!("parameter '{key}' must be a string"))),
    }
}

fn opt_usize(p: &Value, key: &str) -> Rpc<Option<usize>> {
    match p.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => v
            .as_u64()
            .map(|x| Some(x as usize))
            .ok_or_else(|| bad(format!("parameter '{key}' must be a non-negative integer"))),
    }
}

fn opt_bool(p: &Value, key: &str, default: bool) -> Rpc<bool> {
    match p.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(v) => v
            .as_bool()
            .ok_or_else(|| bad(format!("parameter '{key}' must be true or false"))),
    }
}

fn write_text(path: &Path, text: &str) -> Rpc<()> {
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d)
            .map_err(|e| RpcError::new(code::INTERNAL, format!("cannot create {}: {e}", d.display())))?;
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, text)
        .and_then(|()| std::fs::rename(&tmp, path))
        .map_err(|e| RpcError::new(code::INTERNAL, format!("cannot write {}: {e}", path.display())))
}

fn load_case(svc: &Service, path: &Path) -> Rpc<Case> {
    let case = Case::load_with(path, svc.config().root.as_deref()).map_err(|d| {
        bad(format!(
            "base case {}: {}",
            path.display(),
            d.iter().map(ToString::to_string).collect::<Vec<_>>().join("; ")
        ))
    })?;
    Ok(case)
}

// ---------------------------------------------------------------- study definition

/// Settings of a study beyond [`StudyDef`].
#[derive(Debug, Clone)]
pub struct StudyMeta {
    /// Base case file.
    pub base_path: PathBuf,
    /// Fingerprint of the base case when the study was created.
    pub base_fingerprint: String,
    /// Sampler or optimiser.
    pub method: Method,
    /// Chain the conditions of a candidate.
    pub chain: bool,
    /// Step cap of one case run.
    pub max_steps: Option<usize>,
}

fn parse_robust(o: &Value, at: &str) -> Rpc<Robust> {
    let kind = o.get("robust").and_then(Value::as_str).unwrap_or("mean");
    Ok(match kind {
        "mean" => Robust::Mean,
        "worst" => Robust::Worst,
        "mean_plus_k_sigma" => Robust::MeanPlusKSigma(f64_of(o.get("k").unwrap_or(&Value::Null), &format!("{at}.k"))?),
        "weighted" => {
            let w = o.get("weights").and_then(Value::as_array).ok_or_else(|| {
                bad(format!(
                    "{at}.weights: a weighted objective needs one weight per condition"
                ))
            })?;
            Robust::Weighted(
                w.iter()
                    .enumerate()
                    .map(|(i, v)| f64_of(v, &format!("{at}.weights[{i}]")))
                    .collect::<Rpc<_>>()?,
            )
        }
        other => {
            return Err(bad(format!(
                "{at}.robust: '{other}' is not mean, worst, mean_plus_k_sigma or weighted"
            )))
        }
    })
}

fn parse_method(m: &Value) -> Rpc<Method> {
    let kind = m
        .get("type")
        .and_then(Value::as_str)
        .ok_or_else(|| bad("method.type: missing"))?;
    let seed = m.get("seed").map_or(Ok(1), |v| {
        v.as_u64()
            .ok_or_else(|| bad("method.seed: expected a non-negative integer"))
    })?;
    let usize_of = |k: &str, default: usize| -> Rpc<usize> {
        match m.get(k) {
            None | Some(Value::Null) => Ok(default),
            Some(v) => v
                .as_u64()
                .map(|x| x as usize)
                .ok_or_else(|| bad(format!("method.{k}: expected a non-negative integer"))),
        }
    };
    // ADR 0209 D3: the two Nelder-Mead options belong to nelder_mead only
    let present = |k: &str| m.get(k).is_some_and(|v| !v.is_null());
    for k in ["initial_simplex", "coefficients"] {
        if kind != "nelder_mead" && present(k) {
            return Err(bad(format!("method.{k}: only nelder_mead takes this key")));
        }
    }
    // ADR 0220 D4: the crossover belongs to nsga2 only
    if kind != "nsga2" && present("crossover") {
        return Err(bad("method.crossover: only nsga2 takes this key"));
    }
    // ADR 0222 D4: the initial step size belongs to cma_es only
    if kind != "cma_es" && present("sigma0") {
        return Err(bad("method.sigma0: only cma_es takes this key"));
    }
    let choice = |k: &str, allowed: [&str; 2]| -> Rpc<Option<usize>> {
        match m.get(k) {
            None | Some(Value::Null) => Ok(None),
            Some(v) => match v.as_str().and_then(|s| allowed.iter().position(|a| *a == s)) {
                Some(i) => Ok(Some(i)),
                None => {
                    let text = v.as_str().map_or_else(|| v.to_string(), str::to_string);
                    Err(bad(format!(
                        "method.{k}: '{text}' is not {} or {}",
                        allowed[0], allowed[1]
                    )))
                }
            },
        }
    };
    Ok(match kind {
        "nelder_mead" => {
            let simplex = choice("initial_simplex", ["range", "start"])?;
            let coefficients = choice("coefficients", ["standard", "adaptive"])?;
            if simplex.is_none() && coefficients.is_none() {
                Method::NelderMead {
                    budget: usize_of("budget", 100)?,
                    restarts: usize_of("restarts", 0)?,
                    seed,
                }
            } else {
                Method::NelderMeadWith {
                    budget: usize_of("budget", 100)?,
                    restarts: usize_of("restarts", 0)?,
                    seed,
                    initial_simplex: if simplex == Some(1) {
                        InitialSimplex::Start
                    } else {
                        InitialSimplex::Range
                    },
                    coefficients: if coefficients == Some(1) {
                        Coefficients::Adaptive
                    } else {
                        Coefficients::Standard
                    },
                }
            }
        }
        "nsga2" => {
            let required = |k: &str, missing: &str| -> Rpc<usize> {
                match m.get(k) {
                    None | Some(Value::Null) => Err(bad(missing.to_string())),
                    Some(v) => v
                        .as_u64()
                        .map(|x| x as usize)
                        .ok_or_else(|| bad(format!("method.{k}: expected a non-negative integer"))),
                }
            };
            let budget = required("budget", "method.budget: nsga2 needs a budget (no default)")?;
            let pop = required("pop", "method.pop: nsga2 needs a population size pop (no default)")?;
            if pop < 4 || pop % 2 != 0 {
                return Err(bad(format!(
                    "method.pop: nsga2 needs an even population of at least 4, got {pop}"
                )));
            }
            if budget < pop {
                return Err(bad(format!(
                    "method.budget: {budget} is smaller than the population {pop}"
                )));
            }
            match choice("crossover", ["sbx", "exchange"])? {
                None => Method::Nsga2 { budget, pop, seed },
                Some(i) => Method::Nsga2With {
                    budget,
                    pop,
                    seed,
                    crossover: if i == 1 { Crossover::Exchange } else { Crossover::Sbx },
                },
            }
        }
        "cma_es" => {
            let budget = match m.get("budget") {
                None | Some(Value::Null) => return Err(bad("method.budget: cma_es needs a budget (no default)")),
                Some(v) => v
                    .as_u64()
                    .map(|x| x as usize)
                    .ok_or_else(|| bad("method.budget: expected a non-negative integer"))?,
            };
            let pop = match m.get("pop") {
                None | Some(Value::Null) => None,
                Some(v) => {
                    let p = v
                        .as_u64()
                        .ok_or_else(|| bad("method.pop: expected a non-negative integer"))?
                        as usize;
                    if p < 2 {
                        return Err(bad(format!(
                            "method.pop: cma_es needs a population of at least 2, got {p}"
                        )));
                    }
                    Some(p)
                }
            };
            let sigma0 = match m.get("sigma0") {
                None | Some(Value::Null) => cmaes::SIGMA0,
                Some(v) => match v.as_f64().filter(|s| s.is_finite() && *s > 0.0) {
                    Some(s) => s,
                    None => {
                        let text = v.as_str().map_or_else(|| v.to_string(), str::to_string);
                        return Err(bad(format!("method.sigma0: expected a positive number, got {text}")));
                    }
                },
            };
            Method::CmaEs {
                budget,
                pop,
                sigma0,
                restarts: usize_of("restarts", 0)?,
                seed,
            }
        }
        "differential_evolution" => Method::Differential {
            budget: usize_of("budget", 500)?,
            pop: match m.get("pop") {
                None | Some(Value::Null) => None,
                Some(v) => Some(
                    v.as_u64()
                        .ok_or_else(|| bad("method.pop: expected a non-negative integer"))?
                        as usize,
                ),
            },
            seed,
        },
        "factorial" => Method::Doe(Doe::Factorial {
            levels: m
                .get("levels")
                .and_then(Value::as_array)
                .ok_or_else(|| bad("method.levels: a factorial needs one level count per parameter"))?
                .iter()
                .enumerate()
                .map(|(i, v)| {
                    v.as_u64()
                        .filter(|x| *x >= 1)
                        .map(|x| x as usize)
                        .ok_or_else(|| bad(format!("method.levels[{i}]: expected an integer >= 1")))
                })
                .collect::<Rpc<_>>()?,
        }),
        "lhs" => Method::Doe(Doe::Lhs {
            n: usize_of("n", 0)?,
            seed,
        }),
        "sobol" => Method::Doe(Doe::Sobol { n: usize_of("n", 0)? }),
        other => {
            return Err(bad(format!(
            "method.type: '{other}' is not nelder_mead, differential_evolution, nsga2, cma_es, factorial, lhs or sobol"
        )))
        }
    })
}

fn method_json(m: &Method) -> Value {
    match m {
        Method::NelderMead { budget, restarts, seed } => {
            json!({"type": "nelder_mead", "budget": budget, "restarts": restarts, "seed": seed})
        }
        Method::NelderMeadWith {
            budget,
            restarts,
            seed,
            initial_simplex,
            coefficients,
        } => {
            let simplex = match initial_simplex {
                InitialSimplex::Range => "range",
                InitialSimplex::Start => "start",
            };
            let coefficients = match coefficients {
                Coefficients::Standard => "standard",
                Coefficients::Adaptive => "adaptive",
            };
            json!({"type": "nelder_mead", "budget": budget, "restarts": restarts, "seed": seed,
                   "initial_simplex": simplex, "coefficients": coefficients})
        }
        Method::Nsga2 { budget, pop, seed } => {
            json!({"type": "nsga2", "budget": budget, "pop": pop, "seed": seed})
        }
        Method::Nsga2With {
            budget,
            pop,
            seed,
            crossover,
        } => {
            let crossover = match crossover {
                Crossover::Sbx => "sbx",
                Crossover::Exchange => "exchange",
            };
            json!({"type": "nsga2", "budget": budget, "pop": pop, "seed": seed, "crossover": crossover})
        }
        Method::Differential { budget, pop, seed } => {
            json!({"type": "differential_evolution", "budget": budget, "pop": pop, "seed": seed})
        }
        Method::CmaEs {
            budget,
            pop,
            sigma0,
            restarts,
            seed,
        } => {
            json!({"type": "cma_es", "budget": budget, "pop": pop, "sigma0": sigma0, "restarts": restarts, "seed": seed})
        }
        Method::Doe(Doe::Factorial { levels }) => json!({"type": "factorial", "levels": levels}),
        Method::Doe(Doe::Lhs { n, seed }) => json!({"type": "lhs", "n": n, "seed": seed}),
        Method::Doe(Doe::Sobol { n }) => json!({"type": "sobol", "n": n}),
    }
}

/// Parse the study definition (`study.json` contents or the arguments of `design.create_study`).
pub fn parse_study(v: &Value, base_path: PathBuf, base_fingerprint: String) -> Rpc<(StudyDef, StudyMeta)> {
    let name = v.get("name").and_then(Value::as_str).unwrap_or("study").to_string();
    check_name("study name", &name)?;
    let params = v
        .get("parameters")
        .and_then(Value::as_array)
        .ok_or_else(|| bad("parameters: a study needs a list of parameters"))?;
    let mut pdefs = Vec::new();
    for (i, p) in params.iter().enumerate() {
        let at = format!("parameters[{i}]");
        let pname = p
            .get("name")
            .and_then(Value::as_str)
            .ok_or_else(|| bad(format!("{at}.name: missing")))?;
        check_name(&format!("{at}.name"), pname)?;
        let mut targets = Vec::new();
        if let Some(path) = p.get("path").and_then(Value::as_str) {
            targets.push(Target {
                path: path.to_string(),
                scale: 1.0,
                offset: 0.0,
            });
        }
        if let Some(ts) = p.get("targets").and_then(Value::as_array) {
            for (k, t) in ts.iter().enumerate() {
                let path = t
                    .get("path")
                    .and_then(Value::as_str)
                    .ok_or_else(|| bad(format!("{at}.targets[{k}].path: missing")))?;
                targets.push(Target {
                    path: path.to_string(),
                    scale: t
                        .get("scale")
                        .map_or(Ok(1.0), |x| f64_of(x, &format!("{at}.targets[{k}].scale")))?,
                    offset: t
                        .get("offset")
                        .map_or(Ok(0.0), |x| f64_of(x, &format!("{at}.targets[{k}].offset")))?,
                });
            }
        }
        if targets.is_empty() {
            return Err(bad(format!(
                "parameter '{pname}': give 'path' or 'targets' (the settings path the value is written to)"
            )));
        }
        pdefs.push(ParamDef {
            name: pname.to_string(),
            lo: f64_of(p.get("lo").unwrap_or(&Value::Null), &format!("parameter '{pname}'.lo"))?,
            hi: f64_of(p.get("hi").unwrap_or(&Value::Null), &format!("parameter '{pname}'.hi"))?,
            init: match p.get("init") {
                None | Some(Value::Null) => None,
                Some(x) => Some(f64_of(x, &format!("parameter '{pname}'.init"))?),
            },
            targets,
        });
    }
    let conditions: Vec<Condition> = match v.get("conditions") {
        None | Some(Value::Null) => vec![Condition {
            label: "base".into(),
            set: vec![],
        }],
        Some(c) => {
            let list = c.as_array().ok_or_else(|| bad("conditions: expected a list"))?;
            let mut out = Vec::new();
            for (i, c) in list.iter().enumerate() {
                let label = c
                    .get("label")
                    .and_then(Value::as_str)
                    .ok_or_else(|| bad(format!("conditions[{i}].label: missing")))?;
                check_name(&format!("conditions[{i}].label"), label)?;
                let set = match c.get("set") {
                    None | Some(Value::Null) => vec![],
                    Some(Value::Object(o)) => o.iter().map(|(k, v)| (k.clone(), v.clone())).collect(),
                    Some(_) => {
                        return Err(bad(format!(
                            "conditions[{i}].set: expected an object of settings paths"
                        )))
                    }
                };
                out.push(Condition {
                    label: label.to_string(),
                    set,
                });
            }
            out
        }
    };
    let mut objectives = Vec::new();
    for (i, o) in v
        .get("objectives")
        .and_then(Value::as_array)
        .ok_or_else(|| bad("objectives: a study needs at least one objective"))?
        .iter()
        .enumerate()
    {
        let at = format!("objectives[{i}]");
        objectives.push(ObjectiveDef {
            metric: o
                .get("metric")
                .and_then(Value::as_str)
                .ok_or_else(|| bad(format!("{at}.metric: missing")))?
                .to_string(),
            sense: match o.get("sense").and_then(Value::as_str).unwrap_or("min") {
                "min" => Sense::Min,
                "max" => Sense::Max,
                other => return Err(bad(format!("{at}.sense: '{other}' is not min or max"))),
            },
            weight: o
                .get("weight")
                .map_or(Ok(1.0), |x| f64_of(x, &format!("{at}.weight")))?,
            robust: parse_robust(o, &at)?,
        });
    }
    let mut constraints = Vec::new();
    if let Some(cs) = v.get("constraints").and_then(Value::as_array) {
        for (i, c) in cs.iter().enumerate() {
            let at = format!("constraints[{i}]");
            let limit = f64_of(c.get("limit").unwrap_or(&Value::Null), &format!("{at}.limit"))?;
            constraints.push(ConstraintDef {
                metric: c
                    .get("metric")
                    .and_then(Value::as_str)
                    .ok_or_else(|| bad(format!("{at}.metric: missing")))?
                    .to_string(),
                cmp: match c.get("cmp").and_then(Value::as_str).unwrap_or("<=") {
                    "<=" => Cmp::Le,
                    ">=" => Cmp::Ge,
                    other => return Err(bad(format!("{at}.cmp: '{other}' is not <= or >="))),
                },
                limit,
                scale: c
                    .get("scale")
                    .map_or(Ok(limit.abs().max(1.0)), |x| f64_of(x, &format!("{at}.scale")))?,
            });
        }
    }
    let method = parse_method(v.get("method").ok_or_else(|| {
        bad("method: missing (nelder_mead, differential_evolution, nsga2, cma_es, factorial, lhs or sobol)")
    })?)?;
    if let Method::NelderMeadWith {
        coefficients: Coefficients::Adaptive,
        ..
    } = &method
    {
        if pdefs.len() < 2 {
            return Err(bad(
                "method.coefficients: adaptive needs at least 2 parameters (the shrink 1 - 1/d is 0 for d = 1)",
            ));
        }
    }
    // ADR 0222 D4: the budget must hold the first population, whose default depends on the parameter count
    if let Method::CmaEs { budget, pop, .. } = &method {
        let first = pop.unwrap_or_else(|| cmaes::default_lambda(pdefs.len()));
        if *budget < first {
            return Err(bad(format!(
                "method.budget: {budget} is smaller than the population {first}"
            )));
        }
    }
    let workers = match v.get("workers") {
        None | Some(Value::Null) => 1,
        Some(x) => x
            .as_u64()
            .filter(|w| *w >= 1)
            .ok_or_else(|| bad("workers: expected an integer >= 1"))? as usize,
    };
    let def = StudyDef {
        name,
        params: pdefs,
        conditions,
        objectives,
        constraints,
        workers,
    };
    def.validate().map_err(bad)?;
    shape::check_names(&def).map_err(bad)?;
    let max_steps = opt_usize(v, "max_steps")?;
    let chain = opt_bool(v, "chain", true)?;
    Ok((
        def,
        StudyMeta {
            base_path,
            base_fingerprint,
            method,
            chain,
            max_steps,
        },
    ))
}

fn study_json(def: &StudyDef, meta: &StudyMeta, base_name: &str) -> Value {
    json!({
        "format": STUDY_FORMAT, "version": 1, "name": def.name,
        "base": {"path": base_name, "fingerprint": meta.base_fingerprint},
        "parameters": def.params.iter().map(|p| json!({
            "name": p.name, "lo": p.lo, "hi": p.hi, "init": p.init,
            "targets": p.targets.iter().map(|t| json!({"path": t.path, "scale": t.scale, "offset": t.offset})).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
        "conditions": def.conditions.iter().map(|c| json!({
            "label": c.label, "set": c.set.iter().cloned().collect::<Map<String, Value>>(),
        })).collect::<Vec<_>>(),
        "objectives": def.objectives.iter().map(|o| {
            let mut j = json!({"metric": o.metric, "sense": match o.sense { Sense::Min => "min", Sense::Max => "max" }, "weight": o.weight});
            match &o.robust {
                Robust::Mean => j["robust"] = json!("mean"),
                Robust::Worst => j["robust"] = json!("worst"),
                Robust::MeanPlusKSigma(k) => { j["robust"] = json!("mean_plus_k_sigma"); j["k"] = json!(k); }
                Robust::Weighted(w) => { j["robust"] = json!("weighted"); j["weights"] = json!(w); }
            }
            j
        }).collect::<Vec<_>>(),
        "constraints": def.constraints.iter().map(|c| json!({
            "metric": c.metric, "cmp": match c.cmp { Cmp::Le => "<=", Cmp::Ge => ">=" }, "limit": c.limit, "scale": c.scale,
        })).collect::<Vec<_>>(),
        "method": method_json(&meta.method), "workers": def.workers, "chain": meta.chain, "max_steps": meta.max_steps,
    })
}

/// Signature of what determines the metrics of a candidate (parameters with targets, conditions, base case; with a build
/// parameter also the recipe of the base mesh, ADR 1371 D7).
fn signature(def: &StudyDef, meta: &StudyMeta, base: &Case) -> String {
    let j = study_json(def, meta, "");
    let mut key = json!({
        "base": meta.base_fingerprint, "parameters": j["parameters"], "conditions": j["conditions"],
        "chain": meta.chain, "max_steps": meta.max_steps,
    });
    // ADR 1758, amendment 1: they decide which candidates have a run
    if shape::limits(def).next().is_some() {
        let ours = |c: &&Value| c["metric"].as_str().is_some_and(shape::is_shape);
        key["shape_limits"] = j["constraints"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(ours)
            .cloned()
            .collect();
    }
    if meshes::varies(def) {
        key["base_recipe"] = meshes::base_recipe(base);
    }
    hash_text(&key.to_string())
}

struct Loaded {
    dir: PathBuf,
    def: StudyDef,
    meta: StudyMeta,
    base: Case,
    sig: String,
}

fn load_study(svc: &Service, p: &Value) -> Rpc<Loaded> {
    let dir = svc.sandbox_path(str_arg(p, "dir")?)?;
    let file = dir.join("study.json");
    let text = std::fs::read_to_string(&file).map_err(|e| {
        bad(format!(
            "dir: no study at {} ({e}); create one with design.create_study",
            dir.display()
        ))
    })?;
    let v: Value = serde_json::from_str(&text).map_err(|e| bad(format!("{}: not JSON: {e}", file.display())))?;
    if v.get("format").and_then(Value::as_str) != Some(STUDY_FORMAT) {
        return Err(bad(format!("{} is not a design study", file.display())));
    }
    let base_rel = v["base"]["path"]
        .as_str()
        .ok_or_else(|| bad("study.json: base.path missing"))?;
    let base_path = if Path::new(base_rel).is_absolute() {
        PathBuf::from(base_rel)
    } else {
        dir.join(base_rel)
    };
    let base_path = svc.sandbox_path(&base_path.to_string_lossy())?;
    let fp = v["base"]["fingerprint"].as_str().unwrap_or("").to_string();
    let (def, meta) = parse_study(&v, base_path.clone(), fp.clone())?;
    let base = load_case(svc, &base_path)?;
    let now = crate::study::fingerprint(&base);
    if now != fp {
        return Err(bad(format!(
            "base case {} or a default of the solver changed since the study was created (fingerprint {now}, study {fp}); create a new study",
            base_path.display()
        )));
    }
    meshes::check(&base, &def).map_err(bad)?;
    let sig = signature(&def, &meta, &base);
    Ok(Loaded {
        dir,
        def,
        meta,
        base,
        sig,
    })
}

impl Loaded {
    fn store(&self, repair: bool) -> Rpc<Store> {
        let path = self.dir.join("evaluations.jsonl");
        let r = if repair {
            Store::open(&path, &self.sig)
        } else {
            Store::open_read(&path, &self.sig)
        };
        r.map_err(bad)
    }

    fn limits(&self, svc: &Service) -> RunLimits {
        let cfg = svc.config();
        RunLimits {
            max_cells: cfg.max_cells,
            max_steps: Some(
                self.meta
                    .max_steps
                    .unwrap_or(cfg.max_steps_per_call)
                    .min(cfg.max_steps_per_call),
            ),
        }
    }

    fn evaluator(&self, svc: &Service, meshes: Option<CandidateMeshes>) -> CaseEvaluator {
        CaseEvaluator::new(self.base.clone(), self.limits(svc), self.meta.chain).with_meshes(meshes)
    }

    /// The argument `design_ledger` of a call that will add the metrics `given` (`None`: the reports of the base case), checked
    /// before anything is evaluated or written (F-1302, ADR 1376 D2); `None` without the argument.
    fn ledger(&self, svc: &Service, p: &Value, given: Option<&[CondResult]>) -> Rpc<Option<ToolLedger>> {
        let Some(t) = ToolLedger::parse(svc, p, &self.sig)? else {
            return Ok(None);
        };
        let names = match given {
            Some(cs) => cs.iter().flat_map(|c| c.metrics.keys().cloned()).collect(),
            None => self.base.tree.names("reports").unwrap_or_default(),
        };
        t.check(&self.def, &self.dir, &self.store(false)?, &names, given.is_some())?;
        Ok(Some(t))
    }

    /// The meshes of the study's candidates: `None` for a study without a build parameter, an error when `source` cannot
    /// build them.
    fn meshes(&self, source: Option<&dyn EvaluatorSource>) -> Rpc<Option<CandidateMeshes>> {
        if !meshes::varies(&self.def) {
            return Ok(None);
        }
        let builder = match source {
            Some(s) => s.meshes()?,
            None => None,
        };
        let builder = builder.ok_or_else(|| bad(meshes::NO_BUILDER))?;
        CandidateMeshes::new(&self.base, builder).map(Some).map_err(bad)
    }

    fn x_from(&self, p: &Value) -> Rpc<Vec<f64>> {
        let params = p
            .get("params")
            .and_then(Value::as_object)
            .ok_or_else(|| bad("params: expected an object {parameter name: value}"))?;
        for k in params.keys() {
            if !self.def.params.iter().any(|q| q.name == *k) {
                return Err(bad(format!("params: unknown parameter '{k}'")));
            }
        }
        self.def.vector(&|n| params.get(n).and_then(Value::as_f64)).map_err(bad)
    }
}

/// A loaded study, as an [`EvaluatorSource`] sees it (ADR 0189 S2).
#[derive(Debug)]
pub struct StudyRun<'a> {
    /// The study folder.
    pub dir: &'a Path,
    /// The definition.
    pub def: &'a StudyDef,
    /// The base case file.
    pub base_path: &'a Path,
    /// The base case as the study loaded it.
    pub base: &'a Case,
    /// Whether each operating condition starts from the previous converged one (`chain`).
    pub chain: bool,
    /// The study's own step cap (`max_steps` of `study.json`).
    pub max_steps: Option<usize>,
    /// The limits the in-process evaluator runs a case with.
    pub limits: RunLimits,
    /// The candidates' meshes of a study with a build parameter (ADR 1371 D3).
    pub meshes: Option<CandidateMeshes>,
    /// Takes the set-up diagnostics of each case the evaluator runs (ADR 1407 D1).
    pub rules: Arc<CaseRules>,
    /// The study's signature, as its store has it (ADR 1610 D1).
    pub signature: &'a str,
}

/// An operating map about to run, as an [`EvaluatorSource`] sees it (ADR 0200 S8).
#[derive(Debug)]
pub struct MapRun<'a> {
    /// The base case file: the study's base case, or the map's `base`.
    pub base_path: &'a Path,
    /// The settings applied to the base case file before each point's own, in order: a study candidate's parameter
    /// targets and its condition's settings, then the map's `overrides`.
    pub prefix: &'a [(String, Value)],
    /// The base case as the in-process evaluator runs it (the file with `prefix` applied).
    pub base: &'a Case,
    /// The map's own step cap (`max_steps` of the call, at most `max_steps_per_call`; `None` when the call gives none).
    pub max_steps: Option<usize>,
    /// The limits the in-process evaluator runs a point with.
    pub limits: RunLimits,
    /// The folder of the map's tables.
    pub out_dir: &'a Path,
    /// Takes the set-up diagnostics of each point the evaluator runs, under the empty key (ADR 1407 D1).
    pub rules: Arc<CaseRules>,
}

/// Chooses the evaluator of `design.run_study` and `design.evaluate` for a loaded study ([`call_with`], ADR 0189 S2), and
/// of `design.run_map` for a map (ADR 0200 S8).
pub trait EvaluatorSource {
    /// The evaluator of `study`, or `None` for the in-process [`CaseEvaluator`]. An error ends the call before the study's
    /// store is opened, so nothing is written.
    fn evaluator<'s>(&'s self, study: &StudyRun<'_>) -> Rpc<Option<Box<dyn Evaluator + 's>>>;

    /// The point evaluator of `map`, whose state is the id of the run the next point may start from, or `None` (the
    /// default) for the in-process [`FilingMapEvaluator`]. Asked after the map's stored table was looked for, before any
    /// point runs; an error ends the call with nothing written.
    fn map_evaluator<'s>(&'s self, map: &MapRun<'_>) -> Rpc<Option<Box<dyn PointEvaluator<State = String> + 's>>> {
        let _ = map;
        Ok(None)
    }

    /// The cell limit of the map of the case at `base_path` written to `out_dir`, asked for before a candidate's mesh is
    /// built (F-1359, ADR 1439 D5): `max_cells`, the server's, unless the points run elsewhere. `usize::MAX` = none.
    fn map_max_cells(&self, base_path: &Path, out_dir: &Path, max_cells: usize) -> usize {
        let _ = (base_path, out_dir);
        max_cells
    }

    /// The builder of the candidates' meshes, asked for only by a study with a build parameter (ADR 1371 D3); `None` (the
    /// default) when there is none, which ends the call before the study's store is opened.
    fn meshes(&self) -> Rpc<Option<meshes::Builder>> {
        Ok(None)
    }
}

impl Loaded {
    fn study_run<'a>(&'a self, svc: &Service, meshes: Option<CandidateMeshes>, rules: &Arc<CaseRules>) -> StudyRun<'a> {
        StudyRun {
            dir: &self.dir,
            def: &self.def,
            base_path: &self.meta.base_path,
            base: &self.base,
            chain: self.meta.chain,
            max_steps: self.meta.max_steps,
            limits: self.limits(svc),
            meshes,
            rules: rules.clone(),
            signature: &self.sig,
        }
    }
}

// ---------------------------------------------------------------- record output

/// A parameter target's value as `CaseEvaluator::build_case` writes it.
fn num(x: f64) -> Value {
    serde_json::Number::from_f64(x).map_or(Value::Null, Value::Number)
}

fn params_obj(def: &StudyDef, x: &[f64]) -> Value {
    Value::Object(
        def.params
            .iter()
            .zip(x)
            .map(|(p, v)| (p.name.clone(), json!(v)))
            .collect(),
    )
}

fn record_json(study: &Study<'_>, pos: usize) -> Value {
    let rec = &study.store.records()[pos];
    let fit = study.fitness_of(rec);
    let mut out = json!({
        "index": rec.index,
        "params": params_obj(&study.def, &study.x_of(rec)),
        "source": rec.source, "ok": rec.ok(),
        "conditions": rec.conditions.iter().map(CondResult::to_json).collect::<Vec<_>>(),
        "objectives": study.objective_vector(rec),
        "f": if fit.f.is_finite() { json!(fit.f) } else { Value::Null },
        "violation": if fit.violation.is_finite() { json!(fit.violation) } else { Value::Null },
        "feasible": rec.ok() && fit.feasible(),
        "message": rec.message,
    });
    if let Some(m) = study.store.mesh(rec.index) {
        out["mesh"] = m.clone();
    }
    out
}

struct NoEval;
impl Evaluator for NoEval {
    fn evaluate(&self, def: &StudyDef, _x: &[f64]) -> Vec<CondResult> {
        def.conditions
            .iter()
            .map(|c| CondResult::failure(&c.label, "failed", "no evaluator in this call"))
            .collect()
    }
}

fn summary(study: &Study<'_>) -> Value {
    let recs = study.store.records();
    let usable = recs.iter().filter(|r| r.ok()).count();
    let best = study.best();
    json!({
        "name": study.def.name,
        "evaluations": recs.len(), "usable": usable, "failed": recs.len() - usable,
        "best": best.map(|i| record_json(study, i)),
        "pareto": study.pareto().iter().map(|&i| recs[i].index).collect::<Vec<_>>(),
    })
}

fn stop_error(e: Stop) -> RpcError {
    match e {
        Stop::Error(m) => bad(m),
        Stop::Interrupted => RpcError::new(code::INTERNAL, "interrupted"),
        Stop::Missing(_) => RpcError::new(code::INTERNAL, "internal error: missing evaluation"),
    }
}

// ---------------------------------------------------------------- methods

/// Dispatch a `design.*` method.
pub fn call(svc: &Arc<Service>, method: &str, p: &Value) -> Rpc {
    match method {
        "design.create_study" => create_study(svc, p),
        "design.create_variant" => create_variant(svc, p),
        "design.run_map" => run_map(svc, p),
        "design.run_study" => run_study(svc, p),
        "design.evaluate" => evaluate(svc, p),
        "design.record" => record(svc, p),
        "design.get_metrics" => get_metrics(svc, p),
        "design.compare" => compare(svc, p),
        "design.propose" => propose(svc, p),
        "design.list_study" => list_study(svc, p),
        // ---- wave 46D (ADR 0121): design ledger
        "design.ledger_append" => ledger_append(svc, p),
        "design.ledger_query" => ledger_query(svc, p),
        "design.ledger_export" => ledger_export(svc, p),
        "design.ledger_rerun_check" => ledger_rerun_check(svc, p),
        // ---- end wave 46D
        other => Err(RpcError::new(
            code::METHOD_NOT_FOUND,
            format!("unknown method '{other}'"),
        )),
    }
}

/// [`call`], with the evaluator of `design.run_study` and `design.evaluate` chosen by `source` (ADR 0189 S2), and the point
/// evaluator of `design.run_map` (ADR 0200 S8), and the builder of a variant's mesh (ADR 1371 D8); every other method is
/// [`call`]'s.
pub fn call_with(svc: &Arc<Service>, method: &str, p: &Value, source: &dyn EvaluatorSource) -> Rpc {
    match method {
        "design.run_study" => run_study_with(svc, p, Some(source)),
        "design.evaluate" => evaluate_with(svc, p, Some(source)),
        "design.run_map" => run_map_with(svc, p, Some(source)),
        "design.create_variant" => create_variant_with(svc, p, Some(source)),
        _ => call(svc, method, p),
    }
}

fn create_study(svc: &Service, p: &Value) -> Rpc {
    let dir = svc.sandbox_path(str_arg(p, "dir")?)?;
    // base case: a file, or the settings of a session (copied into the study directory)
    let (base_path, base_name, base) = if let Some(b) = opt_str(p, "base")? {
        let bp = svc.sandbox_path(b)?;
        let case = load_case(svc, &bp)?;
        // stored absolute: a relative name would later be read against the study directory (ADR 0089 F1)
        let abs = std::env::current_dir()
            .map(|d| d.join(&bp))
            .unwrap_or_else(|_| bp.clone());
        (bp, abs.to_string_lossy().to_string(), case)
    } else if p.get("session").is_some() {
        let case = svc.session_case(p)?;
        let bp = dir.join("base.toml");
        (bp, "base.toml".to_string(), case)
    } else {
        return Err(bad("give 'base' (a case file inside the sandbox) or 'session'"));
    };
    let fp = crate::study::fingerprint(&base);
    let (def, meta) = parse_study(p, base_path.clone(), fp)?;
    // ADR 1371 D1: the build parameters against the recipe of the base mesh, read from where the base case will lie
    let mut at = base.clone();
    if base_name == "base.toml" {
        at.base_dir = dir.clone();
    }
    meshes::check(&at, &def).map_err(bad)?;
    shape::check(&at, &def).map_err(bad)?;
    let mut others = def.clone();
    for q in &mut others.params {
        q.targets.retain(|t| !meshes::is_build(&t.path));
    }
    // dry-run the other targets and the conditions on the base case so that bad paths are found now
    let ev = CaseEvaluator::new(base.clone(), RunLimits::default(), true);
    let mid: Vec<f64> = def
        .params
        .iter()
        .map(|q| q.init.unwrap_or(0.5 * (q.lo + q.hi)))
        .collect();
    for c in &def.conditions {
        ev.build_case(&others, &mid, Some(c))
            .map_err(|e| bad(format!("study definition: {e}")))?;
    }
    if let Method::Doe(d) = &meta.method {
        let tmp = NoEval;
        let st = Study::new(def.clone(), Store::memory("x"), &tmp).map_err(bad)?;
        st.doe_points(d).map_err(|e| bad(format!("method: {e}")))?;
    }
    if dir.join("study.json").exists() && !opt_bool(p, "overwrite", false)? {
        return Err(bad(format!(
            "{} already has a study; pass overwrite = true to replace its definition (the stored evaluations are kept only when the signature matches)",
            dir.display()
        )));
    }
    if base_name == "base.toml" {
        write_text(&base_path, &base.to_toml())?;
    }
    let text = serde_json::to_string_pretty(&study_json(&def, &meta, &base_name)).unwrap_or_default() + "\n";
    write_text(&dir.join("study.json"), &text)?;
    Ok(json!({
        "dir": dir.display().to_string(), "study": dir.join("study.json").display().to_string(),
        "name": def.name, "parameters": def.params.len(), "conditions": def.conditions.len(),
        "signature": signature(&def, &meta, &at), "base_fingerprint": meta.base_fingerprint,
    }))
}

/// F-1603 (ADR 1688): the refusal of the files outside the sandbox that `after` names and `before` did not.
fn inside(before: &Case, after: &Case) -> Rpc<()> {
    let out = crate::inputs::brought_in(before, after);
    match out.first() {
        Some(d) => Err(RpcError {
            data: Some(json!({ "diagnostics": out })),
            ..limit(d.to_string())
        }),
        None => Ok(()),
    }
}

fn json_to_pairs(v: &Value, what: &str) -> Rpc<Vec<(String, Value)>> {
    match v {
        Value::Null => Ok(vec![]),
        Value::Object(o) => Ok(o.iter().map(|(k, x)| (k.clone(), x.clone())).collect()),
        _ => Err(bad(format!("{what}: expected an object {{settings path: value}}"))),
    }
}

fn create_variant(svc: &Service, p: &Value) -> Rpc {
    create_variant_with(svc, p, None)
}

fn create_variant_with(svc: &Service, p: &Value, source: Option<&dyn EvaluatorSource>) -> Rpc {
    let out = svc.sandbox_path(str_arg(p, "path")?)?;
    if let Some(n) = opt_str(p, "name")? {
        check_name("name", n)?;
    }
    let overrides = json_to_pairs(p.get("overrides").unwrap_or(&Value::Null), "overrides")?;
    let mut case;
    let mut ready = None;
    let mut applied = 0usize;
    if p.get("dir").is_some() {
        let l = load_study(svc, p)?;
        let x = if p.get("params").is_some() {
            l.x_from(p)?
        } else {
            l.def
                .params
                .iter()
                .map(|q| q.init.unwrap_or(0.5 * (q.lo + q.hi)))
                .collect()
        };
        let cond = match opt_str(p, "condition")? {
            Some(label) => Some(
                l.def
                    .conditions
                    .iter()
                    .find(|c| c.label == label)
                    .ok_or_else(|| bad(format!("condition '{label}': not in the study")))?,
            ),
            None => None,
        };
        let meshes = l.meshes(source)?;
        if meshes.is_some() && !same_folder(&out, &l.meta.base_path) {
            return Err(bad(format!(
                "path: {} is not in the folder of the base case {}, from which mesh.file is read",
                out.display(),
                l.meta.base_path.display()
            )));
        }
        let ev = l.evaluator(svc, meshes);
        case = ev.build_case(&l.def, &x, cond).map_err(bad)?;
        ready = Some((ev, l.def.clone(), x));
        applied += l.def.params.iter().map(|q| q.targets.len()).sum::<usize>() + cond.map_or(0, |c| c.set.len());
    } else {
        let base = svc.sandbox_path(str_arg(p, "base")?)?;
        case = load_case(svc, &base)?;
    }
    let before = case.clone();
    for (path, v) in &overrides {
        crate::study::apply_value(&mut case, path, v).map_err(|e| bad(format!("overrides: {path}: {e}")))?;
        applied += 1;
    }
    inside(&before, &case)?;
    let sem = case.semantic_errors();
    if !sem.is_empty() {
        return Err(RpcError::validation(sem));
    }
    if out.exists() && !opt_bool(p, "overwrite", false)? {
        return Err(bad(format!(
            "{} exists; pass overwrite = true to replace it",
            out.display()
        )));
    }
    if let Some((ev, def, x)) = ready {
        // F-1362 (ADR 1443 D4): the mesh of a candidate over the limit is not built
        if let Some(m) = ev.mesh_over_limit(&def, &x) {
            return Err(RpcError::new(code::LIMIT, m));
        }
        ev.mesh_ready(&def, &x).map_err(bad)?;
    }
    if let Some(d) = out.parent() {
        std::fs::create_dir_all(d)
            .map_err(|e| RpcError::new(code::INTERNAL, format!("cannot create {}: {e}", d.display())))?;
    }
    case.save(&out)
        .map_err(|e| RpcError::new(code::INTERNAL, format!("cannot write {}: {e}", out.display())))?;
    Ok(
        json!({"path": out.display().to_string(), "fingerprint": crate::study::fingerprint(&case), "settings_applied": applied}),
    )
}

/// Whether the files `a` (new or not) and `b` lie in one folder.
pub(super) fn same_folder(a: &Path, b: &Path) -> bool {
    let folder = |p: &Path| p.parent().and_then(|d| d.canonicalize().ok());
    folder(a).is_some() && folder(a) == folder(b)
}

/// Counts case runs of a map evaluator.
struct Counting<'a> {
    inner: FilingMapEvaluator,
    refused: Option<&'a str>,
    runs: &'a std::sync::atomic::AtomicUsize,
}

impl PointEvaluator for Counting<'_> {
    type State = super::case_eval::Fields;
    fn run(&self, point: &MapPoint, warm: Option<&Self::State>) -> PointResult<Self::State> {
        self.runs.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        if let Some(m) = self.refused {
            self.inner.rules.start(point.index);
            return refused_point(m);
        }
        self.inner.run(point, warm)
    }
}

/// A point of a map whose mesh is over the cell limit (ADR 1439 D4), as `run_case` ends such a case.
fn refused_point<S>(message: &str) -> PointResult<S> {
    PointResult {
        exit_code: crate::runctl::exit::INVALID,
        ..PointResult::failed(message.to_string())
    }
}

/// Counts the points of a map evaluator from an [`EvaluatorSource`] (ADR 0200 S8); its state is the id of the run the next
/// point may start from.
struct CountingFrom<'a, 'e> {
    inner: &'a (dyn PointEvaluator<State = String> + 'e),
    refused: Option<(&'a str, &'a CaseRules)>,
    runs: &'a std::sync::atomic::AtomicUsize,
}

impl PointEvaluator for CountingFrom<'_, '_> {
    type State = String;
    fn run(&self, point: &MapPoint, warm: Option<&String>) -> PointResult<String> {
        self.runs.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        if let Some((m, rules)) = self.refused {
            rules.start("", point.index);
            return refused_point(m);
        }
        self.inner.run(point, warm)
    }
}

fn parse_axes(p: &Value) -> Rpc<Vec<MapPoint>> {
    if let Some(pts) = p.get("points") {
        let list = pts
            .as_array()
            .ok_or_else(|| bad("points: expected a list of {settings path: value} objects"))?;
        let sets = list
            .iter()
            .enumerate()
            .map(|(i, o)| json_to_pairs(o, &format!("points[{i}]")))
            .collect::<Rpc<Vec<_>>>()?;
        return opmap::list_points(sets).map_err(bad);
    }
    let axes = p
        .get("axes")
        .and_then(Value::as_array)
        .ok_or_else(|| bad("give 'axes' (a list of {path, values} or {path, start, stop, count}) or 'points'"))?;
    let mut out = Vec::new();
    for (i, a) in axes.iter().enumerate() {
        let path = a
            .get("path")
            .and_then(Value::as_str)
            .ok_or_else(|| bad(format!("axes[{i}].path: missing")))?;
        let values: Vec<Value> = if let Some(v) = a.get("values").and_then(Value::as_array) {
            v.clone()
        } else if a.get("start").is_some() {
            let start = f64_of(&a["start"], &format!("axes[{i}].start"))?;
            let stop = f64_of(a.get("stop").unwrap_or(&Value::Null), &format!("axes[{i}].stop"))?;
            let n = a
                .get("count")
                .and_then(Value::as_u64)
                .filter(|n| *n >= 1)
                .ok_or_else(|| bad(format!("axes[{i}].count: expected an integer >= 1")))? as usize;
            if n > opmap::MAX_MAP_POINTS {
                return Err(bad(format!("axes[{i}].count: too large")));
            }
            (0..n)
                .map(|k| {
                    json!(if n == 1 {
                        start
                    } else if k + 1 == n {
                        stop
                    } else {
                        start + (stop - start) * k as f64 / (n - 1) as f64
                    })
                })
                .collect()
        } else {
            return Err(bad(format!(
                "axis '{path}': give 'values' or 'start', 'stop' and 'count'"
            )));
        };
        out.push(Axis {
            path: path.to_string(),
            values,
        });
    }
    opmap::grid_points(&out, opt_bool(p, "serpentine", false)?).map_err(bad)
}

fn run_map(svc: &Service, p: &Value) -> Rpc {
    run_map_with(svc, p, None)
}

fn run_map_with(svc: &Service, p: &Value, source: Option<&dyn EvaluatorSource>) -> Rpc {
    let out_dir = svc.sandbox_path(str_arg(p, "out_dir")?)?;
    let points = parse_axes(p)?;
    let cap = svc.config().max_design_evaluations;
    if points.len() > cap {
        return Err(limit(format!(
            "the map has {} points, the limit max_design_evaluations is {cap}",
            points.len()
        )));
    }
    // ADR 0200 S8: the base case file and the settings applied to it before each point's own, for a source's evaluator
    let mut prefix: Vec<(String, Value)> = Vec::new();
    let mut ready = None;
    let (mut base, base_desc, base_path) = if p.get("dir").is_some() {
        let l = load_study(svc, p)?;
        let x = if p.get("params").is_some() {
            l.x_from(p)?
        } else {
            l.def
                .params
                .iter()
                .map(|q| q.init.unwrap_or(0.5 * (q.lo + q.hi)))
                .collect()
        };
        let cond = match opt_str(p, "condition")? {
            Some(label) => Some(
                l.def
                    .conditions
                    .iter()
                    .find(|c| c.label == label)
                    .ok_or_else(|| bad(format!("condition '{label}': not in the study")))?,
            ),
            None => None,
        };
        let ev = l.evaluator(svc, l.meshes(source)?);
        let c = ev.build_case(&l.def, &x, cond).map_err(bad)?;
        for (q, &v) in l.def.params.iter().zip(&x) {
            for t in q.targets.iter().filter(|t| !meshes::is_build(&t.path)) {
                prefix.push((t.path.clone(), num(t.scale * v + t.offset)));
            }
        }
        prefix.extend(ev.mesh_settings(&l.def, &x).map_err(bad)?);
        if let Some(cond) = cond {
            prefix.extend(cond.set.iter().cloned());
        }
        let desc = format!("study {} {}", l.dir.display(), params_obj(&l.def, &x));
        ready = Some((ev, l.def.clone(), x));
        (c, desc, l.meta.base_path.clone())
    } else {
        let b = svc.sandbox_path(str_arg(p, "base")?)?;
        (load_case(svc, &b)?, b.display().to_string(), b)
    };
    if let Some(ov) = p.get("overrides") {
        let before = base.clone();
        for (path, v) in json_to_pairs(ov, "overrides")? {
            crate::study::apply_value(&mut base, &path, &v).map_err(|e| bad(format!("overrides: {path}: {e}")))?;
            prefix.push((path, v));
        }
        inside(&before, &base)?;
    }
    for q in points.iter().filter(|_| base.sandbox.is_some()) {
        // a value that the case refuses fails its own point later
        let mut c = base.clone();
        if q.set
            .iter()
            .all(|(path, v)| crate::study::apply_value(&mut c, path, v).is_ok())
        {
            inside(&base, &c)?;
        }
    }
    let cfg = svc.config();
    let own_max_steps = opt_usize(p, "max_steps")?;
    let max_steps = own_max_steps
        .unwrap_or(cfg.max_steps_per_call)
        .min(cfg.max_steps_per_call);
    let opts = MapOptions {
        on_failure: match opt_str(p, "on_failure")?.unwrap_or("continue") {
            "continue" => OnFailure::Continue,
            "stop" => OnFailure::Stop,
            other => return Err(bad(format!("on_failure: '{other}' is not continue or stop"))),
        },
        retry_cold: opt_bool(p, "retry_cold", true)?,
        cold: opt_bool(p, "cold", false)?,
        out_dir: Some(out_dir.clone()),
    };
    let sig = hash_text(
        &json!({
            "base": crate::study::fingerprint(&base),
            "points": points.iter().map(|q| json!({"set": q.set.iter().cloned().collect::<Map<String, Value>>(), "label": q.label})).collect::<Vec<_>>(),
            "on_failure": format!("{:?}", opts.on_failure), "retry_cold": opts.retry_cold, "cold": opts.cold, "max_steps": max_steps,
        })
        .to_string(),
    );
    let table_path = out_dir.join("map.json");
    let meta_path = out_dir.join("map.meta.json");
    if let (Ok(meta), Ok(table)) = (
        std::fs::read_to_string(&meta_path),
        std::fs::read_to_string(&table_path),
    ) {
        let same = serde_json::from_str::<Value>(&meta)
            .ok()
            .is_some_and(|m| m["signature"] == json!(sig));
        if same {
            if let Ok(t) = serde_json::from_str::<Value>(&table) {
                if t["state"] != json!("running") {
                    return Ok(json!({
                        "cached": true, "evaluations_run": 0, "state": t["state"], "planned": points.len(),
                        "points": t["points"], "csv": out_dir.join("map.csv").display().to_string(),
                        "json": table_path.display().to_string(), "base": base_desc,
                    }));
                }
            }
        }
    }
    let mut refused = None;
    if let Some((mut ev, def, x)) = ready {
        if let Some(s) = source {
            ev.limits.max_cells = s.map_max_cells(&base_path, &out_dir, ev.limits.max_cells);
        }
        refused = ev.mesh_over_limit(&def, &x);
        if refused.is_none() {
            ev.mesh_ready(&def, &x).map_err(bad)?;
        }
    }
    let refused = refused.as_deref();
    let runs = std::sync::atomic::AtomicUsize::new(0);
    let limits = RunLimits {
        max_cells: cfg.max_cells,
        max_steps: Some(max_steps),
    };
    let rules = Arc::new(CaseRules::default());
    let own = FilingMapEvaluator {
        base: base.clone(),
        limits,
        warm: WarmStart::Flow,
        rules: Default::default(),
    };
    let ev = Counting {
        inner: own,
        refused,
        runs: &runs,
    };
    let other = match source {
        Some(s) => s.map_evaluator(&MapRun {
            base_path: &base_path,
            prefix: &prefix,
            base: &base,
            max_steps: own_max_steps.map(|m| m.min(cfg.max_steps_per_call)),
            limits,
            out_dir: &out_dir,
            rules: rules.clone(),
        })?,
        None => None,
    };
    let outcome = match other.as_deref() {
        Some(inner) => opmap::run_and_write(
            &points,
            &CountingFrom {
                inner,
                refused: refused.map(|m| (m, &*rules)),
                runs: &runs,
            },
            &opts,
        ),
        None => opmap::run_and_write(&points, &ev, &opts),
    }
    .map_err(|e| RpcError::new(code::INTERNAL, e))?;
    write_text(&meta_path, &json!({"signature": sig}).to_string())?;
    let mut out = json!({
        "cached": false, "evaluations_run": runs.load(std::sync::atomic::Ordering::SeqCst), "state": outcome.state,
        "planned": outcome.planned, "converged": outcome.converged(),
        "points": outcome.rows.iter().map(opmap::row_json).collect::<Vec<_>>(),
        "csv": out_dir.join("map.csv").display().to_string(), "json": table_path.display().to_string(), "base": base_desc,
    });
    if other.is_some() {
        rules.add_to(&mut out, &|_| Some(0), &|_, point| json!(point));
    } else {
        add_points(&mut out, &ev.inner.rules, &|point| json!(point));
    }
    Ok(out)
}

/// The fields of ADR 1407 D2 and D4 in the reply of a study's call.
fn add_rules(out: &mut Value, rules: &CaseRules, study: &Study<'_>) {
    let order = |key: &str| study.store.get(key).map(|r| r.index);
    rules.add_to(
        out,
        &order,
        &|index, cond| json!({"index": index, "condition": study.def.conditions[cond].label}),
    );
}

fn run_study(svc: &Service, p: &Value) -> Rpc {
    run_study_with(svc, p, None)
}

fn run_study_with(svc: &Service, p: &Value, source: Option<&dyn EvaluatorSource>) -> Rpc {
    let l = load_study(svc, p)?;
    let cap = svc.config().max_design_evaluations;
    let allowance = opt_usize(p, "max_evaluations")?.unwrap_or(cap).min(cap);
    let log = l.ledger(svc, p, None)?;
    let meshes = l.meshes(source)?;
    let rules = Arc::new(CaseRules::default());
    let other = match source {
        Some(s) => s.evaluator(&l.study_run(svc, meshes.clone(), &rules))?,
        None => None,
    };
    let in_process = l.evaluator(svc, meshes).with_rules(rules.clone());
    let ev: &dyn Evaluator = other.as_deref().unwrap_or(&in_process);
    let store = l.store(true)?;
    let mut study = Study::new(l.def.clone(), store, ev).map_err(bad)?;
    study.allowance = Some(allowance);
    let logged = log.as_ref().map_or(Ok(0), |t| t.attach(&mut study, false))?;
    let state = match study.run(&l.meta.method) {
        Ok(_) => "complete",
        Err(Stop::Interrupted) => "interrupted",
        Err(e) => return Err(stop_error(e)),
    };
    let mut out = summary(&study);
    add_rules(&mut out, &rules, &study);
    out["state"] = json!(state);
    out["evaluations_run"] = json!(study.evaluated);
    out["limit"] = json!(allowance);
    if let Some(t) = &log {
        out["design_ledger"] = t.reply(logged + study.evaluated * l.def.conditions.len());
    }
    Ok(out)
}

fn evaluate(svc: &Service, p: &Value) -> Rpc {
    evaluate_with(svc, p, None)
}

fn evaluate_with(svc: &Service, p: &Value, source: Option<&dyn EvaluatorSource>) -> Rpc {
    let l = load_study(svc, p)?;
    let x = l.x_from(p)?;
    let log = l.ledger(svc, p, None)?;
    let meshes = l.meshes(source)?;
    let rules = Arc::new(CaseRules::default());
    let other = match source {
        Some(s) => s.evaluator(&l.study_run(svc, meshes.clone(), &rules))?,
        None => None,
    };
    let in_process = l.evaluator(svc, meshes).with_rules(rules.clone());
    let ev: &dyn Evaluator = other.as_deref().unwrap_or(&in_process);
    let store = l.store(true)?;
    let mut study = Study::new(l.def.clone(), store, ev).map_err(bad)?;
    let cap = svc.config().max_design_evaluations;
    study.allowance = Some(cap);
    let logged = log.as_ref().map_or(Ok(0), |t| t.attach(&mut study, false))?;
    let pos = study.eval_points(&[x], "evaluated").map_err(stop_error)?;
    let mut out = record_json(&study, pos[0]);
    add_rules(&mut out, &rules, &study);
    out["evaluations_run"] = json!(study.evaluated);
    out["cached"] = json!(study.evaluated == 0);
    if let Some(t) = &log {
        out["design_ledger"] = t.reply(logged + study.evaluated * l.def.conditions.len());
    }
    Ok(out)
}

fn record(svc: &Service, p: &Value) -> Rpc {
    let l = load_study(svc, p)?;
    let x = l.x_from(p)?;
    let mut conditions = Vec::new();
    let one = |label: &str, o: &Value, at: &str| -> Rpc<CondResult> {
        let m = o
            .get("metrics")
            .and_then(Value::as_object)
            .ok_or_else(|| bad(format!("{at}.metrics: expected an object {{metric name: number}}")))?;
        let mut metrics = BTreeMap::new();
        for (k, v) in m {
            if k.is_empty() {
                return Err(bad(format!("{at}.metrics: empty metric name")));
            }
            let x = v
                .as_f64()
                .filter(|x| x.is_finite())
                .ok_or_else(|| bad(format!("{at}.metrics.{k}: expected a finite number")))?;
            metrics.insert(k.clone(), x);
        }
        let ok = opt_bool(o, "ok", true)?;
        Ok(if ok {
            let mut r = CondResult::success(label, metrics);
            r.status = "recorded".into();
            r
        } else {
            CondResult::failure(
                label,
                "failed",
                o.get("message").and_then(Value::as_str).unwrap_or("recorded as failed"),
            )
        })
    };
    if let Some(cs) = p.get("conditions").and_then(Value::as_array) {
        if cs.len() != l.def.conditions.len() {
            return Err(bad(format!(
                "conditions: {} results for {} study conditions",
                cs.len(),
                l.def.conditions.len()
            )));
        }
        for (i, (c, def)) in cs.iter().zip(&l.def.conditions).enumerate() {
            if let Some(lab) = c.get("label").and_then(Value::as_str) {
                if lab != def.label {
                    return Err(bad(format!(
                        "conditions[{i}].label: expected '{}', got '{lab}'",
                        def.label
                    )));
                }
            }
            conditions.push(one(&def.label, c, &format!("conditions[{i}]"))?);
        }
    } else if l.def.conditions.len() == 1 {
        conditions.push(one(&l.def.conditions[0].label, p, "arguments")?);
    } else {
        return Err(bad(format!(
            "conditions: the study has {} operating conditions; give 'conditions' with one {{label, metrics}} each",
            l.def.conditions.len()
        )));
    }
    let log = l.ledger(svc, p, Some(&conditions))?;
    let ev = NoEval;
    let store = l.store(true)?;
    let mut study = Study::new(l.def.clone(), store, &ev).map_err(bad)?;
    let note = opt_str(p, "note")?.unwrap_or("");
    let logged = log.as_ref().map_or(Ok(0), |t| t.attach(&mut study, true))?;
    let idx = study.record(&x, conditions, note).map_err(bad)?;
    let mut out = record_json(&study, idx);
    out["recorded"] = json!(true);
    if let Some(t) = &log {
        out["design_ledger"] = t.reply(logged + l.def.conditions.len());
    }
    Ok(out)
}

fn find_record(study: &Study<'_>, l: &Loaded, p: &Value) -> Rpc<usize> {
    if let Some(i) = opt_usize(p, "index")? {
        return if i < study.store.records().len() {
            Ok(i)
        } else {
            Err(bad(format!(
                "index {i}: the study has {} records",
                study.store.records().len()
            )))
        };
    }
    let x = l.x_from(p)?;
    let key = super::store::key_of(&x);
    study
        .store
        .records()
        .iter()
        .position(|r| r.key == key)
        .ok_or_else(|| bad("params: no stored evaluation for these exact parameter values"))
}

fn get_metrics(svc: &Service, p: &Value) -> Rpc {
    if let Some(m) = opt_str(p, "map_dir")? {
        let dir = svc.sandbox_path(m)?;
        let file = dir.join("map.json");
        let text =
            std::fs::read_to_string(&file).map_err(|e| bad(format!("map_dir: cannot read {}: {e}", file.display())))?;
        let v: Value = serde_json::from_str(&text).map_err(|e| bad(format!("{}: not JSON: {e}", file.display())))?;
        return Ok(v);
    }
    let l = load_study(svc, p)?;
    let ev = NoEval;
    let store = l.store(false)?;
    let study = Study::new(l.def.clone(), store, &ev).map_err(bad)?;
    let pos = find_record(&study, &l, p)?;
    Ok(record_json(&study, pos))
}

fn compare(svc: &Service, p: &Value) -> Rpc {
    let l = load_study(svc, p)?;
    let ev = NoEval;
    let store = l.store(false)?;
    let study = Study::new(l.def.clone(), store, &ev).map_err(bad)?;
    let mut positions = Vec::new();
    if let Some(idx) = p.get("indices").and_then(Value::as_array) {
        for (k, v) in idx.iter().enumerate() {
            let i = v
                .as_u64()
                .ok_or_else(|| bad(format!("indices[{k}]: expected a non-negative integer")))?
                as usize;
            if i >= study.store.records().len() {
                return Err(bad(format!("indices[{k}]: record {i} does not exist")));
            }
            positions.push(i);
        }
    } else if let Some(list) = p.get("candidates").and_then(Value::as_array) {
        for (k, c) in list.iter().enumerate() {
            let q = json!({"dir": p["dir"], "params": c});
            positions.push(find_record(&study, &l, &q).map_err(|e| bad(format!("candidates[{k}]: {}", e.message)))?);
        }
    } else {
        return Err(bad(
            "give 'indices' (record numbers) or 'candidates' (parameter objects)",
        ));
    }
    if positions.len() < 2 {
        return Err(bad("compare at least two records"));
    }
    let recs = study.store.records();
    let metric_names: Vec<String> = {
        let mut s = std::collections::BTreeSet::new();
        for &i in &positions {
            for c in &recs[i].conditions {
                s.extend(c.metrics.keys().cloned());
            }
        }
        s.into_iter().collect()
    };
    let mut rows = Vec::new();
    for &i in &positions {
        rows.push(record_json(&study, i));
    }
    // exact differences of every metric of every condition relative to the first record
    let first = &recs[positions[0]];
    let mut diffs = Vec::new();
    for &i in &positions[1..] {
        let mut d = Map::new();
        for (c0, c1) in first.conditions.iter().zip(&recs[i].conditions) {
            for m in &metric_names {
                if let (Some(a), Some(b)) = (c0.metrics.get(m), c1.metrics.get(m)) {
                    d.insert(format!("{}.{m}", c0.label), json!(b - a));
                }
            }
        }
        diffs.push(json!({"index": recs[i].index, "minus_first": d}));
    }
    // ranking by the scalar objective with the feasibility rules
    let mut order: Vec<usize> = (0..positions.len()).collect();
    let fits: Vec<_> = positions.iter().map(|&i| study.fitness_of(&recs[i])).collect();
    order.sort_by(|&a, &b| {
        if fits[a].better(&fits[b]) {
            std::cmp::Ordering::Less
        } else if fits[b].better(&fits[a]) {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Equal
        }
    });
    Ok(json!({
        "records": rows, "differences": diffs,
        "ranking": order.iter().map(|&k| recs[positions[k]].index).collect::<Vec<_>>(),
        "metrics": metric_names,
    }))
}

fn propose(svc: &Service, p: &Value) -> Rpc {
    let l = load_study(svc, p)?;
    let ev = NoEval;
    let store = l.store(false)?;
    let mut study = Study::new(l.def.clone(), store, &ev).map_err(bad)?;
    let out = match study.propose(&l.meta.method).map_err(bad)? {
        Proposal::Complete => json!({"complete": true, "candidates": [], "evaluations": study.store.records().len()}),
        Proposal::Next(points) => json!({
            "complete": false,
            "candidates": points.iter().map(|x| params_obj(&l.def, x)).collect::<Vec<_>>(),
            "evaluations": study.store.records().len(),
            "method": method_json(&l.meta.method),
        }),
    };
    Ok(out)
}

fn list_study(svc: &Service, p: &Value) -> Rpc {
    let l = load_study(svc, p)?;
    let ev = NoEval;
    let store = l.store(false)?;
    let study = Study::new(l.def.clone(), store, &ev).map_err(bad)?;
    let mut out = summary(&study);
    let text = std::fs::read_to_string(l.dir.join("study.json")).unwrap_or_default();
    out["definition"] = serde_json::from_str(&text).unwrap_or(Value::Null);
    out["signature"] = json!(l.sig);
    Ok(out)
}

// ---------------------------------------------------------------- wave 46D (ADR 0121): design ledger

fn ledger_at(svc: &Service, p: &Value) -> Rpc<ledger::Ledger> {
    Ok(ledger::Ledger::new(&svc.sandbox_path(str_arg(p, "ledger")?)?))
}

fn read_ledger(svc: &Service, p: &Value) -> Rpc<(ledger::Ledger, ledger::Contents)> {
    let l = ledger_at(svc, p)?;
    if !l.path().exists() {
        return Err(bad(format!(
            "ledger: no ledger at {}; append an entry first",
            l.path().display()
        )));
    }
    let c = l.read().map_err(|e| RpcError::new(code::INTERNAL, e))?;
    Ok((l, c))
}

fn ledger_append(svc: &Service, p: &Value) -> Rpc {
    let l = ledger_at(svc, p)?;
    let s = |k: &str, default: &str| -> Rpc<String> { Ok(opt_str(p, k)?.unwrap_or(default).to_string()) };
    let verdict = str_arg(p, "verdict")?;
    let fidelity = str_arg(p, "fidelity")?;
    let e = ledger::Entry {
        kind: s("kind", "evaluation")?,
        study: s("study", "")?,
        variant: s("variant", "")?,
        params: ledger::quantities_from(p.get("params").unwrap_or(&Value::Null), "params").map_err(bad)?,
        evaluator: str_arg(p, "evaluator")?.to_string(),
        evaluator_version: str_arg(p, "evaluator_version")?.to_string(),
        solver_version: s("solver_version", "")?,
        geometry_hash: s("geometry_hash", "")?,
        settings: p.get("settings").cloned().unwrap_or(Value::Null),
        metrics: ledger::quantities_from(p.get("metrics").unwrap_or(&Value::Null), "metrics").map_err(bad)?,
        verdict: ledger::Verdict::parse(verdict).ok_or_else(|| {
            bad(format!(
                "verdict: '{verdict}' is not ok, diverged, constraint_rejected or not_evaluated"
            ))
        })?,
        reason: s("reason", "")?,
        fidelity: ledger::Fidelity::parse(fidelity)
            .ok_or_else(|| bad(format!("fidelity: '{fidelity}' is not analytic, reduced_order or cfd")))?,
        recorded_at_ms: 0,
        wall_s: match p.get("wall_s") {
            None | Some(Value::Null) => None,
            Some(v) => Some(f64_of(v, "wall_s")?),
        },
        seed: match p.get("seed") {
            None | Some(Value::Null) => None,
            Some(v) => Some(v.as_u64().ok_or_else(|| bad("seed: expected a non-negative integer"))?),
        },
        provenance: p.get("provenance").cloned().unwrap_or(Value::Null),
        ..Default::default()
    };
    e.validate().map_err(bad)?;
    l.append(&[e]).map_err(|m| RpcError::new(code::INTERNAL, m))?;
    // shortcut: the index assumes no other writer between the append and this read (single-writer ledger, ADR 0121)
    let n = l.read().map_err(|m| RpcError::new(code::INTERNAL, m))?.entries.len();
    Ok(json!({"ledger": l.path().display().to_string(), "index": n - 1, "entries": n}))
}

fn ledger_filter(p: &Value) -> Rpc<ledger::Filter> {
    Ok(ledger::Filter {
        kind: opt_str(p, "kind")?.map(str::to_string),
        verdict: match opt_str(p, "verdict")? {
            None => None,
            Some(v) => Some(ledger::Verdict::parse(v).ok_or_else(|| bad(format!("verdict: '{v}' is unknown")))?),
        },
        study: opt_str(p, "study")?.map(str::to_string),
        evaluator: opt_str(p, "evaluator")?.map(str::to_string),
        fidelity: match opt_str(p, "fidelity")? {
            None => None,
            Some(v) => Some(ledger::Fidelity::parse(v).ok_or_else(|| bad(format!("fidelity: '{v}' is unknown")))?),
        },
        ..Default::default()
    })
}

fn sense_of(o: &Value, at: &str) -> Rpc<(String, Sense)> {
    let metric = o
        .get("metric")
        .and_then(Value::as_str)
        .ok_or_else(|| bad(format!("{at}.metric: missing")))?;
    let sense = match o.get("sense").and_then(Value::as_str).unwrap_or("min") {
        "min" => Sense::Min,
        "max" => Sense::Max,
        other => return Err(bad(format!("{at}.sense: '{other}' is not min or max"))),
    };
    Ok((metric.to_string(), sense))
}

fn ledger_query(svc: &Service, p: &Value) -> Rpc {
    let (l, c) = read_ledger(svc, p)?;
    let idx = ledger_filter(p)?.apply(&c.entries);
    let offset = opt_usize(p, "offset")?.unwrap_or(0);
    let lim = opt_usize(p, "limit")?.unwrap_or(100).min(1000);
    let mut out = json!({
        "ledger": l.path().display().to_string(), "total": c.entries.len(), "matched": idx.len(), "offset": offset,
        "skipped_lines": c.skipped.iter().map(|s| json!({"line": s.line, "reason": s.reason})).collect::<Vec<_>>(),
        "entries": idx.iter().skip(offset).take(lim).map(|&i| ledger::indexed_json(i, &c.entries[i])).collect::<Vec<_>>(),
    });
    if let Some(objs) = p.get("pareto") {
        let list = objs
            .as_array()
            .ok_or_else(|| bad("pareto: expected a list of {metric, sense}"))?;
        let objs = list
            .iter()
            .enumerate()
            .map(|(i, o)| sense_of(o, &format!("pareto[{i}]")))
            .collect::<Rpc<Vec<_>>>()?;
        out["pareto"] = json!(ledger::pareto_front(&c.entries, &idx, &objs).map_err(bad)?);
    }
    if let Some(b) = p.get("best") {
        let (metric, sense) = sense_of(b, "best")?;
        let (best, trace) = ledger::best_so_far(&c.entries, &idx, &metric, sense).map_err(bad)?;
        out["best"] = json!({
            "index": best, "entry": best.map(|i| ledger::indexed_json(i, &c.entries[i])),
            "trace": trace.iter().map(|(i, v)| json!({"index": i, "best": v})).collect::<Vec<_>>(),
        });
    }
    if let Some(name) = opt_str(p, "history")? {
        out["history"] = json!(ledger::history(&c.entries, &idx, name)
            .iter()
            .map(|(i, v, u, verdict)| json!({"index": i, "value": v, "unit": u, "verdict": verdict.as_str()}))
            .collect::<Vec<_>>());
    }
    Ok(out)
}

fn ledger_export(svc: &Service, p: &Value) -> Rpc {
    let (_, c) = read_ledger(svc, p)?;
    let out = svc.sandbox_path(str_arg(p, "out")?)?;
    let idx = ledger_filter(p)?.apply(&c.entries);
    let text = match opt_str(p, "format")?.unwrap_or("csv") {
        "csv" => ledger::to_csv(&c.entries, &idx),
        "json" => {
            serde_json::to_string_pretty(
                &idx.iter()
                    .map(|&i| ledger::indexed_json(i, &c.entries[i]))
                    .collect::<Vec<_>>(),
            )
            .unwrap_or_default()
                + "\n"
        }
        other => return Err(bad(format!("format: '{other}' is not csv or json"))),
    };
    write_text(&out, &text)?;
    Ok(json!({"path": out.display().to_string(), "entries": idx.len()}))
}

fn ledger_rerun_check(svc: &Service, p: &Value) -> Rpc {
    let (_, c) = read_ledger(svc, p)?;
    let i = opt_usize(p, "index")?.ok_or_else(|| bad("index: missing"))?;
    let e = c
        .entries
        .get(i)
        .ok_or_else(|| bad(format!("index {i}: the ledger has {} entries", c.entries.len())))?;
    let new = ledger::quantities_from(p.get("metrics").unwrap_or(&Value::Null), "metrics").map_err(bad)?;
    let verdict = match opt_str(p, "verdict")? {
        None => ledger::Verdict::Ok,
        Some(v) => ledger::Verdict::parse(v).ok_or_else(|| bad(format!("verdict: '{v}' is unknown")))?,
    };
    let tol = |k: &str| -> Rpc<f64> {
        match p.get(k) {
            None | Some(Value::Null) => Ok(0.0),
            Some(v) => f64_of(v, k).and_then(|x| {
                if x >= 0.0 {
                    Ok(x)
                } else {
                    Err(bad(format!("{k}: must be >= 0")))
                }
            }),
        }
    };
    let r = ledger::compare_metrics(e, &new, verdict, tol("rtol")?, tol("atol")?);
    Ok(json!({
        "index": i, "pass": r.pass, "problems": r.problems,
        "metrics": r.metrics.iter().map(|(n, a, b, d, ok)| json!({"name": n, "recorded": a, "new": b, "abs_diff": d, "ok": ok})).collect::<Vec<_>>(),
    }))
}

// ---------------------------------------------------------------- end wave 46D

// ---------------------------------------------------------------- F-339 (ADR 0784): studies of a named evaluator
//
// `uq_study` and `sobol_study` are the handlers of the MCP tools `design_uq` and `design_sobol`. They are not `design.*`
// service methods ([`call`] and the service's method list are unchanged): the MCP server calls them directly. Each parses
// its arguments into the evaluator and the driver's spec, runs `uq::run` or `sensitivity::run` with the ledger, and
// returns the driver's own `result_json`.

use super::fan_rom_eval::{
    FanRomModel, PcFanRomModel, RomCondition, FAN_ROM_MODEL_ID, FAN_ROM_PARAMS, PC_FAN_ROM_MODEL_ID,
};
use super::ledger::Model as _;
use super::sensitivity::{self, SobolSpec};
use super::uq::{self, Dist, Requirement, Sampler, StopRule, UncertainParam, UqSpec};
use rcfd_mesh::fan::SectionFamily;
use rcfd_post::fan_rom::{FanRom, Operating, PcFanEffects, RomFan, RomModel, RomSection, SystemCurve};

/// The evaluator names `design_uq` and `design_sobol` accept: the ADR 0119 reduced-order fan (`rcfd.fan_rom`) and the
/// opt-in compact PC-fan cascade + broadband turbulence model (`rcfd.pc_fan_rom`).
pub const STUDY_EVALUATORS: [&str; 2] = [FAN_ROM_MODEL_ID, PC_FAN_ROM_MODEL_ID];

/// The members of the object at `at`; a value that is not an object and a key outside `allowed` are refused with the place.
pub(super) fn object_at<'a>(v: Option<&'a Value>, at: &str, allowed: &[&str]) -> Rpc<&'a Map<String, Value>> {
    let o = v
        .and_then(Value::as_object)
        .ok_or_else(|| bad(format!("{at}: expected an object")))?;
    if let Some(k) = o.keys().find(|k| !allowed.contains(&k.as_str())) {
        return Err(bad(format!("{at}.{k}: unknown key ({})", allowed.join(", "))));
    }
    Ok(o)
}

fn number_at(o: &Map<String, Value>, key: &str, at: &str) -> Rpc<f64> {
    f64_of(o.get(key).unwrap_or(&Value::Null), &format!("{at}.{key}"))
}

fn count_at(o: &Map<String, Value>, key: &str, at: &str, min: usize) -> Rpc<usize> {
    o.get(key)
        .and_then(Value::as_u64)
        .map(|x| x as usize)
        .filter(|x| *x >= min)
        .ok_or_else(|| bad(format!("{at}.{key}: expected an integer >= {min}")))
}

/// A truncation bound of a normal distribution: absent, `null` or the strings `-inf` / `inf` (as `Dist::to_json` writes
/// an infinite bound) give `open`.
fn bound_at(o: &Map<String, Value>, key: &str, at: &str, open: f64) -> Rpc<f64> {
    match o.get(key) {
        None | Some(Value::Null) => Ok(open),
        Some(Value::String(s)) if s == "-inf" => Ok(f64::NEG_INFINITY),
        Some(Value::String(s)) if s == "inf" => Ok(f64::INFINITY),
        Some(v) => f64_of(v, &format!("{at}.{key}")),
    }
}

/// The reduced-order fan evaluator from `evaluator_settings`: `fan` ([`RomFan`]), `model` (optional; absent keys keep
/// [`RomModel::default`]) and `condition` ([`RomCondition`]), every number in the unit of the Rust field of its name.
fn fan_rom_model(v: Option<&Value>) -> Rpc<FanRomModel> {
    let at = "evaluator_settings";
    let s = object_at(v, at, &["fan", "model", "condition"])?;
    let fat = format!("{at}.fan");
    let f = object_at(
        s.get("fan"),
        &fat,
        &["n_blades", "r_hub", "r_tip", "tip_gap", "family", "sections"],
    )?;
    let family = match f.get("family").and_then(Value::as_str) {
        Some("naca4") => SectionFamily::Naca4,
        Some("circular_arc") => SectionFamily::CircularArc,
        _ => return Err(bad(format!("{fat}.family: expected naca4 or circular_arc"))),
    };
    let list = f
        .get("sections")
        .and_then(Value::as_array)
        .ok_or_else(|| bad(format!("{fat}.sections: expected a list of sections")))?;
    let mut sections = Vec::with_capacity(list.len());
    for (i, sv) in list.iter().enumerate() {
        let sat = format!("{fat}.sections[{i}]");
        let o = object_at(Some(sv), &sat, &["radius", "chord", "stagger", "camber", "camber_pos"])?;
        sections.push(RomSection {
            radius: number_at(o, "radius", &sat)?,
            chord: number_at(o, "chord", &sat)?,
            stagger: number_at(o, "stagger", &sat)?,
            camber: number_at(o, "camber", &sat)?,
            camber_pos: number_at(o, "camber_pos", &sat)?,
        });
    }
    let fan = RomFan {
        n_blades: count_at(f, "n_blades", &fat, 1)?,
        r_hub: number_at(f, "r_hub", &fat)?,
        r_tip: number_at(f, "r_tip", &fat)?,
        tip_gap: number_at(f, "tip_gap", &fat)?,
        family,
        sections,
    };
    fan.validate().map_err(|e| bad(format!("{fat}.{e}")))?;
    let mat = format!("{at}.model");
    let mut model = RomModel::default();
    if let Some(mv) = s.get("model").filter(|m| !m.is_null()) {
        let m = object_at(
            Some(mv),
            &mat,
            &[
                "n_strips",
                "cl_max",
                "cd_normal",
                "friction",
                "annulus_drag",
                "secondary_drag",
                "tip_cd",
            ],
        )?;
        if m.contains_key("n_strips") {
            model.n_strips = count_at(m, "n_strips", &mat, 1)?;
        }
        if let Some(b) = m.get("friction") {
            model.friction = b
                .as_bool()
                .ok_or_else(|| bad(format!("{mat}.friction: expected true or false")))?;
        }
        for (key, slot) in [
            ("cl_max", &mut model.cl_max),
            ("cd_normal", &mut model.cd_normal),
            ("annulus_drag", &mut model.annulus_drag),
            ("secondary_drag", &mut model.secondary_drag),
            ("tip_cd", &mut model.tip_cd),
        ] {
            if m.contains_key(key) {
                *slot = number_at(m, key, &mat)?;
            }
        }
    }
    FanRom::new(fan.clone(), model).map_err(|e| bad(format!("{mat}.{e}")))?;
    let cat = format!("{at}.condition");
    let c = object_at(
        s.get("condition"),
        &cat,
        &[
            "rpm",
            "rho",
            "nu",
            "system_k",
            "system_l",
            "c0",
            "observer_r",
            "observer_theta",
            "n_scan",
        ],
    )?;
    let cond = RomCondition {
        op: Operating {
            rpm: number_at(c, "rpm", &cat)?,
            rho: number_at(c, "rho", &cat)?,
            nu: number_at(c, "nu", &cat)?,
        },
        system: SystemCurve {
            k: number_at(c, "system_k", &cat)?,
            l: number_at(c, "system_l", &cat)?,
        },
        c0: number_at(c, "c0", &cat)?,
        observer_r: number_at(c, "observer_r", &cat)?,
        observer_theta: number_at(c, "observer_theta", &cat)?,
        n_scan: count_at(c, "n_scan", &cat, 1)?,
    };
    Ok(FanRomModel { fan, model, cond })
}

/// The opt-in PC-fan reduced-order evaluator from `evaluator_settings`: `fan`, optional `model`, `condition` (same schema
/// as `rcfd.fan_rom`), plus optional `effects` (`PcFanEffects` fields; absent keys keep `PcFanEffects::default()`).
fn pc_fan_rom_model(v: Option<&Value>) -> Rpc<PcFanRomModel> {
    let at = "evaluator_settings";
    let s = object_at(v, at, &["fan", "model", "condition", "effects"])?;
    let mut base_obj = Map::new();
    for key in ["fan", "model", "condition"] {
        if let Some(val) = s.get(key) {
            base_obj.insert(key.to_string(), val.clone());
        }
    }
    let base = fan_rom_model(Some(&Value::Object(base_obj)))?;
    let eat = format!("{at}.effects");
    let mut effects = PcFanEffects::default();
    if let Some(ev) = s.get("effects").filter(|e| !e.is_null()) {
        let e = object_at(
            Some(ev),
            &eat,
            &[
                "thickness_ratio",
                "cd_pressure_min",
                "loading_drag",
                "solidity_drag",
                "base_turb_intensity",
                "wake_turb_solidity",
                "tip_turb_intensity",
                "te_noise_k",
                "tip_noise_k",
            ],
        )?;
        for (key, slot) in [
            ("thickness_ratio", &mut effects.thickness_ratio),
            ("cd_pressure_min", &mut effects.cd_pressure_min),
            ("loading_drag", &mut effects.loading_drag),
            ("solidity_drag", &mut effects.solidity_drag),
            ("base_turb_intensity", &mut effects.base_turb_intensity),
            ("wake_turb_solidity", &mut effects.wake_turb_solidity),
            ("tip_turb_intensity", &mut effects.tip_turb_intensity),
            ("te_noise_k", &mut effects.te_noise_k),
            ("tip_noise_k", &mut effects.tip_noise_k),
        ] {
            if e.contains_key(key) {
                *slot = number_at(e, key, &eat)?;
            }
        }
    }
    effects.validate().map_err(|e| bad(format!("{eat}.{e}")))?;
    Ok(PcFanRomModel { base, effects })
}

enum StudyModel {
    FanRom(FanRomModel),
    PcFanRom(PcFanRomModel),
}

impl ledger::Model for StudyModel {
    fn id(&self) -> &str {
        match self {
            StudyModel::FanRom(m) => m.id(),
            StudyModel::PcFanRom(m) => m.id(),
        }
    }
    fn version(&self) -> &str {
        match self {
            StudyModel::FanRom(m) => m.version(),
            StudyModel::PcFanRom(m) => m.version(),
        }
    }
    fn fidelity(&self) -> ledger::Fidelity {
        match self {
            StudyModel::FanRom(m) => m.fidelity(),
            StudyModel::PcFanRom(m) => m.fidelity(),
        }
    }
    fn evaluate(&self, params: &[ledger::Quantity]) -> ledger::Outcome {
        match self {
            StudyModel::FanRom(m) => m.evaluate(params),
            StudyModel::PcFanRom(m) => m.evaluate(params),
        }
    }
}

/// The uncertain inputs `params`: `{name, unit, dist}` with `dist` in the form `Dist::to_json` writes. Each name and unit
/// must be a parameter of the evaluator (`known`), which would otherwise refuse every sample. A key of `dist` that its type
/// does not have is refused (ADR 0793).
fn study_params(p: &Value, known: &[(&str, &str)], evaluator: &str) -> Rpc<Vec<UncertainParam>> {
    let list = p
        .get("params")
        .and_then(Value::as_array)
        .ok_or_else(|| bad("params: expected a list of {name, unit, dist}"))?;
    let mut out = Vec::with_capacity(list.len());
    for (i, v) in list.iter().enumerate() {
        let at = format!("params[{i}]");
        let o = object_at(Some(v), &at, &["name", "unit", "dist"])?;
        let text = |key: &str| -> Rpc<&str> {
            o.get(key)
                .and_then(Value::as_str)
                .ok_or_else(|| bad(format!("{at}.{key}: missing")))
        };
        let (name, unit) = (text("name")?, text("unit")?);
        match known.iter().find(|(n, _)| *n == name) {
            None => {
                return Err(bad(format!(
                    "{at}.name: '{name}' is not a parameter of {evaluator} ({})",
                    known.iter().map(|(n, _)| *n).collect::<Vec<_>>().join(", ")
                )))
            }
            Some((_, u)) if *u != unit => {
                return Err(bad(format!(
                    "{at}.unit: the parameter '{name}' of {evaluator} has the unit '{u}' (got '{unit}')"
                )))
            }
            Some(_) => {}
        }
        let dat = format!("{at}.dist");
        let all = ["type", "lo", "hi", "mean", "sd", "a", "b"];
        let d = object_at(o.get("dist"), &dat, &all)?;
        let kind = d.get("type").and_then(Value::as_str);
        let own: &[&str] = match kind {
            Some("uniform") => &["type", "lo", "hi"],
            Some("normal") => &["type", "mean", "sd", "lo", "hi"],
            Some("beta") => &["type", "a", "b", "lo", "hi"],
            _ => &all, // refused below
        };
        // a key of another type, whatever its value; of several the first in the order of `all`
        if let Some(k) = all.iter().find(|k| d.contains_key(**k) && !own.contains(*k)) {
            return Err(bad(format!(
                "{dat}.{k}: not a key of a {} distribution ({})",
                kind.unwrap_or_default(),
                own.join(", ")
            )));
        }
        let dist = match kind {
            Some("uniform") => Dist::Uniform {
                lo: number_at(d, "lo", &dat)?,
                hi: number_at(d, "hi", &dat)?,
            },
            Some("normal") => Dist::Normal {
                mean: number_at(d, "mean", &dat)?,
                sd: number_at(d, "sd", &dat)?,
                lo: bound_at(d, "lo", &dat, f64::NEG_INFINITY)?,
                hi: bound_at(d, "hi", &dat, f64::INFINITY)?,
            },
            Some("beta") => Dist::Beta {
                a: number_at(d, "a", &dat)?,
                b: number_at(d, "b", &dat)?,
                lo: number_at(d, "lo", &dat)?,
                hi: number_at(d, "hi", &dat)?,
            },
            _ => return Err(bad(format!("{dat}.type: expected uniform, normal or beta"))),
        };
        out.push(UncertainParam {
            name: name.to_string(),
            unit: unit.to_string(),
            dist,
        });
    }
    Ok(out)
}

/// What `design_uq` and `design_sobol` share: the ledger inside the sandbox, the study name, the evaluator and its
/// uncertain inputs, the seed and the worker count.
struct StudyCall {
    ledger: ledger::Ledger,
    name: String,
    model: StudyModel,
    params: Vec<UncertainParam>,
    seed: u64,
    workers: usize,
}

fn study_call(svc: &Service, p: &Value) -> Rpc<StudyCall> {
    let ledger = ledger_at(svc, p)?;
    let name = str_arg(p, "name")?;
    check_name("name", name)?;
    let evaluator = str_arg(p, "evaluator")?;
    let model = match evaluator {
        FAN_ROM_MODEL_ID => StudyModel::FanRom(fan_rom_model(p.get("evaluator_settings"))?),
        PC_FAN_ROM_MODEL_ID => StudyModel::PcFanRom(pc_fan_rom_model(p.get("evaluator_settings"))?),
        _ => {
            return Err(bad(format!(
                "evaluator: '{evaluator}' is not a named evaluator of these studies ({})",
                STUDY_EVALUATORS.join(", ")
            )));
        }
    };
    let params = study_params(p, &FAN_ROM_PARAMS, evaluator)?;
    let seed = match p.get("seed") {
        None | Some(Value::Null) => 1,
        Some(v) => v.as_u64().ok_or_else(|| bad("seed: expected a non-negative integer"))?,
    };
    Ok(StudyCall {
        ledger,
        name: name.to_string(),
        model,
        params,
        seed,
        workers: opt_usize(p, "workers")?.unwrap_or(1),
    })
}

/// The two refusals before a study runs: more evaluations than the service allows one design call, and a ledger that
/// already holds entries of the study `name` (the drivers find their entries by that name).
fn study_guard(svc: &Service, l: &ledger::Ledger, name: &str, evaluations: usize) -> Rpc<()> {
    let cap = svc.config().max_design_evaluations;
    if evaluations > cap {
        return Err(limit(format!(
            "the study asks for {evaluations} evaluations, the limit max_design_evaluations is {cap}"
        )));
    }
    let held = l.read().map_err(|e| RpcError::new(code::INTERNAL, e))?;
    if held.entries.iter().any(|e| e.study == name) {
        return Err(bad(format!(
            "name: the ledger {} already holds entries of the study '{name}'; give another name or another ledger",
            l.path().display()
        )));
    }
    Ok(())
}

fn study_reply(l: &ledger::Ledger, model: &StudyModel, entries: usize, result: Value) -> Value {
    json!({
        "ledger": l.path().display().to_string(), "evaluator": model.id(), "evaluator_version": model.version(),
        "fidelity": model.fidelity().as_str(), "entries_appended": entries, "result": result,
    })
}

/// Handler of the MCP tool `design_uq` (ADR 0784): [`uq::run`] on a named evaluator with the ledger. The reply's `result`
/// is [`uq::result_json`] of the run, unchanged.
pub fn uq_study(svc: &Service, p: &Value) -> Rpc {
    let c = study_call(svc, p)?;
    let sampler = match opt_str(p, "sampler")?.unwrap_or("monte_carlo") {
        "monte_carlo" => Sampler::MonteCarlo,
        "lhs" => Sampler::Lhs,
        other => return Err(bad(format!("sampler: '{other}' is not monte_carlo or lhs"))),
    };
    let s = object_at(
        p.get("stop"),
        "stop",
        &["batch", "min_batches", "max_samples", "se_abs", "se_rel", "metrics"],
    )?;
    let target = |key: &str| -> Rpc<f64> {
        match s.get(key) {
            None | Some(Value::Null) => Ok(0.0),
            Some(v) => f64_of(v, &format!("stop.{key}")),
        }
    };
    let stop = StopRule {
        batch: count_at(s, "batch", "stop", 0)?,
        min_batches: match s.get("min_batches") {
            None | Some(Value::Null) if sampler == Sampler::Lhs => 2,
            None | Some(Value::Null) => 1,
            Some(_) => count_at(s, "min_batches", "stop", 0)?,
        },
        max_samples: count_at(s, "max_samples", "stop", 0)?,
        se_abs: target("se_abs")?,
        se_rel: target("se_rel")?,
        metrics: match s.get("metrics") {
            None | Some(Value::Null) => Vec::new(),
            Some(v) => v
                .as_array()
                .ok_or_else(|| bad("stop.metrics: expected a list of metric names"))?
                .iter()
                .enumerate()
                .map(|(i, m)| {
                    m.as_str()
                        .map(str::to_string)
                        .ok_or_else(|| bad(format!("stop.metrics[{i}]: expected a metric name")))
                })
                .collect::<Rpc<_>>()?,
        },
    };
    let quantiles = match p.get("quantiles") {
        None | Some(Value::Null) => vec![0.05, 0.5, 0.95],
        Some(v) => v
            .as_array()
            .ok_or_else(|| bad("quantiles: expected a list of probabilities"))?
            .iter()
            .enumerate()
            .map(|(i, q)| f64_of(q, &format!("quantiles[{i}]")))
            .collect::<Rpc<_>>()?,
    };
    let confidence = match p.get("confidence") {
        None | Some(Value::Null) => 0.95,
        Some(v) => f64_of(v, "confidence")?,
    };
    let mut requirements = Vec::new();
    if let Some(v) = p.get("requirements").filter(|v| !v.is_null()) {
        let list = v
            .as_array()
            .ok_or_else(|| bad("requirements: expected a list of {metric, cmp, limit}"))?;
        for (i, r) in list.iter().enumerate() {
            let at = format!("requirements[{i}]");
            let o = object_at(Some(r), &at, &["metric", "cmp", "limit"])?;
            requirements.push(Requirement {
                metric: o
                    .get("metric")
                    .and_then(Value::as_str)
                    .ok_or_else(|| bad(format!("{at}.metric: missing")))?
                    .to_string(),
                cmp: match o.get("cmp").and_then(Value::as_str) {
                    Some("<=") => Cmp::Le,
                    Some(">=") => Cmp::Ge,
                    _ => return Err(bad(format!("{at}.cmp: expected <= or >="))),
                },
                limit: number_at(o, "limit", &at)?,
            });
        }
    }
    let spec = UqSpec {
        name: c.name,
        params: c.params,
        sampler,
        seed: c.seed,
        stop,
        quantiles,
        confidence,
        requirements,
        workers: c.workers,
    };
    spec.validate().map_err(bad)?;
    study_guard(svc, &c.ledger, &spec.name, spec.stop.max_samples)?;
    let res = uq::run(&spec, &c.model, Some(&c.ledger)).map_err(|e| RpcError::new(code::INTERNAL, e))?;
    Ok(study_reply(
        &c.ledger,
        &c.model,
        res.n_samples + 1,
        uq::result_json(&spec, &res),
    ))
}

/// Handler of the MCP tool `design_sobol` (ADR 0784): [`sensitivity::run`] on a named evaluator with the ledger. The
/// reply's `result` is [`sensitivity::result_json`] of the run, unchanged.
pub fn sobol_study(svc: &Service, p: &Value) -> Rpc {
    let c = study_call(svc, p)?;
    let n = opt_usize(p, "n")?.ok_or_else(|| bad("n: missing (the rows of the matrices A and B)"))?;
    let spec = SobolSpec {
        name: c.name,
        params: c.params,
        n,
        seed: c.seed,
        workers: c.workers,
    };
    spec.validate().map_err(bad)?;
    // `validate` has refused a product that overflows
    study_guard(svc, &c.ledger, &spec.name, spec.n * (spec.params.len() + 2))?;
    let res = sensitivity::run(&spec, &c.model, Some(&c.ledger)).map_err(|e| RpcError::new(code::INTERNAL, e))?;
    Ok(study_reply(
        &c.ledger,
        &c.model,
        res.n_evaluations + 1,
        sensitivity::result_json(&spec, &res),
    ))
}
