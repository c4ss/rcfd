//! ADR 0968, F-1140: the per-patch refusals of the group 1 checking functions in the feature registry, as conditions of
//! `boundary_conditions` (list `conditions_f1140`), taken from the checks the code makes today. The list and its citations
//! (Y1); the registry's rule against the enforcing function on two seeds per condition (Y2); the turbulence role
//! predicates against `turb::role` (Y3); negative controls (N1p). Helpers copied from `feature_registry_f1110.rs`
//! (ADR 0963), which stays as it is. Each test prints its numbers and `met` or `MISSED` before its one assertion.

use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::features::{eval, Condition, Feature, FeatureRegistry, BUILTIN_REGISTRY};
use rcfd_api::turb::Role;
use rcfd_core::settings::SettingsTree;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::path::PathBuf;

const LIST: &str = "conditions_f1140";
const FEATURE: &str = "boundary_conditions";

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn verdict(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

/// `b` merged into `a` (objects key by key, anything else replaced).
fn merge(a: &Value, b: &Value) -> Value {
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => {
            let mut o = x.clone();
            for (k, v) in y {
                let m = match o.get(k) {
                    Some(old) => merge(old, v),
                    None => v.clone(),
                };
                o.insert(k.clone(), m);
            }
            Value::Object(o)
        }
        _ => b.clone(),
    }
}

fn case_of(seed: &Value) -> Case {
    let tree = SettingsTree::from_json(rcfd_api::schema::case_schema(), seed)
        .unwrap_or_else(|e| panic!("seed {seed} is not valid settings: {e}"));
    Case {
        tree,
        base_dir: PathBuf::from("."),
        sandbox: None,
    }
}

/// The enforcing function of a condition (`check_characteristic`, `check_mixture_cavitation` and `check_extensions`
/// through the `check` of their module).
fn enforcing(c: &Condition, case: &Case) -> Vec<Diagnostic> {
    match c.enforced_by.as_str() {
        "turb.rs::check" => rcfd_api::turb::check(case),
        "comp.rs::check" | "comp.rs::check_characteristic" => rcfd_api::comp::check(case),
        "vd.rs::check" => rcfd_api::vd::check(case),
        "vof.rs::check" | "vof.rs::check_mixture_cavitation" | "vof.rs::check_extensions" => rcfd_api::vof::check(case),
        "electric.rs::check" => rcfd_api::electric::check(case),
        "radiation.rs::check" => rcfd_api::radiation::check(case),
        other => panic!("no enforcing function for {other}"),
    }
}

/// The functions D2 cites.
const CITED: [&str; 9] = [
    "turb.rs::check",
    "comp.rs::check",
    "comp.rs::check_characteristic",
    "vd.rs::check",
    "vof.rs::check",
    "vof.rs::check_mixture_cavitation",
    "vof.rs::check_extensions",
    "electric.rs::check",
    "radiation.rs::check",
];

/// A seeded pair: the condition id, the case where it is violated, the case where it holds, the diagnostic path and a
/// fragment of the code's message.
struct Seed {
    id: String,
    fire: Value,
    hold: Value,
    path: String,
    fragment: &'static str,
}

fn sd(id: &str, base: &Value, fire: Value, hold: Value, path: &str, fragment: &'static str) -> Seed {
    Seed {
        id: id.to_string(),
        fire: merge(base, &fire),
        hold: merge(base, &hold),
        path: path.to_string(),
        fragment,
    }
}

/// Settings with the one boundary entry `b`.
fn b(entry: Value) -> Value {
    json!({"boundaries": {"b": entry}})
}

