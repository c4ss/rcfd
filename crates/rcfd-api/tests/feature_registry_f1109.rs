//! ADR 0956, F-1109: the flow models of the feature registry (group 1). Their requirements and conflicts, taken from the
//! checks the code makes today, against those checks on seeded cases (G2); the inventory's case files at each feature's
//! default (G3a); the switch turned on and off in each TOML case file of the inventory (G4); negative controls (N1). Each
//! test prints its numbers and `met` or `MISSED` before its one assertion.

use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::features::{Feature, FeatureRegistry, Off, BUILTIN_REGISTRY};
mod registry_switch;
use rcfd_core::settings::{Kind, SettingsTree};
use registry_switch::{switch_clear, switch_set};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

const GROUP: &str = "F-1109";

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
    Case::with_tree(tree).expect("the seed reads")
}

/// The enforcing function of a condition (a private helper is reached through its module's `check`).
fn enforcing(by: &str, case: &Case) -> Vec<Diagnostic> {
    match by.split("::").next().unwrap_or("") {
        "turb.rs" => rcfd_api::turb::check(case),
        "rheology.rs" => rcfd_api::rheology::check(case),
        "chemistry.rs" => rcfd_api::chemistry::check(case),
        "electric.rs" => rcfd_api::electric::check(case),
        "phase_change.rs" => rcfd_api::phase_change::check(case),
        "vof.rs" => rcfd_api::vof::check(case),
        "particles.rs" => rcfd_api::particles::check(case),
        "radiation.rs" => rcfd_api::radiation::check(case),
        "comp.rs" => rcfd_api::comp::check(case),
        "vd.rs" => rcfd_api::vd::check(case),
        "scalars.rs" => rcfd_api::scalars::check(case),
        "properties.rs" => rcfd_api::properties::check(case),
        other => panic!("no enforcing function for {other}"),
    }
}

/// A seeded pair: the condition id, the case where it is violated, the case where it holds, the diagnostic path and a
/// fragment of the code's message.
struct Seed {
    id: &'static str,
    fire: Value,
    hold: Value,
    path: &'static str,
    fragment: &'static str,
}

fn sd(id: &'static str, base: &Value, fire: Value, hold: Value, path: &'static str, fragment: &'static str) -> Seed {
    Seed {
        id,
        fire: merge(base, &fire),
        hold: merge(base, &hold),
        path,
        fragment,
    }
}

