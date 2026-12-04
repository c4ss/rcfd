//! ADR 0963, F-1110: the features attached to zones and patches in the feature registry (group 2). Their requirements and
//! conflicts, taken from the checks the code makes today, against those checks on seeded cases (Z2), mrf's surface of
//! revolution as a mesh property; the inventory's case files at each feature's default (Z3a); a probe entry turned on and
//! off in each TOML case file of the inventory (Z4); the bc kinds and the patch kinds each takes (Z5); negative controls
//! (N1z). Helpers copied from `feature_registry_f1109_restore.rs` (ADR 0960), which stays as it is. Each test prints its
//! numbers and `met` or `MISSED` before its one assertion.

use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::features::{
    mesh_properties, switch_restore, switch_set, Condition, Feature, FeatureRegistry, BUILTIN_REGISTRY,
};
use rcfd_core::settings::SettingsTree;
use rcfd_fv::FvGeometry;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

const GROUP: &str = "F-1110";
const LIST: &str = "conditions_f1110";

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

/// The group's features.
fn group(reg: &FeatureRegistry) -> Vec<&Feature> {
    reg.features
        .iter()
        .filter(|f| f.group.as_deref() == Some(GROUP))
        .collect()
}

fn geom_of(case: &Case) -> Arc<FvGeometry> {
    let mesh = rcfd_api::sim::build_mesh(case).unwrap_or_else(|e| panic!("mesh of the seed: {e:?}"));
    Arc::new(FvGeometry::new(Arc::new(mesh)).expect("geometry of the seed"))
}

/// The enforcing function of a condition of `feature` (`sources.rs::check_zone` through the `check` of the feature's module).
fn enforcing(c: &Condition, feature: &str, case: &Case) -> Vec<Diagnostic> {
    match c.enforced_by.as_str() {
        "sources.rs::check" => rcfd_api::sources::check(case),
        "sources.rs::check_zone" => match feature {
            "zone_sources" => rcfd_api::zone_sources::check(case),
            "regions" => rcfd_api::regions::check(case),
            "cht_solids" => rcfd_api::cht::check(case),
            _ => rcfd_api::sources::check(case),
        },
        "sources.rs::from_case" => {
            let g = geom_of(case);
            match rcfd_api::sources::Sources::from_case(case, &g, None) {
                Ok(_) => Vec::new(),
                Err(d) => d,
            }
        }
        "zone_sources.rs::check" => rcfd_api::zone_sources::check(case),
        "regions.rs::check" => rcfd_api::regions::check(case),
        "cht.rs::check" => rcfd_api::cht::check(case),
        "lumped.rs::check" => rcfd_api::lumped::check(case),
        "bc_cat.rs::check" => rcfd_api::bc_cat::check(case),
        other => panic!("no enforcing function for {other}"),
    }
}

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

const SRC: [(&str, &str); 6] = [
    ("po", "porous"),
    ("rf", "rotating_frame"),
    ("mr", "mrf"),
    ("ac", "acceleration"),
    ("ad", "actuator_disk"),
    ("lo", "lorentz"),
];

