//! F-1275 (ADR 1348): solids in a flow solved by the coupled algorithm give no error in `validate_case` (V1, V2, A1, A2, N1),
//! and every case with solids that the engine refuses, or that no record has verified, keeps an error at its key (R1 to R3).
//! `start_run` itself is checked in `coupled_solids_start_f1275.rs` of `rcfd-mcp`. Every value is printed.

#[path = "coupled_solids_f1275/cases.rs"]
#[allow(dead_code)]
mod cases;

use cases::*;
use rcfd_api::case::Case;
use rcfd_api::rules::RuleSet;
use rcfd_api::sim::Simulation;
use rcfd_api::validate_case::{validate, Input};
use serde_json::Value;
use std::path::Path;

fn parse(text: &str) -> Case {
    Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}"))
}

/// The error-level diagnostics.
fn errors(text: &str) -> Vec<Value> {
    let here = Path::new(".");
    let mut all = validate(&Input {
        text,
        is_json: false,
        solid: false,
        base_dir: here,
        root: here,
        confine: &|_, _| Ok(()),
    })
    .diagnostics;
    all.retain(|d| d["severity"] == "error");
    all
}

fn names(errors: &[Value]) -> Vec<String> {
    let text = |v: &Value| v.as_str().unwrap_or_default().to_string();
    errors
        .iter()
        .map(|d| format!("{} {}", text(&d["code"]), text(&d["path"])))
        .collect()
}

/// Does the engine refuse the case, reading it or building it?
fn refused(text: &str) -> bool {
    Case::parse_toml(text).map_or(true, |c| Simulation::new(&c).is_err())
}

fn row(ok: &mut bool, id: &str, holds: bool, measured: &str) {
    println!("{id}: {measured} {}", if holds { "met" } else { "MISSED" });
    *ok &= holds;
}

#[test]
fn v1_v2_n1_the_three_cases_have_no_error() {
    // SV001 as it was before F-1275
    let before = RuleSet::parse(
        r#"{"format": "rcfd-setup-rules", "version": 1, "rules": [{"id": "SV001", "name": "solids need frozen flow",
        "severity": "error", "category": "models", "path": "solver.frozen_flow", "message": "as before",
        "when": {"all": [{"count": "solids", "op": "ge", "value": 1}, {"path": "solver.frozen_flow", "op": "eq", "value": false}]}}]}"#,
    )
    .unwrap();
    let mut ok = true;
    for (name, text) in three() {
        let e = names(&errors(&text));
        row(&mut ok, &format!("V1 {name}"), e.is_empty(), &format!("errors {e:?}"));
        let case = parse(&text);
        let (code, _) = rcfd_api::runctl::check_only(&case);
        row(&mut ok, &format!("V2 {name}"), code == 0, &format!("exit code {code}"));
        let old = before.evaluate(&case.tree.to_json(), None).len();
        row(
            &mut ok,
            &format!("N1 {name}"),
            old == 1,
            &format!("SV001 as it was fires {old} time(s)"),
        );
    }
    assert!(ok);
}

/// The duct with a contact resistance of 0.1 between the fluid and its wall, and the exact temperature at its ends.
fn resisted(nf: usize) -> String {
    duct(nf).replace("0.625 [K]", "0.725 [K]")
        + "[thermal_interfaces.gap]\nsolid_a = \"wall\"\nsolid_b = \"fluid\"\nresistance = 0.1\n"
}

#[test]
fn a1_what_the_coupled_algorithm_solves_beside_solids_is_accepted() {
    let force = "conductivity = 1.0\nbody_force = [0.01, 0.0, 0.0]\n[energy]";
    let convective = "temperature = \"convection\"\nheat_transfer_coefficient = 2.0\nfree_stream_temperature = 300.0";
    let list = [
        ("body force", with(&duct(8), "conductivity = 1.0\n[energy]", force)),
        ("buoyancy", cavity(12, 10, nearest_cell(12, 10, 1.2, 0.6, 0.5))),
        ("contact resistance", resisted(8)),
        (
            "convective wall",
            with(
                &duct(8),
                "temperature = \"heat_flux\"\nheat_flux_value = 1.0",
                convective,
            ),
        ),
    ];
    let mut ok = true;
    for (name, text) in list {
        let e = names(&errors(&text));
        let mut s = Simulation::new(&parse(&text)).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        for _ in 0..3 {
            s.step();
        }
        let failure = s.failure().map(|f| format!("{f:?}"));
        let holds = e.is_empty() && failure.is_none() && s.iteration() == 3;
        let measured = format!("errors {e:?}, {} steps, failure {failure:?}", s.iteration());
        row(&mut ok, &format!("A1 {name}"), holds, &measured);
    }
    assert!(ok);
}