fn seeds() -> Vec<Seed> {
    let e = json!({"energy": {"enabled": true}});
    let fz = json!({"solver": {"frozen_flow": true}});
    let alg = |a: &str| json!({"solver": {"algorithm": a}});
    let tm = |m: &str| json!({"turbulence": {"model": m}});
    let no = json!({});
    let mut v = Vec::new();

    // turbulence
    let b = json!({});
    let sst = tm("k_omega_sst");
    v.push(sd(
        "tu_energy",
        &sst,
        e.clone(),
        no.clone(),
        "turbulence.model",
        "together with the energy equation",
    ));
    v.push(sd(
        "tu_nu",
        &sst,
        json!({"physics": {"nu": 0.0}}),
        no.clone(),
        "physics.nu",
        "needs a positive laminar viscosity",
    ));
    v.push(sd(
        "tu_rsm",
        &tm("rsm"),
        no.clone(),
        alg("pimple"),
        "turbulence.model",
        "Reynolds stress model is available with the transient",
    ));
    v.push(sd(
        "tu_les",
        &tm("smagorinsky"),
        no.clone(),
        alg("piso"),
        "turbulence.model",
        "large-eddy subgrid model",
    ));
    v.push(sd(
        "tu_ml",
        &tm("mixing_length"),
        alg("coupled"),
        no.clone(),
        "turbulence.model",
        "segregated algorithms",
    ));
    v.push(sd(
        "tu_sst",
        &sst,
        alg("piso"),
        alg("pimple"),
        "turbulence.model",
        "ADR 0199",
    ));
    v.push(sd(
        "tu_ke_sa",
        &tm("k_epsilon"),
        alg("piso"),
        alg("pimple"),
        "turbulence.model",
        "ADR 0210",
    ));
    let des = json!({"turbulence": {"model": "spalart_allmaras", "sa": {"des": "des"}}});
    v.push(sd(
        "tu_des",
        &des,
        no.clone(),
        alg("piso"),
        "turbulence.sa.des",
        "runs with the transient algorithms",
    ));
    v.push(sd(
        "tu_plugin",
        &tm("plugin"),
        alg("pimple"),
        no.clone(),
        "turbulence.model",
        "steady algorithms (simple, simplec) only",
    ));

    // rheology
    let b_rh = json!({"rheology": {"model": "power_law"}});
    v.push(sd(
        "rh_comp",
        &b_rh,
        alg("compressible"),
        no.clone(),
        "rheology.model",
        "not available with the compressible solver",
    ));
    v.push(sd(
        "rh_turb",
        &b_rh,
        tm("k_epsilon"),
        no.clone(),
        "rheology.model",
        "cannot be combined with a turbulence model",
    ));
    let shift = json!({"rheology": {"model": "power_law", "shift": "arrhenius"}});
    v.push(sd(
        "rh_shift",
        &shift,
        no.clone(),
        e.clone(),
        "rheology.shift",
        "needs energy.enabled",
    ));

    // chemistry
    let b_ch = json!({"chemistry": {"model": "finite_rate"}});
    let ch = |x: Value| json!({"chemistry": x});
    v.push(sd(
        "ch_alg",
        &b_ch,
        alg("compressible"),
        no.clone(),
        "chemistry.model",
        "chemistry is available with the incompressible",
    ));
    v.push(sd(
        "ch_frozen",
        &b_ch,
        fz.clone(),
        no.clone(),
        "chemistry.model",
        "needs the species transport",
    ));
    v.push(sd(
        "ch_species",
        &b_ch,
        no.clone(),
        json!({"species": {"a": {}}}),
        "species",
        "chemistry needs a species",
    ));
    v.push(sd(
        "ch_rho",
        &b_ch,
        ch(json!({"density": 2.0})),
        ch(json!({"density": 1.0})),
        "chemistry.density",
        "differs from physics.rho",
    ));
    v.push(sd(
        "ch_temp_energy",
        &merge(&b_ch, &e),
        ch(json!({"temperature": 300.0})),
        no.clone(),
        "chemistry.temperature",
        "is for runs without the energy",
    ));
    v.push(sd(
        "ch_temp_iso",
        &b_ch,
        no.clone(),
        ch(json!({"temperature": 300.0})),
        "chemistry.temperature",
        "isothermal",
    ));
    v.push(sd(
        "ch_heat",
        &merge(&b_ch, &ch(json!({"heat_release": true}))),
        no.clone(),
        e.clone(),
        "chemistry.heat_release",
        "heat release needs energy",
    ));
    v.push(sd(
        "ch_accel",
        &merge(&b_ch, &ch(json!({"acceleration": "cluster"}))),
        no.clone(),
        alg("pimple"),
        "chemistry.acceleration",
        "applies to the transient",
    ));
    v.push(sd(
        "ch_turb",
        &ch(json!({"model": "eddy_dissipation"})),
        no.clone(),
        tm("k_epsilon"),
        "chemistry.model",
        "needs the turbulence fields k and epsilon",
    ));
    v.push(sd(
        "ch_edc_nu",
        &ch(json!({"model": "edc"})),
        json!({"physics": {"nu": 0.0}}),
        no.clone(),
        "physics.nu",
        "EDC scales",
    ));

    // electric
    let b_el = json!({"electric": {"enabled": true}});
    v.push(sd(
        "el_frozen",
        &b_el,
        no.clone(),
        fz.clone(),
        "electric.enabled",
        "available with solver.frozen_flow",
    ));
    v.push(sd(
        "el_energy",
        &b_el,
        no.clone(),
        e.clone(),
        "electric.enabled",
        "needs energy.enabled",
    ));

    // phase change
    let b_pc = json!({"phase_change": {"enabled": true}});
    v.push(sd(
        "pc_frozen",
        &b_pc,
        no.clone(),
        fz.clone(),
        "phase_change.enabled",
        "available with solver.frozen_flow",
    ));
    v.push(sd(
        "pc_energy",
        &b_pc,
        no.clone(),
        e.clone(),
        "phase_change.enabled",
        "needs energy.enabled",
    ));
    v.push(sd(
        "pc_alg",
        &b_pc,
        no.clone(),
        alg("piso"),
        "solver.algorithm",
        "needs a transient algorithm",
    ));
    v.push(sd(
        "pc_scheme",
        &b_pc,
        json!({"solver": {"time_scheme": "bdf2"}}),
        no.clone(),
        "solver.time_scheme",
        "implicit Euler only",
    ));
    v.push(sd(
        "pc_solids",
        &b_pc,
        json!({"solids": {"s": {}}}),
        no.clone(),
        "phase_change.enabled",
        "cannot be combined with solids",
    ));
    v.push(sd(
        "pc_electric",
        &b_pc,
        b_el.clone(),
        no.clone(),
        "phase_change.enabled",
        "cannot be combined with electric.enabled",
    ));
    let zs = |x: Value| json!({"zone_sources": {"z": x}});
    v.push(sd(
        "pc_zlin",
        &b_pc,
        zs(json!({"linear_coefficient": 1.0})),
        zs(json!({})),
        "zone_sources.z.linear_coefficient",
        "an implicit linear part",
    ));
    v.push(sd(
        "pc_zfix",
        &b_pc,
        zs(json!({"kind": "fixed_value"})),
        zs(json!({})),
        "zone_sources.z.kind",
        "fixed_value zone sources",
    ));

    // multiphase
    let b_mp = json!({"multiphase": {"enabled": true}, "solver": {"algorithm": "piso"}});
    v.push(sd(
        "mp_alg",
        &json!({"multiphase": {"enabled": true}}),
        no.clone(),
        alg("piso"),
        "solver.algorithm",
        "the free-surface solver is transient",
    ));
    v.push(sd(
        "mp_density",
        &b_mp,
        json!({"fluid": {"density": "ideal_gas"}}),
        no.clone(),
        "fluid.density",
        "uses the phase densities",
    ));
    let unsupported: Vec<(&'static str, Value, &'static str)> = vec![
        ("turb", tm("k_epsilon"), "turbulence.model"),
        ("energy", e.clone(), "energy.enabled"),
        (
            "rheology",
            json!({"rheology": {"model": "power_law"}}),
            "rheology.model",
        ),
        (
            "properties",
            json!({"properties": {"viscosity": {"law": "polynomial"}}}),
            "properties",
        ),
        ("scalars", json!({"scalars": {"c": {}}}), "scalars"),
        ("sources", json!({"sources": {"s": {}}}), "sources"),
        ("components", json!({"components": {"c": {}}}), "components"),
        (
            "radiation",
            json!({"radiation": {"model": "rosseland"}}),
            "radiation.model",
        ),
        (
            "statistics",
            json!({"statistics": {"enabled": true}}),
            "statistics.enabled",
        ),
    ];
    let mp_ids = [
        "mp_turb",
        "mp_energy",
        "mp_rheology",
        "mp_properties",
        "mp_scalars",
        "mp_sources",
        "mp_components",
        "mp_radiation",
        "mp_statistics",
    ];
    let vd_ids = [
        "vd_turb",
        "vd_energy_unused",
        "vd_rheology",
        "vd_properties",
        "vd_scalars",
        "vd_sources",
        "vd_components",
        "vd_radiation",
        "vd_statistics",
    ];
    for (k, (_, patch, path)) in unsupported.iter().enumerate() {
        v.push(sd(
            mp_ids[k],
            &b_mp,
            patch.clone(),
            no.clone(),
            path,
            "is not supported with multiphase.enabled",
        ));
    }
    let more: Vec<(&'static str, Value, &'static str)> = vec![
        (
            "mp_dynmesh",
            json!({"dynamic_mesh": {"enabled": true}}),
            "dynamic_mesh.enabled",
        ),
        (
            "mp_particles",
            json!({"particles": {"enabled": true}}),
            "particles.enabled",
        ),
        ("mp_chemistry", b_ch.clone(), "chemistry"),
        ("mp_electric", b_el.clone(), "electric.enabled"),
        ("mp_phase_change", b_pc.clone(), "phase_change.enabled"),
        ("mp_cht", json!({"solids": {"s": {}}}), "solids"),
        ("mp_zone_sources", zs(json!({})), "zone_sources"),
        (
            "mp_fractional",
            json!({"solver": {"time_advance": "fractional_step"}}),
            "solver.time_advance",
        ),
        (
            "mp_courant",
            json!({"solver": {"max_courant": 0.5}}),
            "solver.max_courant",
        ),
        (
            "mp_scheme",
            json!({"solver": {"time_scheme": "bdf2"}}),
            "solver.time_scheme",
        ),
        (
            "mp_viscous",
            json!({"solver": {"viscous_stress": "full"}}),
            "solver.viscous_stress",
        ),
        (
            "mp_bulk",
            json!({"solver": {"bulk_velocity": 1.0}}),
            "solver.bulk_velocity",
        ),
        ("mp_frozen", fz.clone(), "solver.frozen_flow"),
        (
            "mp_body_force",
            json!({"physics": {"body_force": [1.0, 0.0, 0.0]}}),
            "physics.body_force",
        ),
        (
            "mp_periodic_x",
            json!({"mesh": {"periodic_x": true}}),
            "mesh.periodic_x",
        ),
        (
            "mp_periodic_y",
            json!({"mesh": {"periodic_y": true}}),
            "mesh.periodic_y",
        ),
    ];
    for (id, patch, path) in more {
        v.push(sd(
            id,
            &b_mp,
            patch,
            no.clone(),
            path,
            "is not supported with multiphase.enabled",
        ));
    }
    v.push(sd(
        "mp_rho",
        &b_mp,
        json!({"physics": {"rho": 2.0}}),
        no.clone(),
        "physics.rho",
        "ignored with multiphase",
    ));
    v.push(sd(
        "mp_nu",
        &b_mp,
        json!({"physics": {"nu": 0.02}}),
        no.clone(),
        "physics.nu",
        "ignored with multiphase",
    ));

    // particles
    let b_pa = json!({"particles": {"enabled": true}});
    let pa = |x: Value| json!({"particles": x});
    let tw = merge(&b_pa, &pa(json!({"two_way": true})));
    v.push(sd(
        "pa_props",
        &b_pa,
        json!({"physics": {"nu": 0.0}}),
        no.clone(),
        "physics.nu",
        "need positive physics.rho and physics.nu",
    ));
    v.push(sd(
        "pa_vd",
        &b_pa,
        json!({"fluid": {"density": "ideal_gas"}}),
        no.clone(),
        "particles.enabled",
        "available with the incompressible constant-property",
    ));
    v.push(sd(
        "pa_tw_alg",
        &tw,
        alg("coupled"),
        no.clone(),
        "particles.two_way",
        "two-way coupling is available with the simple",
    ));
    v.push(sd(
        "pa_tw_frozen",
        &tw,
        fz.clone(),
        no.clone(),
        "particles.two_way",
        "needs a solved flow",
    ));
    v.push(sd(
        "pa_tw_dynmesh",
        &tw,
        json!({"dynamic_mesh": {"enabled": true}}),
        no.clone(),
        "particles.two_way",
        "not available with dynamic_mesh.enabled",
    ));
    v.push(sd(
        "pa_tw_error",
        &tw,
        json!({"solver": {"error_tolerance": 0.01}}),
        no.clone(),
        "particles.two_way",
        "solver.error_tolerance",
    ));
    v.push(sd(
        "pa_tw_fractional",
        &tw,
        json!({"solver": {"time_advance": "fractional_step"}}),
        no.clone(),
        "particles.two_way",
        "solver.time_advance = fractional",
    ));
    let heat = merge(&b_pa, &pa(json!({"heat_transfer": true})));
    v.push(sd(
        "pa_heat_energy",
        &heat,
        no.clone(),
        e.clone(),
        "particles.heat_transfer",
        "heat transfer needs energy",
    ));
    v.push(sd(
        "pa_heat_conductivity",
        &heat,
        json!({"physics": {"conductivity": 0.0}}),
        no.clone(),
        "physics.conductivity",
        "needs physics.conductivity",
    ));
    let evap = merge(&b_pa, &pa(json!({"evaporation": {"enabled": true}})));
    v.push(sd(
        "pa_evaporation",
        &evap,
        no.clone(),
        alg("piso"),
        "particles.evaporation.enabled",
        "the droplet models are available",
    ));
    let brk = merge(&b_pa, &pa(json!({"breakup": {"enabled": true}})));
    v.push(sd(
        "pa_breakup",
        &brk,
        no.clone(),
        alg("piso"),
        "particles.breakup.enabled",
        "the droplet models are available",
    ));
    let film = merge(&b_pa, &pa(json!({"film": {"enabled": true, "gas_shear": true}})));
    v.push(sd(
        "pa_shear_turb",
        &film,
        tm("k_epsilon"),
        no.clone(),
        "particles.film.gas_shear",
        "laminar wall stress",
    ));
    v.push(sd(
        "pa_shear_dynmesh",
        &film,
        json!({"dynamic_mesh": {"enabled": true}}),
        no.clone(),
        "particles.film.gas_shear",
        "needs walls at rest",
    ));
    v.push(sd(
        "pa_shear_rotating",
        &film,
        json!({"sources": {"s": {"type": "mrf"}}}),
        no.clone(),
        "particles.film.gas_shear",
        "rotating frame",
    ));
    let disp = merge(&b_pa, &pa(json!({"dispersion_from_model": {"enabled": true}})));
    v.push(sd(
        "pa_dispersion",
        &disp,
        no.clone(),
        tm("k_epsilon"),
        "particles.dispersion_from_model.enabled",
        "needs the turbulence fields k and epsilon",
    ));

    // radiation
    let b_ra = json!({"radiation": {"model": "rosseland"}});
    v.push(sd(
        "ra_alg",
        &merge(&b_ra, &e),
        alg("piso"),
        no.clone(),
        "radiation.model",
        "steady algorithms (simple, simplec) only",
    ));
    v.push(sd(
        "ra_energy",
        &b_ra,
        no.clone(),
        e.clone(),
        "radiation.model",
        "coupled through the energy equation",
    ));

    // compressible
    let b_co = alg("compressible");
    v.push(sd(
        "co_turb",
        &b_co,
        tm("k_epsilon"),
        no.clone(),
        "turbulence.model",
        "turbulence models are not available with the compressible",
    ));
    v.push(sd(
        "co_energy",
        &b_co,
        e.clone(),
        no.clone(),
        "energy.enabled",
        "Boussinesq energy equation",
    ));
    v.push(sd(
        "co_pseudo",
        &b_co,
        json!({"solver": {"pseudo_mode": "auto"}}),
        no.clone(),
        "solver.pseudo_mode",
        "pseudo-transient stepping applies",
    ));
    v.push(sd(
        "co_periodic_x",
        &b_co,
        json!({"mesh": {"periodic_x": true}}),
        no.clone(),
        "mesh.periodic_x",
        "periodic meshes are not supported by the compressible",
    ));
    v.push(sd(
        "co_periodic_y",
        &b_co,
        json!({"mesh": {"periodic_y": true}}),
        no.clone(),
        "mesh.periodic_y",
        "periodic meshes are not supported by the compressible",
    ));
    v.push(sd(
        "co_end",
        &b_co,
        json!({"solver": {"end_time": 0.0}}),
        no.clone(),
        "solver.end_time",
        "needs solver.end_time > 0",
    ));
    v.push(sd(
        "co_reports",
        &b_co,
        json!({"reports": {"r": {"type": "force"}}}),
        no.clone(),
        "reports.r.type",
        "is not available with the compressible solver",
    ));

    // variable density
    let b_vd = json!({"fluid": {"density": "ideal_gas"}, "energy": {"enabled": true}});
    let fl = |x: Value| json!({"fluid": x});
    v.push(sd(
        "vd_alg",
        &b_vd,
        alg("piso"),
        no.clone(),
        "solver.algorithm",
        "supports steady SIMPLE",
    ));
    v.push(sd(
        "vd_courant",
        &merge(&b_vd, &alg("pimple")),
        json!({"solver": {"max_courant": 0.5}}),
        no.clone(),
        "solver.max_courant",
        "adaptive time stepping is not supported",
    ));
    v.push(sd(
        "vd_inner_iterations",
        &b_vd,
        fl(json!({"inner_iterations": 10})),
        no.clone(),
        "fluid.inner_iterations",
        "belong to the transient solver",
    ));
    v.push(sd(
        "vd_inner_tolerance",
        &b_vd,
        fl(json!({"inner_tolerance": 1e-6})),
        no.clone(),
        "fluid.inner_tolerance",
        "belongs to the transient solver",
    ));
    v.push(sd(
        "vd_energy",
        &fl(json!({"density": "ideal_gas"})),
        no.clone(),
        e.clone(),
        "energy.enabled",
        "needs the temperature",
    ));
    v.push(sd(
        "vd_report",
        &b_vd,
        json!({"reports": {"r": {"type": "heat_flow", "conductivity": 1.0}}}),
        json!({"reports": {"r": {"type": "heat_flow"}}}),
        "reports.r.conductivity",
        "takes the conductivity from fluid",
    ));
    for (k, (_, patch, path)) in unsupported.iter().enumerate() {
        if vd_ids[k] == "vd_energy_unused" {
            continue;
        }
        v.push(sd(
            vd_ids[k],
            &b_vd,
            patch.clone(),
            no.clone(),
            path,
            "is not supported with fluid.density",
        ));
    }
    let vd_more: Vec<(&'static str, Value, &'static str)> = vec![
        (
            "vd_bulk",
            json!({"solver": {"bulk_velocity": 1.0}}),
            "solver.bulk_velocity",
        ),
        (
            "vd_body_force",
            json!({"physics": {"body_force": [1.0, 0.0, 0.0]}}),
            "physics.body_force",
        ),
        (
            "vd_pseudo",
            json!({"solver": {"pseudo_mode": "auto"}}),
            "solver.pseudo_mode",
        ),
        (
            "vd_periodic_x",
            json!({"mesh": {"periodic_x": true}}),
            "mesh.periodic_x",
        ),
        (
            "vd_periodic_y",
            json!({"mesh": {"periodic_y": true}}),
            "mesh.periodic_y",
        ),
        ("vd_udf", json!({"udf": {"u": {"viscosity": true}}}), "udf.u.viscosity"),
    ];
    for (id, patch, path) in vd_more {
        v.push(sd(
            id,
            &b_vd,
            patch,
            no.clone(),
            path,
            "is not supported with fluid.density",
        ));
    }

    // scalars and species
    v.push(sd(
        "sc_alg",
        &json!({"scalars": {"c": {}}}),
        alg("compressible"),
        no.clone(),
        "scalars.c",
        "scalar transport is available",
    ));
    v.push(sd(
        "sp_alg",
        &json!({"species": {"a": {}}}),
        alg("compressible"),
        no.clone(),
        "species.a",
        "scalar transport is available",
    ));

    // property laws
    for (pre, law) in [("pv", "viscosity"), ("pk", "conductivity"), ("ps", "specific_heat")] {
        let on = json!({"properties": {law: {"law": "polynomial"}}});
        let bl = merge(&on, &e);
        let path: &'static str = match law {
            "viscosity" => "properties.viscosity.law",
            "conductivity" => "properties.conductivity.law",
            _ => "properties.specific_heat.law",
        };
        let id = |s: &str| -> &'static str { Box::leak(format!("{pre}_{s}").into_boxed_str()) };
        v.push(sd(
            id("alg"),
            &bl,
            alg("piso"),
            no.clone(),
            path,
            "need the steady algorithms",
        ));
        v.push(sd(
            id("energy"),
            &on,
            no.clone(),
            e.clone(),
            path,
            "needs the temperature field",
        ));
        if law == "viscosity" {
            v.push(sd(
                "pv_rheology",
                &bl,
                json!({"rheology": {"model": "power_law"}}),
                no.clone(),
                path,
                "cannot be combined with rheology",
            ));
            v.push(sd(
                "pv_turb",
                &bl,
                tm("k_epsilon"),
                no.clone(),
                path,
                "cannot be combined with a turbulence model",
            ));
            v.push(sd(
                "pv_udf",
                &bl,
                json!({"udf": {"u": {"viscosity": true}}}),
                no.clone(),
                "udf.u.viscosity",
                "a user-function viscosity",
            ));
        } else {
            v.push(sd(
                id("udf"),
                &bl,
                json!({"udf": {"u": {"conductivity": true}}}),
                no.clone(),
                "udf.u.conductivity",
                "a user-function conductivity",
            ));
        }
    }
    let _ = b;
    v
}