fn seeds() -> Vec<Seed> {
    let e = json!({"energy": {"enabled": true}});
    let alg = |a: &str| json!({"solver": {"algorithm": a}});
    let tm = |m: &str| json!({"turbulence": {"model": m}});
    let frac = json!({"solver": {"algorithm": "pimple", "time_advance": "fractional_step"}});
    let no = json!({});
    let reg_fire = |coll: &str, n: &str| json!({coll: {n: {"zone": "register", "register": "nope"}}});
    let reg_hold =
        |coll: &str, n: &str| json!({coll: {n: {"zone": "register", "register": "r"}}, "registers": {"r": {}}});
    let reg_msg = "zone = \"register\" needs the name of a register";
    let mut v = Vec::new();

    // the six source features
    for (p, t) in SRC {
        let b = json!({"sources": {"s": {"type": t}}});
        v.push(sd(
            &format!("{p}_alg"),
            &b,
            alg("coupled"),
            no.clone(),
            "sources.s.type",
            "momentum sources are available with the algorithms simple, simplec, piso and pimple",
        ));
        v.push(sd(
            &format!("{p}_fractional"),
            &b,
            frac.clone(),
            alg("pimple"),
            "sources.s.type",
            "momentum sources are not available with solver.time_advance",
        ));
        v.push(sd(
            &format!("{p}_register"),
            &b,
            reg_fire("sources", "s"),
            reg_hold("sources", "s"),
            "sources.s.register",
            reg_msg,
        ));
    }
    v.push(sd(
        "mr_steady",
        &json!({"sources": {"s": {"type": "mrf"}}}),
        alg("pimple"),
        no.clone(),
        "sources.s.type",
        "sources are available with the steady algorithms (simple, simplec) only",
    ));
    v.push(sd(
        "rf_piso",
        &json!({"sources": {"s": {"type": "rotating_frame"}}}),
        alg("piso"),
        alg("pimple"),
        "sources.s.type",
        "\"rotating_frame\" sources are available with simple, simplec and pimple",
    ));
    v.push(sd(
        "lo_electric",
        &json!({"sources": {"s": {"type": "lorentz"}}}),
        json!({"electric": {"enabled": true}}),
        no.clone(),
        "sources.s.type",
        "a Lorentz source cannot be combined with electric.enabled",
    ));
    v.push(sd(
        "mr_revolution",
        &json!({
            "mesh": {"generator": "annulus_3d", "nx": 48, "ny": 8, "nz": 2, "r_in": 0.5, "r_out": 1.0, "lz": 0.4},
            "sources": {"rotor": {"type": "mrf", "rotation_axis": [0.0, 0.0, 1.0], "angular_velocity": 1.0}}
        }),
        json!({"sources": {"rotor": {"zone": "box", "box_min": [0.0, -2.0, -1.0], "box_max": [2.0, 2.0, 2.0]}}}),
        json!({"sources": {"rotor": {"zone": "all"}}}),
        "sources.rotor.zone",
        "must be a surface of revolution about the rotation axis",
    ));

    // zone sources
    let zt = json!({"zone_sources": {"z": {"target": "temperature"}}});
    let zte = merge(&zt, &e);
    v.push(sd(
        "zs_alg",
        &zte,
        alg("coupled"),
        no.clone(),
        "zone_sources.z",
        "zone sources act in the incompressible steady",
    ));
    v.push(sd(
        "zs_energy",
        &zt,
        no.clone(),
        e.clone(),
        "zone_sources.z.target",
        "target = \"temperature\" needs energy.enabled = true",
    ));
    v.push(sd(
        "zs_radiation",
        &zte,
        json!({"radiation": {"model": "p1"}}),
        no.clone(),
        "zone_sources.z.target",
        "zone sources on the temperature are not combined with the radiation model",
    ));
    v.push(sd(
        "zs_target",
        &json!({"zone_sources": {"z": {"target": "c"}}}),
        no.clone(),
        json!({"species": {"c": {}}}),
        "zone_sources.z.target",
        "unknown target 'c'",
    ));
    v.push(sd(
        "zs_register",
        &zte,
        reg_fire("zone_sources", "z"),
        reg_hold("zone_sources", "z"),
        "zone_sources.z.register",
        reg_msg,
    ));

    // regions
    let lam = json!({"regions": {"r": {"turbulence": "laminar"}}});
    let lam_sst = merge(&lam, &tm("k_omega_sst"));
    v.push(sd(
        "rg_turbulence",
        &lam,
        no.clone(),
        tm("k_omega_sst"),
        "regions.r.turbulence",
        "a laminar region needs a turbulence model to switch off",
    ));
    v.push(sd(
        "rg_rsm",
        &lam,
        tm("rsm"),
        tm("k_omega_sst"),
        "regions.r.turbulence",
        "per-region laminar assignment is not available with the Reynolds stress model",
    ));
    v.push(sd(
        "rg_viscosity",
        &lam_sst,
        json!({"rheology": {"model": "power_law"}}),
        no.clone(),
        "regions.r.turbulence",
        "cannot be combined with rheology or a temperature-dependent viscosity",
    ));
    v.push(sd(
        "rg_register",
        &json!({"regions": {"r": {}}}),
        reg_fire("regions", "r"),
        reg_hold("regions", "r"),
        "regions.r.register",
        reg_msg,
    ));

    // conjugate heat transfer solids
    let sol = json!({"solids": {"s": {}}});
    v.push(sd(
        "cs_scalars",
        &sol,
        json!({"scalars": {"c": {}}}),
        no.clone(),
        "scalars",
        "user scalars and species are not advanced with solid zones",
    ));
    v.push(sd(
        "cs_properties",
        &sol,
        json!({"properties": {"conductivity": {"law": "polynomial"}}}),
        no.clone(),
        "properties",
        "temperature-dependent property laws cannot be combined with solid zones",
    ));
    v.push(sd(
        "cs_radiation",
        &sol,
        json!({"radiation": {"model": "p1"}}),
        no.clone(),
        "radiation.model",
        "the radiation model cannot be combined with solid zones",
    ));
    v.push(sd(
        "cs_turbulence",
        &sol,
        tm("k_omega_sst"),
        no.clone(),
        "turbulence.model",
        "a turbulence model cannot be combined with solid zones",
    ));
    v.push(sd(
        "cs_compressible",
        &sol,
        alg("compressible"),
        no.clone(),
        "compressible",
        "the compressible / variable-density solvers cannot be combined with solid zones",
    ));
    v.push(sd(
        "cs_components",
        &sol,
        json!({"components": {"c": {}}}),
        no.clone(),
        "components",
        "lumped components cannot be combined with solid zones",
    ));
    v.push(sd(
        "cs_coupled_frozen",
        &sol,
        json!({"solver": {"algorithm": "coupled", "frozen_flow": true}}),
        alg("coupled"),
        "solver.algorithm",
        "the coupled algorithm cannot be combined with solid zones",
    ));
    v.push(sd(
        "cs_buoyancy",
        &merge(
            &sol,
            &json!({"physics": {"thermal_expansion": 0.003, "gravity": [0.0, -9.81, 0.0]}}),
        ),
        no.clone(),
        json!({"energy": {"buoyancy": false}}),
        "energy.buoyancy",
        "buoyancy (physics.thermal_expansion with physics.gravity) cannot be combined with solid zones",
    ));
    v.push(sd(
        "cs_rheology",
        &sol,
        json!({"rheology": {"model": "power_law"}}),
        no.clone(),
        "rheology.model",
        "non-Newtonian rheology cannot be combined with solid zones",
    ));
    v.push(sd(
        "cs_udf",
        &sol,
        json!({"udf": {"u": {}}}),
        no.clone(),
        "udf",
        "user functions cannot be combined with solid zones",
    ));
    v.push(sd(
        "cs_zone_fixed",
        &sol,
        json!({"zone_sources": {"z": {"kind": "fixed_value"}}}),
        json!({"zone_sources": {"z": {"kind": "source"}}}),
        "zone_sources.z.kind",
        "fixed_value zone sources are not combined with solid zones",
    ));
    v.push(sd(
        "cs_register",
        &sol,
        reg_fire("solids", "s"),
        reg_hold("solids", "s"),
        "solids.s.register",
        reg_msg,
    ));

    // thermal interfaces
    v.push(sd(
        "ti_solids",
        &json!({"thermal_interfaces": {"t": {"solid_a": "fluid", "solid_b": "fluid"}}}),
        no.clone(),
        sol.clone(),
        "thermal_interfaces.t.solid_a",
        "thermal interfaces join materials: define solids first",
    ));
    v.push(sd(
        "ti_solid_a",
        &json!({"solids": {"s": {}}, "thermal_interfaces": {"t": {"solid_b": "fluid"}}}),
        json!({"thermal_interfaces": {"t": {"solid_a": "x"}}}),
        json!({"thermal_interfaces": {"t": {"solid_a": "s"}}}),
        "thermal_interfaces.t.solid_a",
        "unknown material 'x'",
    ));
    v.push(sd(
        "ti_solid_b",
        &json!({"solids": {"s": {}}, "thermal_interfaces": {"t": {"solid_a": "fluid"}}}),
        json!({"thermal_interfaces": {"t": {"solid_b": "x"}}}),
        json!({"thermal_interfaces": {"t": {"solid_b": "s"}}}),
        "thermal_interfaces.t.solid_b",
        "unknown material 'x'",
    ));

    // lumped components
    let fan = json!({"components": {"c": {"type": "fan"}}});
    v.push(sd(
        "cm_alg",
        &fan,
        alg("coupled"),
        no.clone(),
        "components.c.type",
        "lumped components are available with the algorithms simple, simplec, piso and pimple",
    ));
    v.push(sd(
        "cm_fractional",
        &fan,
        frac.clone(),
        alg("pimple"),
        "components.c.type",
        "lumped components are not available with solver.time_advance",
    ));
    v.push(sd(
        "cm_dynamic_mesh",
        &fan,
        json!({"solver": {"algorithm": "pimple"}, "dynamic_mesh": {"enabled": true}}),
        alg("pimple"),
        "components.c.type",
        "lumped components are not available with dynamic_mesh.enabled",
    ));
    v.push(sd(
        "cm_heat_energy",
        &json!({"components": {"c": {"type": "heat_exchanger"}}}),
        no.clone(),
        e.clone(),
        "components.c.type",
        "a heat_exchanger needs the energy equation",
    ));
    v.push(sd(
        "cm_patch",
        &json!({"components": {"c": {"type": "fan_boundary", "patch": "out"}}}),
        no.clone(),
        json!({"boundaries": {"out": {"pressure": "fixed"}}}),
        "components.c.patch",
        "no boundary 'out' is defined",
    ));

    // boundary conditions
    let kind = json!({"boundaries": {"b": {"bc_kind": "outflow"}}});
    v.push(sd(
        "bc_algorithm",
        &kind,
        alg("coupled"),
        no.clone(),
        "boundaries.b.bc_kind",
        "is available with the constant-density segregated algorithms",
    ));
    v.push(sd(
        "bc_potential",
        &kind,
        json!({"initial": {"method": "potential"}}),
        no.clone(),
        "boundaries.b.bc_kind",
        "initial.method = \"potential\" supports bc_kind = \"mass_flow\" patches",
    ));
    v.push(sd(
        "bc_mass_flow_turbulence",
        &merge(
            &json!({"boundaries": {"b": {"bc_kind": "mass_flow", "mass_flow_source_patch": "a"}, "a": {}}}),
            &tm("k_omega_sst"),
        ),
        no.clone(),
        json!({"boundaries": {"b": {"turbulence_spec": "values"}}}),
        "boundaries.b.turbulence_spec",
        "a mass-flow inlet sourced from another patch has no speed at build time",
    ));
    v.push(sd(
        "bc_total_pressure_turbulence",
        &merge(
            &json!({"boundaries": {"b": {"bc_kind": "total_pressure_inlet"}}}),
            &tm("k_omega_sst"),
        ),
        no.clone(),
        json!({"boundaries": {"b": {"turbulence_spec": "values"}}}),
        "boundaries.b.turbulence_spec",
        "the inlet speed of a total_pressure_inlet is a result",
    ));
    let conv = json!({"boundaries": {"b": {"temperature": "convection"}}});
    let conv_e = merge(&conv, &e);
    v.push(sd(
        "bc_convection_properties",
        &conv_e,
        json!({"properties": {"conductivity": {"law": "polynomial"}}}),
        no.clone(),
        "boundaries.b.temperature",
        "temperature = \"convection\" cannot be combined with temperature-dependent property laws",
    ));
    v.push(sd(
        "bc_convection_compressible",
        &conv_e,
        json!({"fluid": {"density": "ideal_gas"}}),
        no.clone(),
        "boundaries.b.temperature",
        "temperature = \"convection\" cannot be combined with the compressible / variable-density solvers",
    ));
    v.push(sd(
        "bc_convection_energy",
        &conv,
        no.clone(),
        e.clone(),
        "boundaries.b.temperature",
        "a convection condition needs energy.enabled = true",
    ));
    v
}