fn seeds() -> Vec<Seed> {
    let tm = |m: &str, alg: &str| json!({"turbulence": {"model": m}, "solver": {"algorithm": alg}});
    let ke = tm("k_epsilon", "simple");
    let sst = tm("k_omega_sst", "simple");
    let rsm = tm("rsm", "pimple");
    let lam = json!({});
    let u1 = json!([1.0, 0.0, 0.0]);
    let u0 = json!([0.0, 0.0, 0.0]);
    let co = json!({"solver": {"algorithm": "compressible"}});
    let vd = json!({"fluid": {"density": "ideal_gas"}});
    let mp = json!({"multiphase": {"enabled": true}, "solver": {"algorithm": "pimple"}});
    let tr = "boundaries.b.turbulence";
    let mut v = Vec::new();

    // turbulence (turb.rs::check)
    v.push(sd(
        "bp_tu_laminar_role",
        &lam,
        b(json!({"turbulence": "wall"})),
        b(json!({})),
        tr,
        "the turbulence role of a patch needs a RANS turbulence.model",
    ));
    v.push(sd(
        "bp_tu_freestream",
        &ke,
        b(json!({"turbulence": "freestream", "velocity": "fixed"})),
        b(json!({"turbulence": "freestream", "velocity": "freestream", "velocity_value": u1})),
        tr,
        "turbulence = \"freestream\" needs velocity = \"freestream\"",
    ));
    v.push(sd(
        "bp_tu_rsm_wall",
        &rsm,
        b(json!({})),
        b(json!({"velocity": "zero_gradient"})),
        tr,
        "the Reynolds stress model has no wall treatment",
    ));
    v.push(sd(
        "bp_tu_wall_motion",
        &json!({}),
        merge(&ke, &b(json!({"velocity": "moving_wall"}))),
        merge(&sst, &b(json!({"velocity": "moving_wall"}))),
        "boundaries.b.velocity",
        "moving_wall, shear, partial_slip and marangoni walls are not supported by the turbulence wall treatments",
    ));
    v.push(sd(
        "bp_tu_moving_wall",
        &b(json!({"turbulence": "wall", "velocity": "fixed", "velocity_value": u1})),
        ke.clone(),
        sst.clone(),
        tr,
        "moving walls are not supported by the wall functions",
    ));
    v.push(sd(
        "bp_tu_rsm_inlet",
        &rsm,
        b(json!({"velocity_value": u1})),
        b(json!({"turbulence": "zero_gradient", "velocity_value": u1})),
        tr,
        "the Reynolds stress model has no inlet condition for the stresses",
    ));
    v.push(sd(
        "bp_tu_values_k",
        &ke,
        b(json!({"velocity_value": u1, "turbulence_spec": "values", "k_value": 0.0, "epsilon_value": 1.0})),
        b(json!({"velocity_value": u1, "turbulence_spec": "values", "k_value": 1.0, "epsilon_value": 1.0})),
        "boundaries.b.k_value",
        "turbulence_spec = \"values\" needs a positive k_value",
    ));
    v.push(sd(
        "bp_tu_values_omega",
        &sst,
        b(json!({"velocity_value": u1, "turbulence_spec": "values", "k_value": 1.0, "omega_value": 0.0})),
        b(json!({"velocity_value": u1, "turbulence_spec": "values", "k_value": 1.0, "omega_value": 1.0})),
        "boundaries.b.omega_value",
        "turbulence_spec = \"values\" needs a positive omega_value",
    ));
    v.push(sd(
        "bp_tu_values_epsilon",
        &ke,
        b(json!({"velocity_value": u1, "turbulence_spec": "values", "k_value": 1.0, "epsilon_value": 0.0})),
        b(json!({"velocity_value": u1, "turbulence_spec": "values", "k_value": 1.0, "epsilon_value": 1.0})),
        "boundaries.b.epsilon_value",
        "turbulence_spec = \"values\" needs a positive epsilon_value",
    ));
    v.push(sd(
        "bp_tu_zero_speed",
        &ke,
        b(json!({"turbulence": "inlet", "velocity_value": u0, "turbulence_length": 0.1})),
        b(json!({"turbulence": "inlet", "velocity_value": u1, "turbulence_length": 0.1})),
        "boundaries.b.turbulence_spec",
        "the inlet velocity is zero",
    ));
    v.push(sd(
        "bp_tu_length",
        &ke,
        b(json!({"velocity_value": u1})),
        b(json!({"velocity": "freestream", "velocity_value": u1})),
        "boundaries.b.turbulence_length",
        "needs a positive turbulence_length",
    ));
    v.push(sd(
        "bp_tu_walls",
        &ke,
        b(json!({"velocity": "zero_gradient"})),
        b(json!({})),
        "turbulence.model",
        "at least one wall patch",
    ));
    v.push(sd(
        "bp_tu_k_derived",
        &merge(&ke, &b(json!({}))),
        json!({}),
        json!({"initial": {"velocity": u1}}),
        "turbulence.k_initial",
        "the initial k cannot be derived",
    ));

    // compressible (comp.rs::check, comp.rs::check_characteristic)
    v.push(sd(
        "bp_co_bc_off",
        &b(json!({"compressible_bc": "slip"})),
        json!({"solver": {"algorithm": "simple"}}),
        co.clone(),
        "boundaries.b.compressible_bc",
        "compressible_bc needs solver.algorithm = \"compressible\"",
    ));
    v.push(sd(
        "bp_co_fixed_pressure",
        &co,
        b(json!({"compressible_bc": "fixed", "pressure_value": 0.0, "density_value": 1.0})),
        b(json!({"compressible_bc": "fixed", "pressure_value": 1e5, "density_value": 1.0})),
        "boundaries.b.pressure_value",
        "a fixed compressible state needs a positive static pressure_value",
    ));
    v.push(sd(
        "bp_co_fixed_density",
        &co,
        b(json!({"compressible_bc": "fixed", "pressure_value": 1e5, "density_value": 0.0, "temperature_value": 0.0})),
        b(json!({"compressible_bc": "fixed", "pressure_value": 1e5, "density_value": 0.0, "temperature_value": 300.0})),
        "boundaries.b.density_value",
        "a fixed compressible state needs density_value > 0",
    ));
    v.push(sd(
        "bp_co_total_pressure",
        &co,
        b(json!({"compressible_bc": "total_inlet", "total_pressure_value": 0.0})),
        b(json!({"compressible_bc": "total_inlet", "total_pressure_value": 2e5})),
        "boundaries.b.total_pressure_value",
        "total_inlet needs a positive total pressure",
    ));
    v.push(sd(
        "bp_co_char_pressure",
        &co,
        b(json!({"compressible_bc": "pressure_outlet", "pressure_value": 0.0})),
        b(json!({"compressible_bc": "pressure_outlet", "pressure_value": 1e5})),
        "boundaries.b.pressure_value",
        "(pressure_value)",
    ));
    v.push(sd(
        "bp_co_char_temperature",
        &co,
        b(json!({"compressible_bc": "farfield", "pressure_value": 1e5, "temperature_value": 0.0})),
        b(json!({"compressible_bc": "farfield", "pressure_value": 1e5, "temperature_value": 300.0})),
        "boundaries.b.temperature_value",
        "(temperature_value)",
    ));
    v.push(sd(
        "bp_co_reflection",
        &co,
        b(json!({"compressible_bc": "nonreflecting", "pressure_value": 1e5, "reflection_value": 1.5})),
        b(json!({"compressible_bc": "nonreflecting", "pressure_value": 1e5, "reflection_value": 0.5})),
        "boundaries.b.reflection_value",
        "reflection_value must lie in [0, 1]",
    ));
    v.push(sd(
        "bp_co_mach",
        &co,
        b(json!({"compressible_bc": "farfield", "pressure_value": 1e5, "mach_value": -1.0})),
        b(json!({"compressible_bc": "farfield", "pressure_value": 1e5, "mach_value": 0.5})),
        "boundaries.b.mach_value",
        "mach_value must be >= 0",
    ));
    v.push(sd(
        "bp_co_turbulence_role",
        &co,
        b(json!({"turbulence": "wall"})),
        b(json!({})),
        tr,
        "turbulence roles do not apply to the compressible solver",
    ));
    v.push(sd(
        "bp_co_velocity_expression",
        &co,
        b(json!({"velocity_expression_y": "1"})),
        b(json!({})),
        "boundaries.b.velocity_expression_y",
        "velocity expressions are not used by the compressible solver",
    ));

    // variable density (vd.rs::check)
    v.push(sd(
        "bp_vd_inlet_off",
        &lam,
        b(json!({"inlet": "stagnation"})),
        b(json!({})),
        "boundaries.b.inlet",
        "needs fluid.density = \"ideal_gas\"",
    ));
    v.push(sd(
        "bp_vd_total_pressure_off",
        &b(json!({"total_pressure_value": 1e5})),
        json!({"solver": {"algorithm": "simple"}}),
        co.clone(),
        "boundaries.b.total_pressure_value",
        "needs fluid.density = \"ideal_gas\"",
    ));
    v.push(sd(
        "bp_vd_low_mach",
        &merge(&vd, &b(json!({"inlet": "stagnation", "total_pressure_value": 1e5}))),
        json!({"fluid": {"mode": "low_mach"}}),
        json!({"fluid": {"mode": "compressible"}}),
        "boundaries.b.inlet",
        "stagnation inlets need fluid.mode = \"compressible\"",
    ));
    v.push(sd(
        "bp_vd_stagnation_pressure",
        &vd,
        b(json!({"inlet": "stagnation", "total_pressure_value": 0.0})),
        b(json!({"inlet": "stagnation", "total_pressure_value": 1e5})),
        "boundaries.b.total_pressure_value",
        "a stagnation inlet needs a positive total_pressure_value",
    ));
    v.push(sd(
        "bp_vd_stagnation_temperature",
        &vd,
        b(json!({"inlet": "stagnation", "total_pressure_value": 1e5, "temperature_value": 0.0})),
        b(json!({"inlet": "stagnation", "total_pressure_value": 1e5, "temperature_value": 300.0})),
        "boundaries.b.temperature_value",
        "a stagnation inlet needs a positive total temperature_value",
    ));
    v.push(sd(
        "bp_vd_heat_flux",
        &vd,
        b(json!({"temperature": "heat_flux"})),
        b(json!({"temperature": "fixed"})),
        "boundaries.b.temperature",
        "heat_flux boundaries are not supported",
    ));
    v.push(sd(
        "bp_vd_turbulence_role",
        &vd,
        b(json!({"turbulence": "wall"})),
        b(json!({})),
        tr,
        "turbulence roles do not apply to the variable-density solver",
    ));

    // multiphase (vof.rs::check, check_mixture_cavitation, check_extensions)
    v.push(sd(
        "bp_mp_velocity",
        &mp,
        b(json!({"velocity": "partial_slip"})),
        b(json!({"velocity": "zero_gradient"})),
        "boundaries.b.velocity",
        "is not supported with multiphase.enabled",
    ));
    v.push(sd(
        "bp_mp_pressure",
        &mp,
        b(json!({"pressure": "freestream"})),
        b(json!({"pressure": "fixed"})),
        "boundaries.b.pressure",
        "is not supported with multiphase.enabled; use fixed",
    ));
    v.push(sd(
        "bp_mp_cavitation_patch",
        &merge(&mp, &json!({"multiphase": {"cavitation": {"model": "schnerr_sauer"}}})),
        b(json!({"pressure": "zero_gradient"})),
        b(json!({"pressure": "fixed"})),
        "multiphase.cavitation.model",
        "cavitation creates volume",
    ));
    v.push(sd(
        "bp_mp_mass_transfer_patch",
        &merge(&mp, &json!({"multiphase": {"mass_transfer": {"model": "lee"}}})),
        b(json!({})),
        b(json!({"pressure": "fixed"})),
        "multiphase.mass_transfer.model",
        "mass transfer creates volume",
    ));
    v.push(sd(
        "bp_mp_wave_inlet",
        &merge(&mp, &json!({"multiphase": {"waves": {"inlet_patch": "inlet"}}})),
        b(json!({})),
        json!({"boundaries": {"inlet": {}}}),
        "multiphase.waves.inlet_patch",
        "no boundary named",
    ));

    // electric (electric.rs::check)
    v.push(sd(
        "bp_el_off",
        &b(json!({"electric": "potential", "electric_potential": 0.0})),
        json!({}),
        json!({"sources": {"s": {"type": "lorentz", "potential": "solve"}}}),
        "boundaries.b.electric",
        "only used with electric.enabled = true",
    ));
    v.push(sd(
        "bp_el_potential",
        &json!({"electric": {"enabled": true}}),
        b(json!({"electric": "current", "electric_current": 1.0})),
        b(json!({"electric": "potential", "electric_potential": 0.0})),
        "electric",
        "no boundary has electric = \"potential\"",
    ));

    // radiation (radiation.rs::check)
    v.push(sd(
        "bp_ra_emissivity",
        &json!({"radiation": {"model": "p1"}}),
        b(json!({"emissivity": 0.0})),
        b(json!({"emissivity": 0.5})),
        "boundaries.b.emissivity",
        "must be in (0, 1]",
    ));
    v
}