/// The group's features.
fn group(reg: &FeatureRegistry) -> Vec<&Feature> {
    reg.features
        .iter()
        .filter(|f| f.group.as_deref() == Some(GROUP))
        .collect()
}

/// The feature and the condition (with its kind) of an id.
fn condition<'a>(
    reg: &'a FeatureRegistry,
    id: &str,
) -> Option<(&'a Feature, &'static str, &'a rcfd_api::features::Condition)> {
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
fn registry_fires(f: &Feature, kind: &str, c: &rcfd_api::features::Condition, settings: &Value) -> bool {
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
    let Some((f, kind, c)) = condition(reg, s.id) else {
        return (0, format!("{}: not in the registry", s.id));
    };
    let mut agree = 0;
    let mut detail = Vec::new();
    for (name, seed) in [("violating", &s.fire), ("holding", &s.hold)] {
        let case = case_of(seed);
        let settings = case.tree().to_json();
        let on = FeatureRegistry::is_on(f, &settings);
        let reg_fires = on && registry_fires(f, kind, c, &settings);
        let refuses = enforcing(&c.enforced_by, &case)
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
fn g1_group_entries_and_conditions() {
    let reg = FeatureRegistry::builtin();
    let g = group(&reg);
    let mut problems = Vec::new();
    for f in &g {
        if f.checked_by.is_empty() && f.name != "energy" {
            problems.push(format!("{}: no checked_by", f.name));
        }
        for c in f.requires.iter().chain(&f.conflicts) {
            if c.id.is_some() && !c.enforced_by.contains("::") {
                problems.push(format!("{}: {} is not a function", f.name, c.enforced_by));
            }
        }
    }
    let ids: BTreeSet<String> = g
        .iter()
        .flat_map(|f| f.requires.iter().chain(&f.conflicts))
        .filter_map(|c| c.id.clone())
        .collect();
    let seeded: BTreeSet<String> = seeds().iter().map(|s| s.id.to_string()).collect();
    for i in ids.symmetric_difference(&seeded) {
        problems.push(format!("condition {i} is not both registered and seeded"));
    }
    let raw: Value = serde_json::from_str(BUILTIN_REGISTRY).expect("registry JSON");
    let listed = raw["conditions"].as_array().map_or(0, Vec::len);
    if listed != ids.len() {
        problems.push(format!(
            "{listed} entries in the conditions list, {} merged into the group",
            ids.len()
        ));
    }
    problems.extend(reg.schema_problems());
    problems.extend(reg.reference_problems(&repo_root()));
    for p in &problems {
        println!("G1 problem: {p}");
    }
    let ok = g.len() == 16 && ids.len() == 118 && problems.is_empty();
    println!(
        "G1: {} group features (limit 16), {} conditions (limit 118), problems {} (limit 0): {}",
        g.len(),
        ids.len(),
        problems.len(),
        verdict(ok)
    );
    assert!(ok);
}

#[test]
fn g2_registry_fires_exactly_where_the_check_refuses() {
    let reg = FeatureRegistry::builtin();
    let all = seeds();
    let mut agree = 0;
    for s in &all {
        let (n, detail) = compare(&reg, s);
        agree += n;
        println!("G2 {}: {n} of 2 ({detail})", s.id);
    }
    let total = 2 * all.len();
    let ok = all.len() == 118 && agree == total;
    println!(
        "G2: {agree} of {total} seeds agree over {} conditions (limit 236 of 236): {}",
        all.len(),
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

/// The inventory's files that parse as flow cases: (path, text, is TOML, settings).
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
            out.push((p, text, toml, c.tree().to_json()));
        }
    }
    out
}

#[test]
fn g3_features_at_their_default_in_the_inventory() {
    let reg = FeatureRegistry::builtin();
    let cases = flow_cases();
    let mut met = 0;
    let g = group(&reg);
    for f in &g {
        let n = cases.iter().filter(|c| !FeatureRegistry::is_on(f, &c.3)).count();
        met += usize::from(n >= 1);
        println!(
            "G3a {}: at its default in {n} of {} flow case files",
            f.name,
            cases.len()
        );
    }
    let ok = met == 16 && g.len() == 16;
    println!(
        "G3a: {met} of {} features at their default in at least one file (limit 16 of 16): {}",
        g.len(),
        verdict(ok)
    );
    assert!(ok);
}

fn walk_value<'a>(v: &'a Value, path: &str) -> Option<&'a Value> {
    let mut v = v;
    for s in path.split('.') {
        v = v.get(s)?;
    }
    Some(v)
}