/// The registered ids of ADR 0963 D2, in its order.
fn registered_ids() -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    for suffix in ["alg", "fractional", "register"] {
        for (p, _) in SRC {
            v.push(format!("{p}_{suffix}"));
        }
    }
    for id in [
        "mr_steady",
        "rf_piso",
        "lo_electric",
        "mr_revolution",
        "zs_alg",
        "zs_energy",
        "zs_radiation",
        "zs_target",
        "zs_register",
        "rg_turbulence",
        "rg_rsm",
        "rg_viscosity",
        "rg_register",
        "cs_scalars",
        "cs_properties",
        "cs_radiation",
        "cs_turbulence",
        "cs_compressible",
        "cs_components",
        "cs_coupled_frozen",
        "cs_buoyancy",
        "cs_rheology",
        "cs_udf",
        "cs_zone_fixed",
        "cs_register",
        "ti_solids",
        "ti_solid_a",
        "ti_solid_b",
        "cm_alg",
        "cm_fractional",
        "cm_dynamic_mesh",
        "cm_heat_energy",
        "cm_patch",
        "bc_algorithm",
        "bc_potential",
        "bc_mass_flow_turbulence",
        "bc_total_pressure_turbulence",
        "bc_convection_properties",
        "bc_convection_compressible",
        "bc_convection_energy",
    ] {
        v.push(id.to_string());
    }
    v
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
fn registry_fires(f: &Feature, kind: &str, c: &Condition, settings: &Value, mesh: Option<&Value>) -> bool {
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
    !reg.violations(settings, mesh).is_empty()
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
        let mesh = if c.when.to_string().contains("$mesh.") {
            Some(mesh_properties(&case, &geom_of(&case)))
        } else {
            None
        };
        let on = FeatureRegistry::is_on(f, &settings);
        let reg_fires = on && registry_fires(f, kind, c, &settings, mesh.as_ref());
        let refuses = enforcing(c, &f.name, &case)
            .iter()
            .any(|d| d.path == s.path && d.message.contains(s.fragment));
        let expected = name == "violating";
        let ok = on && reg_fires == refuses && refuses == expected;
        agree += usize::from(ok);
        detail.push(format!(
            "{name}: on {on}, registry {reg_fires}, check {refuses}{}{}",
            mesh.map(|m| format!(", mesh {m}")).unwrap_or_default(),
            if ok { "" } else { " DIFFER" }
        ));
    }
    (agree, detail.join("; "))
}