/// The registered ids of ADR 0968 D2, in its order.
fn registered_ids() -> Vec<String> {
    [
        "bp_tu_laminar_role",
        "bp_tu_freestream",
        "bp_tu_rsm_wall",
        "bp_tu_wall_motion",
        "bp_tu_moving_wall",
        "bp_tu_rsm_inlet",
        "bp_tu_values_k",
        "bp_tu_values_omega",
        "bp_tu_values_epsilon",
        "bp_tu_zero_speed",
        "bp_tu_length",
        "bp_tu_walls",
        "bp_tu_k_derived",
        "bp_co_bc_off",
        "bp_co_fixed_pressure",
        "bp_co_fixed_density",
        "bp_co_total_pressure",
        "bp_co_char_pressure",
        "bp_co_char_temperature",
        "bp_co_reflection",
        "bp_co_mach",
        "bp_co_turbulence_role",
        "bp_co_velocity_expression",
        "bp_vd_inlet_off",
        "bp_vd_total_pressure_off",
        "bp_vd_low_mach",
        "bp_vd_stagnation_pressure",
        "bp_vd_stagnation_temperature",
        "bp_vd_heat_flux",
        "bp_vd_turbulence_role",
        "bp_mp_velocity",
        "bp_mp_pressure",
        "bp_mp_cavitation_patch",
        "bp_mp_mass_transfer_patch",
        "bp_mp_wave_inlet",
        "bp_el_off",
        "bp_el_potential",
        "bp_ra_emissivity",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect()
}

/// The feature and the condition (with its kind) of an id.
fn condition<'a>(reg: &'a FeatureRegistry, id: &str) -> Option<(&'a Feature, &'static str, &'a Condition)> {
    for f in &reg.features {
        for (kind, list) in [("requires", &f.requires), ("conflicts", &f.conflicts)] {
            if let Some(c) = list.iter().find(|c| c.id.as_deref() == Some(id)) {
                return Some((f, kind, c));
            }
        }
    }
    None
}