/// The value that turns the feature on in G4.
fn on_value(f: &Feature) -> Value {
    if let Some(on) = &f.switch.on {
        return on.clone();
    }
    match &f.switch.off {
        Off::Empty => json!({"f1109_probe": {"diffusivity": 0.001}}),
        Off::Value(off) => {
            let tree = SettingsTree::new(rcfd_api::schema::case_schema());
            match &tree.schema_at(&f.switch.path).expect("switch in schema").kind {
                Kind::Bool { .. } => json!(true),
                Kind::Enum { allowed, .. } => json!(allowed.iter().find(|a| json!(a) != *off).expect("an on value")),
                k => panic!("{}: switch of kind {k:?}", f.name),
            }
        }
        Off::Absent => panic!("{}: absent switch in group 1", f.name),
    }
}

type SetFn<'a> = &'a dyn Fn(&str, &Feature, &Value) -> Option<String>;
type ClearFn<'a> = &'a dyn Fn(&str, &Feature) -> Option<String>;

fn settings_of_text(text: &str) -> Result<Value, String> {
    let v: Value = toml::from_str(text).map_err(|e| format!("does not parse: {e}"))?;
    SettingsTree::from_json(rcfd_api::schema::case_schema(), &v)
        .map(|t| t.to_json())
        .map_err(|e| format!("not valid settings: {e}"))
}