#[test]
fn z1_group_entries_and_conditions() {
    let reg = FeatureRegistry::builtin();
    let g = group(&reg);
    let mut problems = Vec::new();
    for f in &g {
        if f.checked_by.is_empty() {
            problems.push(format!("{}: no checked_by", f.name));
        }
        for c in f.requires.iter().chain(&f.conflicts) {
            if c.id.is_some() && !c.enforced_by.contains("::") {
                problems.push(format!("{}: {} is not a function", f.name, c.enforced_by));
            }
        }
    }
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
    let merged: BTreeSet<String> = g
        .iter()
        .flat_map(|f| f.requires.iter().chain(&f.conflicts))
        .filter_map(|c| c.id.clone())
        .collect();
    for i in &listed_set {
        if !merged.contains(i) {
            problems.push(format!("condition {i} is not merged into a feature of the group"));
        }
    }
    let seeded: BTreeSet<String> = seeds().iter().map(|s| s.id.clone()).collect();
    for i in registered.symmetric_difference(&seeded) {
        problems.push(format!("condition {i} is not both registered and seeded"));
    }
    match reg.feature("cht_solids") {
        Some(f)
            if f.requires.len() >= 2
                && f.requires[0].enforced_by == "SV001"
                && f.requires[1].enforced_by == "SV002" => {}
        _ => problems.push("cht_solids does not keep SV001 and SV002 first".into()),
    }
    problems.extend(reg.schema_problems());
    problems.extend(reg.reference_problems(&repo_root()));
    for p in &problems {
        println!("Z1 problem: {p}");
    }
    let ok = g.len() == 12 && listed.len() == 58 && registered.len() == 58 && problems.is_empty();
    println!(
        "Z1: {} group features (limit 12), {} conditions listed (limit 58), problems {} (limit 0): {}",
        g.len(),
        listed.len(),
        problems.len(),
        verdict(ok)
    );
    assert!(ok);
}