/// Whether a registry holding only this feature with only this condition reports a violation.
fn registry_fires(f: &Feature, kind: &str, c: &Condition, settings: &Value) -> bool {
    let mut one = f.clone();
    one.requires.clear();
    one.conflicts.clear();
    if kind == "requires" {
        one.requires.push(c.clone());
    } else {
        one.conflicts.push(c.clone());
    }
    let reg = FeatureRegistry {
        features: vec![one],
        not_features: Vec::new(),
    };
    !reg.violations(settings, None).is_empty()
}

/// Agreement of the registry and the enforcing function on both seeds of a condition: (seeds that agree, detail).
fn compare(reg: &FeatureRegistry, s: &Seed) -> (usize, String) {
    let Some((f, kind, c)) = condition(reg, &s.id) else {
        return (0, format!("{}: not in the registry", s.id));
    };
    let mut agree = 0;
    let mut detail = Vec::new();
    for (name, seed) in [("violating", &s.fire), ("holding", &s.hold)] {
        let case = case_of(seed);
        let settings = case.tree.to_json();
        let on = FeatureRegistry::is_on(f, &settings);
        let reg_fires = on && registry_fires(f, kind, c, &settings);
        let refuses = enforcing(c, &case)
            .iter()
            .any(|d| d.path == s.path && d.message.contains(s.fragment));
        let expected = name == "violating";
        let ok = on && reg_fires == refuses && refuses == expected;
        agree += usize::from(ok);
        detail.push(format!(
            "{name}: on {on}, registry {reg_fires}, check {refuses}{}",
            if ok { "" } else { " DIFFER" }
        ));
    }
    (agree, detail.join("; "))
}