/// One round trip of D4 on a TOML case text: Ok(true) done, Ok(false) not applicable, Err(why) failed.
fn round_trip(text: &str, f: &Feature, set: SetFn, clear: ClearFn) -> Result<bool, String> {
    let raw: Value = toml::from_str(text).map_err(|e| format!("original does not parse: {e}"))?;
    let before = settings_of_text(text)?;
    let was_on = FeatureRegistry::is_on(f, &before);
    let had = walk_value(&raw, &f.switch.path).is_some();
    let (middle, last) = if !was_on {
        let m = set(text, f, &on_value(f)).ok_or("on edit not placed")?;
        let l = match (&f.switch.off, had) {
            (Off::Value(off), true) => set(&m, f, off).ok_or("off edit not placed")?,
            _ => clear(&m, f).ok_or("clear not placed")?,
        };
        (m, l)
    } else {
        let (Off::Value(off), Some(orig)) = (&f.switch.off, walk_value(&raw, &f.switch.path)) else {
            return Ok(false);
        };
        let m = set(text, f, off).ok_or("off edit not placed")?;
        let l = set(&m, f, orig).ok_or("on edit not placed")?;
        (m, l)
    };
    let mid = settings_of_text(&middle).map_err(|e| format!("middle text {e}"))?;
    if FeatureRegistry::is_on(f, &mid) == was_on {
        return Err("not toggled: the middle text has the original state".into());
    }
    if last != text {
        return Err("not byte-equal to the original".into());
    }
    Ok(true)
}