#[test]
fn z2_registry_fires_exactly_where_the_check_refuses() {
    let reg = FeatureRegistry::builtin();
    let all = seeds();
    let mut agree = 0;
    let mut per: std::collections::BTreeMap<String, usize> = Default::default();
    for s in &all {
        let (n, detail) = compare(&reg, s);
        agree += n;
        *per.entry(s.id.clone()).or_default() += 2;
        println!("Z2 {}: {n} of 2 ({detail})", s.id);
    }
    let total = 2 * all.len();
    let ok = agree == total && total == 116 && per.len() == 58 && per.values().all(|n| *n >= 2);
    println!(
        "Z2: {agree} of {total} seeds agree over {} conditions (limit 116 of 116): {}",
        per.len(),
        verdict(ok)
    );
    assert!(ok);
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    let mut es: Vec<PathBuf> = rd.filter_map(|e| e.ok().map(|e| e.path())).collect();
    es.sort();
    for p in es {
        let name = p.file_name().unwrap().to_string_lossy().into_owned();
        if p.is_dir() {
            if name != "runs" && name != "target" && name != "reference" {
                walk(&p, out);
            }
        } else if name.ends_with(".toml") || name.ends_with(".json") {
            out.push(p);
        }
    }
}

/// The case files `case_hashes_w48u.rs` reads.
fn inventory() -> Vec<PathBuf> {
    let r = repo_root();
    let mut out = Vec::new();
    walk(&r.join("cases"), &mut out);
    for p in ["quick-start", "wind-tunnel"] {
        walk(&r.join("example-projects").join(p).join("cases"), &mut out);
        walk(&r.join("example-projects").join(p).join("meshes"), &mut out);
    }
    let mut crates: Vec<PathBuf> = std::fs::read_dir(r.join("crates"))
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .collect();
    crates.sort();
    for c in crates {
        walk(&c.join("tests").join("fixtures"), &mut out);
    }
    out
}