#[test]
fn y1_conditions_listed_merged_and_cited() {
    let reg = FeatureRegistry::builtin();
    let mut problems = Vec::new();
    let raw: Value = serde_json::from_str(BUILTIN_REGISTRY).expect("registry JSON");
    let listed: Vec<String> = raw[LIST]
        .as_array()
        .map(|l| l.iter().filter_map(|c| c["id"].as_str().map(String::from)).collect())
        .unwrap_or_default();
    let listed_set: BTreeSet<String> = listed.iter().cloned().collect();
    let registered: BTreeSet<String> = registered_ids().into_iter().collect();
    for i in listed_set.symmetric_difference(&registered) {
        problems.push(format!("condition {i} is not both listed and registered"));
    }
    let mut merged = 0;
    match reg.feature(FEATURE) {
        None => problems.push(format!("no feature {FEATURE}")),
        Some(f) => {
            for c in f.requires.iter().chain(&f.conflicts) {
                let Some(id) = c.id.as_deref() else { continue };
                if !listed_set.contains(id) {
                    continue;
                }
                merged += 1;
                if !CITED.contains(&c.enforced_by.as_str()) {
                    problems.push(format!("{id}: enforced_by {} is not a cited function", c.enforced_by));
                }
            }
        }
    }
    let seeded: BTreeSet<String> = seeds().iter().map(|s| s.id.clone()).collect();
    for i in registered.symmetric_difference(&seeded) {
        problems.push(format!("condition {i} is not both registered and seeded"));
    }
    problems.extend(reg.schema_problems());
    problems.extend(reg.reference_problems(&repo_root()));
    for p in &problems {
        println!("Y1 problem: {p}");
    }
    let ok = listed.len() == 38 && registered.len() == 38 && merged == 38 && problems.is_empty();
    println!(
        "Y1: {} conditions listed (limit 38), {merged} merged into {FEATURE} (limit 38), problems {} (limit 0): {}",
        listed.len(),
        problems.len(),
        verdict(ok)
    );
    assert!(ok);
}