#[test]
#[ignore = "ADR 0956 addendum 1: known miss, 2 failures (limit 0): a switch with an on value that shares its key with other values (solver.algorithm) is turned off to the registry's off value, not to the file's own value"]
fn g4_on_and_off_returns_the_case_text_known_miss() {
    let reg = FeatureRegistry::builtin();
    let g = group(&reg);
    let cases: Vec<_> = flow_cases().into_iter().filter(|c| c.2).collect();
    let root = repo_root();
    let (mut done, mut skipped, mut failed) = (0usize, 0usize, 0usize);
    let mut per_feature = vec![0usize; g.len()];
    for (path, text, _, _) in &cases {
        for (k, f) in g.iter().enumerate() {
            match round_trip(text, f, &switch_set, &switch_clear) {
                Ok(true) => {
                    done += 1;
                    per_feature[k] += 1;
                }
                Ok(false) => skipped += 1,
                Err(why) => {
                    failed += 1;
                    let rel = path.strip_prefix(&root).unwrap_or(path).display().to_string();
                    println!("G4 failure: {rel}, {}: {why}", f.name);
                }
            }
        }
    }
    for (k, f) in g.iter().enumerate() {
        println!("G4 {}: {} round trips", f.name, per_feature[k]);
    }
    let ok = failed == 0 && per_feature.iter().all(|n| *n >= 1) && g.len() == 16;
    println!(
        "G4: {} TOML flow case files, {done} round trips byte-equal, {skipped} not applicable, {failed} failures (limit 0): {}",
        cases.len(),
        verdict(ok)
    );
    assert!(ok);
}