/// The inventory's files that parse as flow cases: (path, text, is TOML, resolved settings).
fn flow_cases() -> Vec<(PathBuf, String, bool, Value)> {
    let mut out = Vec::new();
    for p in inventory() {
        let Ok(text) = std::fs::read_to_string(&p) else {
            continue;
        };
        let dir = p.parent().unwrap_or(Path::new(".")).to_path_buf();
        let toml = p.extension().and_then(|e| e.to_str()) == Some("toml");
        let parsed = if toml {
            Case::parse_toml_in(&text, &dir)
        } else {
            Case::parse_json_in(&text, &dir)
        };
        if let Ok(c) = parsed {
            out.push((p, text, toml, c.tree.to_json()));
        }
    }
    out
}

#[test]
fn z3_features_at_their_default_in_the_inventory() {
    let reg = FeatureRegistry::builtin();
    let cases = flow_cases();
    let g = group(&reg);
    let mut met = 0;
    let mut others = 0;
    for f in &g {
        let n = cases.iter().filter(|c| !FeatureRegistry::is_on(f, &c.3)).count();
        if f.name != "boundary_conditions" {
            others += 1;
            met += usize::from(n >= 1);
        }
        println!(
            "Z3a {}: at its default in {n} of {} flow case files",
            f.name,
            cases.len()
        );
    }
    let ok = met == 11 && others == 11 && g.len() == 12;
    println!(
        "Z3a: {met} of {others} features other than boundary_conditions at their default in at least one file (limit 11 of 11): {}",
        verdict(ok)
    );
    assert!(ok);
}

fn settings_of_text(text: &str) -> Result<Value, String> {
    let v: Value = toml::from_str(text).map_err(|e| format!("does not parse: {e}"))?;
    SettingsTree::from_json(rcfd_api::schema::case_schema(), &v)
        .map(|t| t.to_json())
        .map_err(|e| format!("not valid settings: {e}"))
}

fn walk_value<'a>(v: &'a Value, path: &str) -> Option<&'a Value> {
    let mut v = v;
    for s in path.split('.') {
        v = v.get(s)?;
    }
    Some(v)
}

/// The probe entry of ADR 0963 D6 for a feature's `empty` switch.
fn probe(f: &Feature) -> Value {
    let keys = match (&f.switch.variant, f.name.as_str()) {
        (Some((key, value)), _) => json!({ key.as_str(): value }),
        (None, "zone_sources") => json!({"target": "temperature"}),
        (None, "regions") => json!({"turbulence": "model"}),
        (None, "cht_solids") => json!({"conductivity": 1.0}),
        (None, "thermal_interfaces") => json!({"resistance": 0.0}),
        (None, "components") => json!({"type": "fan"}),
        (None, "boundary_conditions") => json!({"velocity": "fixed"}),
        (None, other) => panic!("no probe for {other}"),
    };
    json!({ "f1110_probe": keys })
}