#[test]
#[ignore = "known miss (ADR 0968 amendment 1): the bp_co_mach violating seed is refused by the schema; 40 of 40 seeds agreed before the panic"]
fn y2_registry_fires_exactly_where_the_check_refuses_known_miss() {
    let reg = FeatureRegistry::builtin();
    let all = seeds();
    let mut agree = 0;
    let mut per: std::collections::BTreeMap<String, usize> = Default::default();
    for s in &all {
        let (n, detail) = compare(&reg, s);
        agree += n;
        *per.entry(s.id.clone()).or_default() += 2;
        println!("Y2 {}: {n} of 2 ({detail})", s.id);
    }
    let total = 2 * all.len();
    let ok = agree == total && total == 76 && per.len() == 38 && per.values().all(|n| *n == 2);
    println!(
        "Y2: {agree} of {total} seeds agree over {} conditions (limit 76 of 76): {}",
        per.len(),
        verdict(ok)
    );
    assert!(ok);
}

/// ADR 0968 amendment 1: Y2 on the 37 conditions other than `bp_co_mach`, whose violating seed the schema refuses.
#[test]
fn y2a_registry_fires_on_the_seeds_the_schema_holds() {
    let reg = FeatureRegistry::builtin();
    let all: Vec<Seed> = seeds().into_iter().filter(|s| s.id != "bp_co_mach").collect();
    let mut agree = 0;
    let mut per: std::collections::BTreeMap<String, usize> = Default::default();
    for s in &all {
        let (n, detail) = compare(&reg, s);
        agree += n;
        *per.entry(s.id.clone()).or_default() += 2;
        println!("Y2a {}: {n} of 2 ({detail})", s.id);
    }
    let total = 2 * all.len();
    let ok = agree == total && total == 74 && per.len() == 37 && per.values().all(|n| *n == 2);
    println!(
        "Y2a: {agree} of {total} seeds agree over {} conditions (limit 74 of 74): {}",
        per.len(),
        verdict(ok)
    );
    assert!(ok);
}

/// The `where` of the first count over `boundaries` in a condition.
fn boundaries_where(c: &Value) -> Option<Value> {
    match c {
        Value::Object(o) => {
            if o.get("count").and_then(Value::as_str) == Some("boundaries") {
                return o.get("where").cloned();
            }
            o.values().find_map(boundaries_where)
        }
        Value::Array(a) => a.iter().find_map(boundaries_where),
        _ => None,
    }
}