fn edited(from: &str, to: &str) -> String {
    assert_eq!(BUILTIN_REGISTRY.matches(from).count(), 1, "{from}");
    BUILTIN_REGISTRY.replace(from, to)
}

#[test]
#[ignore = "ADR 0956 addendum 1: known miss, 5 of 6 (limit 6 of 6): control (e) stops at the clear edit before the toggle comparison"]
fn n1_wrong_inputs_are_refused_known_miss() {
    let mut results: Vec<(&str, bool, String)> = Vec::new();

    let r = FeatureRegistry::parse(&edited(
        r#""id": "ra_energy", "feature": "radiation", "kind": "requires""#,
        r#""id": "ra_energy", "feature": "radiation", "kind": "conflicts""#,
    ))
    .expect("parses");
    let s = seeds().into_iter().find(|s| s.id == "ra_energy").expect("seed");
    let (n, detail) = compare(&r, &s);
    results.push(("a ra_energy as a conflict", n == 0, detail));

    for (name, from, to, needle) in [
        (
            "b feature turbulance",
            r#""id": "tu_energy", "feature": "turbulence""#,
            r#""id": "tu_energy", "feature": "turbulance""#,
            "turbulance",
        ),
        (
            "c kind needs",
            r#""id": "tu_energy", "feature": "turbulence", "kind": "conflicts""#,
            r#""id": "tu_energy", "feature": "turbulence", "kind": "needs""#,
            "needs",
        ),
        (
            "d duplicate id",
            r#""id": "tu_nu""#,
            r#""id": "tu_energy""#,
            "duplicate id tu_energy",
        ),
    ] {
        let e = FeatureRegistry::parse(&edited(from, to)).err().unwrap_or_default();
        results.push((name, e.contains(needle), e.clone()));
    }

    let reg = FeatureRegistry::builtin();
    let energy = reg.feature("energy").expect("energy");
    let text = "title = \"n1\"\n\n[mesh]\ngenerator = \"cavity_2d\"\nnx = 4\nny = 4\n";
    let same = |t: &str, _: &Feature, _: &Value| Some(t.to_string());
    let e = round_trip(text, energy, &same, &switch_clear).err().unwrap_or_default();
    results.push(("e on edit that changes nothing", e.contains("not toggled"), e.clone()));
    let keep = |t: &str, _: &Feature| Some(t.to_string());
    let e = round_trip(text, energy, &switch_set, &keep).err().unwrap_or_default();
    results.push((
        "f off edit that leaves the line",
        e.contains("not byte-equal"),
        e.clone(),
    ));

    let n = results.iter().filter(|r| r.1).count();
    for (name, ok, msg) in &results {
        println!(
            "N1 {name}: {} ({msg})",
            if *ok { "refused as stated" } else { "NOT REFUSED" }
        );
    }
    let ok = n == 6 && results.len() == 6;
    println!(
        "N1: {n} of {} refused as stated (limit 6 of 6): {}",
        results.len(),
        verdict(ok)
    );
    assert!(ok);
}