fn entries(settings: &Value, path: &str) -> usize {
    walk_value(settings, path)
        .and_then(Value::as_object)
        .map_or(0, |o| o.len())
}

type SetFn<'a> = &'a dyn Fn(&str, &Feature, &Value) -> Option<String>;
type RestoreFn<'a> = &'a dyn Fn(&str, &str, &Feature) -> Option<String>;

/// One round trip of ADR 0963 D6 on a TOML case text: the probe entry set, the toggle comparison, then the restore.
/// Returns whether the feature was on in the original.
fn round_trip(text: &str, f: &Feature, set: SetFn, restore: RestoreFn) -> Result<bool, String> {
    let before = settings_of_text(text)?;
    let was_on = FeatureRegistry::is_on(f, &before);
    let middle = set(text, f, &probe(f)).ok_or("on edit not placed")?;
    let mid = settings_of_text(&middle).map_err(|e| format!("middle text {e}"))?;
    let path = &f.switch.path;
    let has_probe = walk_value(&mid, &format!("{path}.f1110_probe")).is_some();
    if !FeatureRegistry::is_on(f, &mid) || !has_probe || entries(&mid, path) != entries(&before, path) + 1 {
        return Err("not toggled: the middle text has no probe entry turned on".into());
    }
    let last = restore(&middle, text, f).ok_or("restore not placed")?;
    if last != text {
        return Err("not byte-equal to the original".into());
    }
    Ok(was_on)
}

/// The inventory's TOML files that parse as flow cases: (path, text).
fn toml_flow_cases() -> Vec<(PathBuf, String)> {
    flow_cases().into_iter().filter(|c| c.2).map(|c| (c.0, c.1)).collect()
}

#[test]
fn z4_on_and_off_restores_the_case_text() {
    let reg = FeatureRegistry::builtin();
    let g = group(&reg);
    let cases = toml_flow_cases();
    let root = repo_root();
    let (mut done, mut failed, mut from_off, mut from_on) = (0usize, 0usize, 0usize, 0usize);
    let mut per_feature = vec![0usize; g.len()];
    for (path, text) in &cases {
        for (k, f) in g.iter().enumerate() {
            match round_trip(text, f, &switch_set, &switch_restore) {
                Ok(was_on) => {
                    done += 1;
                    per_feature[k] += 1;
                    if was_on {
                        from_on += 1;
                    } else {
                        from_off += 1;
                    }
                }
                Err(why) => {
                    failed += 1;
                    let rel = path.strip_prefix(&root).unwrap_or(path).display().to_string();
                    println!("Z4 failure: {rel}, {}: {why}", f.name);
                }
            }
        }
    }
    for (k, f) in g.iter().enumerate() {
        println!("Z4 {}: {} round trips", f.name, per_feature[k]);
    }
    let ok = failed == 0 && per_feature.iter().all(|n| *n >= 1) && g.len() == 12;
    println!(
        "Z4: {} TOML flow case files, {done} round trips byte-equal ({from_off} from off, {from_on} with the feature \
         already on), {failed} failures (limit 0, at least 1 per feature): {}",
        cases.len(),
        verdict(ok)
    );
    assert!(ok);
}

const CAVITY: &str = "title = \"z5\"\n\n[mesh]\ngenerator = \"cavity_2d\"\nnx = 4\nny = 4\n\n\
                      [boundaries.lid]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n\n\
                      [boundaries.walls]\nvelocity = \"fixed\"\n";

/// The diagnostics of `Simulation::new` on a TOML text read as settings (no semantic checks first).
fn build_diags(text: &str) -> Vec<Diagnostic> {
    let settings = settings_of_text(text).unwrap_or_else(|e| panic!("{e}\n{text}"));
    match rcfd_api::sim::Simulation::new(&case_of(&settings)) {
        Ok(_) => Vec::new(),
        Err(d) => d,
    }
}