#[test]
fn y3_role_predicates_agree_with_turb_role() {
    let reg = FeatureRegistry::builtin();
    let pred = |id: &str| -> Value {
        let (_, _, c) = condition(&reg, id).unwrap_or_else(|| panic!("{id} not in the registry"));
        let w = boundaries_where(&c.when).unwrap_or_else(|| panic!("{id} has no count over boundaries"));
        json!({"count": "boundaries", "where": w, "op": "gt", "value": 0})
    };
    let (wall, inlet) = (pred("bp_tu_rsm_wall"), pred("bp_tu_rsm_inlet"));
    let values = [
        json!({"velocity_value": [0.0, 0.0, 0.0]}),
        json!({"velocity_value": [1.0, 0.0, 0.0]}),
        json!({"velocity_value": [0.0, 0.0, 0.0], "velocity_expression_x": "1"}),
    ];
    let bcs = [
        json!({"bc_kind": "none"}),
        json!({"bc_kind": "mass_flow", "mass_flow_value": 0.0}),
        json!({"bc_kind": "mass_flow", "mass_flow_value": 1.0}),
        json!({"bc_kind": "total_pressure_inlet"}),
        json!({"bc_kind": "outflow"}),
    ];
    let (mut n, mut agree) = (0, 0);
    for t in ["auto", "wall", "inlet", "zero_gradient", "freestream"] {
        for vel in ["fixed", "zero_gradient", "freestream", "moving_wall"] {
            for val in &values {
                for bc in &bcs {
                    for m in ["k_epsilon", "spalart_allmaras", "smagorinsky"] {
                        let entry = merge(&merge(&json!({"turbulence": t, "velocity": vel}), val), bc);
                        let case = case_of(&json!({"turbulence": {"model": m}, "boundaries": {"b": entry}}));
                        let settings = case.tree.to_json();
                        let role = rcfd_api::turb::role(&case, "b");
                        let w = eval(&wall, &settings, None) == Some(true);
                        let i = eval(&inlet, &settings, None) == Some(true);
                        let ok = w == (role == Role::Wall) && i == (role == Role::Inlet);
                        n += 1;
                        agree += usize::from(ok);
                        if !ok {
                            println!("Y3 DIFFER: {m}, {entry}: role {role:?}, WALL {w}, INLET {i}");
                        }
                    }
                }
            }
        }
    }
    let ok = n == 900 && agree == 900;
    println!(
        "Y3: {agree} of {n} boundary entries agree on both predicates (limit 900 of 900): {}",
        verdict(ok)
    );
    assert!(ok);
}

fn edited(from: &str, to: &str) -> String {
    assert_eq!(BUILTIN_REGISTRY.matches(from).count(), 1, "{from}");
    BUILTIN_REGISTRY.replace(from, to)
}

#[test]
fn n1_wrong_inputs_are_refused() {
    let mut results: Vec<(&str, bool, String)> = Vec::new();
    let hf = seeds().into_iter().find(|s| s.id == "bp_vd_heat_flux").expect("seed");
    let r = FeatureRegistry::parse(&edited(
        r#""id": "bp_vd_heat_flux", "feature": "boundary_conditions", "kind": "conflicts""#,
        r#""id": "bp_vd_heat_flux", "feature": "boundary_conditions", "kind": "requires""#,
    ))
    .expect("parses");
    let (n, detail) = compare(&r, &hf);
    results.push(("a bp_vd_heat_flux as a requirement", n == 0, detail));

    for (name, from, to, needle) in [
        (
            "b feature of group F-1109",
            r#""id": "bp_vd_heat_flux", "feature": "boundary_conditions""#,
            r#""id": "bp_vd_heat_flux", "feature": "turbulence""#,
            "feature 'turbulence' is of group F-1109",
        ),
        (
            "c id of the conditions list",
            r#""id": "bp_vd_heat_flux""#,
            r#""id": "tu_energy""#,
            "duplicate id tu_energy",
        ),
        (
            "d unknown key",
            r#""id": "bp_vd_heat_flux", "feature""#,
            r#""id": "bp_vd_heat_flux", "colour": 1, "feature""#,
            "colour",
        ),
    ] {
        let e = FeatureRegistry::parse(&edited(from, to)).err().unwrap_or_default();
        results.push((name, e.contains(needle), e.clone()));
    }
    let n = results.iter().filter(|r| r.1).count();
    for (name, ok, detail) in &results {
        println!(
            "N1p {name}: {} ({detail})",
            if *ok { "refused as stated" } else { "NOT" }
        );
    }
    let ok = n == 4 && results.len() == 4;
    println!(
        "N1p: {n} of {} wrong inputs refused as stated (limit 4 of 4): {}",
        results.len(),
        verdict(ok)
    );
    assert!(ok);
}