#[test]
fn a2_a_contact_resistance_in_a_solved_flow_against_its_closed_form() {
    let nf = 16;
    let mut s = Simulation::new(&parse(&resisted(nf))).unwrap();
    while !s.is_done() {
        s.step();
    }
    assert!(s.failure().is_none(), "{:?}", s.failure());
    let (t, ux) = (s.field("T").unwrap(), s.field("ux").unwrap());
    let cc = s.geom.mesh.cell_centres();
    // the column of cells right of x = 1: outer surface less bulk, as D1 of ADR 0029
    let (mut num, mut den, mut top) = (0.0, 0.0, (0.0, 0.0));
    for i in (0..cc.len()).filter(|&i| (cc[i][0] - 1.125).abs() < 1e-9) {
        if cc[i][1] < 1.0 {
            num += ux[i] * t[i];
            den += ux[i];
        }
        if cc[i][1] > top.0 {
            top = (cc[i][1], t[i] + 1.0 / 10.0 * 0.5 / nf as f64);
        }
    }
    let (got, exact) = (top.1 - num / den, 17.0 / 35.0 + 0.5 / 10.0 + 0.1);
    let error = (got - exact).abs() / exact;
    let mut ok = true;
    let measured = format!("{got:.6} against {exact:.6}, {error:.3e} (limit <= 1e-2)");
    row(&mut ok, "A2", error <= 1e-2, &measured);
    assert!(ok);
}

#[test]
fn r1_a_segregated_algorithm_keeps_its_three_errors() {
    let mut ok = true;
    for name in ["simple", "simplec", "piso", "pimple"] {
        let text = algorithm(&duct(8), name);
        let e = names(&errors(&text));
        let wanted = ["VC101 solver.frozen_flow", "SV001 solver.frozen_flow", "VC240 solids"];
        let holds = wanted.iter().all(|w| e.iter().any(|x| x == w)) && refused(&text);
        row(&mut ok, &format!("R1 {name}"), holds, &format!("{e:?}"));
    }
    assert!(ok);
}

#[test]
fn r2_what_the_engine_refuses_keeps_an_error_at_its_key() {
    let d = duct(8);
    let solver = "max_iterations = 3000";
    let uniform = "velocity_value = [1.0, 0.0, 0.0]";
    let profile = "velocity_expression_x = \"if(y < 1 [m], 1.5 [m/s] * (1 - (y / 1 [m])^2), 0 [m/s])\"";
    let list = [
        (
            "solver.frozen_flow",
            with(&d, solver, "max_iterations = 3000\nfrozen_flow = true"),
        ),
        ("solids", with(&d, "enabled = true", "enabled = false")),
        ("turbulence.model", format!("{d}[turbulence]\nmodel = \"k_epsilon\"\n")),
        ("rheology.model", format!("{d}[rheology]\nmodel = \"power_law\"\n")),
        ("scalars", format!("{d}[scalars.c]\n")),
        (
            "zone_sources.q",
            format!("{d}[zone_sources.q]\ntarget = \"temperature\"\nvalue = 1.0\nzone = \"all\"\n"),
        ),
        ("solver.p_ref_cell", cavity(60, 50, 0)),
        ("solids.slab.zone", split()),
        ("boundaries.xmin.velocity", with(&d, profile, uniform)),
        (
            "boundaries.xmax.pressure",
            with(
                &d,
                "pressure = \"fixed\"\npressure_value = 0.0",
                "pressure = \"zero_gradient\"",
            ),
        ),
    ];
    let mut ok = true;
    for (key, text) in list {
        let e = names(&errors(&text));
        let at_key = e.iter().any(|x| x.split_once(' ').is_some_and(|(_, p)| p == key));
        let holds = at_key && refused(&text) && !e.iter().any(|x| x.starts_with("SV001"));
        row(&mut ok, &format!("R2 {key}"), holds, &format!("{e:?}"));
    }
    assert!(ok);
}

#[test]
fn r3_an_mrf_zone_and_a_mixing_plane_are_refused_beside_solids_only() {
    let plane = "[mixing_plane]\nenabled = true\nupstream_patch = \"xmax\"\ndownstream_patch = \"xmin\"\nbands = 4\ntransient_coupled = true\n";
    let mut ok = true;
    for (key, more) in [("sources.rotor.type", MRF), ("mixing_plane.enabled", plane)] {
        let count = |text: String| {
            let e = errors(&(text + more));
            let ours =
                |d: &&Value| d["path"] == key && d["message"].as_str().is_some_and(|m| m.contains("solid zones"));
            e.iter().filter(ours).count()
        };
        let (with_solids, without) = (count(duct(8)), count(duct_plain(8)));
        let measured = format!("{with_solids} error(s) with solids, {without} without");
        row(
            &mut ok,
            &format!("R3 {key}"),
            with_solids == 1 && without == 0,
            &measured,
        );
    }
    assert!(ok);
}