#[test]
fn z5_bc_kinds_and_patch_kinds() {
    let mut results: Vec<(String, bool, String)> = Vec::new();
    let under = |d: &[Diagnostic], p: &str| -> Vec<String> {
        d.iter()
            .filter(|x| x.path == p || x.path.starts_with(&format!("{p}.")))
            .map(|x| format!("{}: {}", x.path, x.message))
            .collect()
    };
    for k in rcfd_api::bc_cat::KINDS {
        let text = format!("{CAVITY}\n[boundaries.frontAndBack]\nbc_kind = \"{k}\"\n");
        let d = build_diags(&text);
        let at = under(&d, "boundaries.frontAndBack");
        results.push((format!("a {k} on the empty patch"), at.is_empty(), at.join("; ")));
    }
    let no_walls = CAVITY.replace("[boundaries.walls]\nvelocity = \"fixed\"\n", "");
    let d = build_diags(&no_walls);
    let at = under(&d, "boundaries.walls");
    results.push((
        "b wall patch without an entry".into(),
        at.iter().any(|m| m.contains("no boundary condition for mesh patch")),
        at.join("; "),
    ));
    let d = build_diags(CAVITY);
    let at = under(&d, "boundaries.frontAndBack");
    results.push(("c empty patch without an entry".into(), at.is_empty(), at.join("; ")));
    let n = results.iter().filter(|r| r.1).count();
    for (name, ok, msg) in &results {
        println!("Z5 {name}: {} ({msg})", if *ok { "as stated" } else { "NOT AS STATED" });
    }
    let ok = n == 10 && results.len() == 10;
    println!(
        "Z5: {n} of {} as stated (limit 10 of 10): {}",
        results.len(),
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
    let lo = seeds().into_iter().find(|s| s.id == "lo_electric").expect("seed");
    let (n0, d0) = compare(&FeatureRegistry::builtin(), &lo);
    println!("N1z baseline: lo_electric on the built-in registry, {n0} of 2 seeds agree ({d0})");
    let r = FeatureRegistry::parse(&edited(
        r#""id": "lo_electric", "feature": "lorentz", "kind": "conflicts""#,
        r#""id": "lo_electric", "feature": "lorentz", "kind": "requires""#,
    ))
    .expect("parses");
    let (n, detail) = compare(&r, &lo);
    results.push(("a lo_electric as a requirement", n == 0, detail));

    for (name, from, to, needle) in [
        (
            "b feature of group F-1109",
            r#""id": "rf_piso", "feature": "rotating_frame""#,
            r#""id": "rf_piso", "feature": "turbulence""#,
            "turbulence",
        ),
        (
            "c id of the conditions list",
            r#""id": "rf_piso""#,
            r#""id": "tu_energy""#,
            "duplicate id tu_energy",
        ),
        (
            "d unknown key",
            r#""id": "rf_piso", "feature""#,
            r#""id": "rf_piso", "colour": 1, "feature""#,
            "colour",
        ),
    ] {
        let e = FeatureRegistry::parse(&edited(from, to)).err().unwrap_or_default();
        results.push((name, e.contains(needle), e.clone()));
    }

    let reg = FeatureRegistry::builtin();
    let porous = reg.feature("porous").expect("porous");
    let text = "title = \"n1\"\n\n[mesh]\ngenerator = \"cavity_2d\"\nnx = 4\nny = 4\n";
    let same = |t: &str, _: &Feature, _: &Value| Some(t.to_string());
    let e = round_trip(text, porous, &same, &switch_restore)
        .err()
        .unwrap_or_default();
    results.push(("e on edit that changes nothing", e.contains("not toggled"), e.clone()));
    let keep = |t: &str, _: &str, _: &Feature| Some(t.to_string());
    let e = round_trip(text, porous, &switch_set, &keep).err().unwrap_or_default();
    results.push((
        "f restore that keeps the probe",
        e.contains("not byte-equal"),
        e.clone(),
    ));

    let n = results.iter().filter(|r| r.1).count();
    for (name, ok, msg) in &results {
        println!(
            "N1z {name}: {} ({msg})",
            if *ok { "refused as stated" } else { "NOT REFUSED" }
        );
    }
    let ok = n == 6 && results.len() == 6;
    println!(
        "N1z: {n} of {} refused as stated (limit 6 of 6): {}",
        results.len(),
        verdict(ok)
    );
    assert!(ok);
}
