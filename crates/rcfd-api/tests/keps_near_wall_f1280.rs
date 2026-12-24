//! F-1280 (ADR 1481): `turbulence.wall_function = "non_equilibrium"` and `turbulence.wall_epsilon_rows` in the case tree: the
//! located errors (S1) and a run from the tree against a library run (S2).

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_turb::kepsilon::{WallEpsilonRows, WallFunction};
use rcfd_turb::model::KEpsilonModel;
use rcfd_turb::{ModelContext, TurbulenceModel};
use std::sync::Arc;

const KE: &str = include_str!("../../../cases/channel/kepsilon_channel.toml");
const SST: &str = include_str!("../../../cases/channel/sst_channel.toml");

/// The k-epsilon channel with the wall function `wf` and more turbulence keys.
fn ke(wf: &str, extra: &str) -> String {
    let base = KE.replace("\r\n", "\n");
    let old = "wall_function = \"standard\"\n";
    assert_eq!(base.matches(old).count(), 1);
    base.replace(old, &format!("wall_function = \"{wf}\"\n{extra}\n"))
}

fn errors(text: &str) -> Vec<(String, String)> {
    match Case::parse_toml(text) {
        Ok(_) => Vec::new(),
        Err(e) => e.into_iter().map(|d| (d.path, d.message)).collect(),
    }
}

fn has(text: &str, path: &str, word: &str) {
    let e = errors(text);
    assert!(
        e.iter().any(|(p, m)| p == path && m.contains(word)),
        "{path} / {word}: {e:?}"
    );
}

#[test]
fn s1_accepted_values_and_located_errors() {
    for wf in ["standard", "scalable", "enhanced", "non_equilibrium"] {
        for rows in ["penalty", "exact"] {
            let e = errors(&ke(wf, &format!("wall_epsilon_rows = \"{rows}\"")));
            assert!(e.is_empty(), "{wf} {rows}: {e:?}");
        }
    }
    let ne = |extra: &str| ke("non_equilibrium", extra);
    has(
        &ne("roughness_height = 1.0e-3"),
        "turbulence.roughness_height",
        "non_equilibrium",
    );
    has(
        &ne("wall_epsilon_rows = \"none\""),
        "turbulence.wall_epsilon_rows",
        "none",
    );
    let sst = |extra: &str| {
        SST.replace("\r\n", "\n")
            .replace("omega_initial = 39.5", &format!("omega_initial = 39.5\n{extra}"))
    };
    assert!(errors(&sst("")).is_empty());
    has(
        &sst("wall_function = \"non_equilibrium\""),
        "turbulence.wall_function",
        "k_epsilon only",
    );
    has(
        &sst("wall_epsilon_rows = \"exact\""),
        "turbulence.wall_epsilon_rows",
        "k_epsilon only",
    );
    // the transient algorithm: refused for the non-equilibrium function alone
    let pimple = |text: String| {
        let mut out = text.clone();
        for a in ["simplec", "simple"] {
            out = out.replace(&format!("algorithm = \"{a}\""), "algorithm = \"pimple\"");
        }
        assert_ne!(out, text, "the case names its algorithm");
        out
    };
    has(&pimple(ne("")), "turbulence.wall_function", "steady algorithms");
    let e = errors(&pimple(ke("standard", "wall_epsilon_rows = \"exact\"")));
    assert!(e.iter().all(|(p, _)| !p.starts_with("turbulence.wall")), "{e:?}");
}

fn run60(text: &str) -> Simulation {
    let c = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}"));
    let mut s = Simulation::new(&c).unwrap_or_else(|e| panic!("{e:?}"));
    for _ in 0..60 {
        s.step();
    }
    s
}

fn max_diff(a: &Simulation, b: &Simulation) -> f64 {
    let mut m = 0.0f64;
    for n in ["ux", "p", "nut", "k", "epsilon"] {
        let (x, y) = (a.field(n).unwrap(), b.field(n).unwrap());
        assert!(x.len() == y.len() && x.iter().all(|v| v.is_finite()));
        m = x.iter().zip(&y).fold(m, |m, (p, q)| m.max((p - q).abs()));
    }
    m
}

/// The channel with a registered model that is built by library calls; the plugin path takes no k-epsilon keys.
fn library(name: &'static str, wf: WallFunction, rows: WallEpsilonRows) -> String {
    let build = move |ctx: &ModelContext| {
        let mut c = ctx.clone();
        (c.k0, c.eps0) = (1.0, 0.36); // the values of the case file
        let mut m = KEpsilonModel::new(&c)?;
        m.m.wall_function = wf;
        m.m.wall_epsilon_rows = rows;
        Ok(Box::new(m) as Box<dyn TurbulenceModel>)
    };
    rcfd_turb::register_model(name, "library run (test)", Arc::new(build));
    let own = ["wall_function", "variant", "k_initial", "epsilon_initial"];
    KE.replace("\r\n", "\n")
        .replace(
            "model = \"k_epsilon\"",
            &format!("model = \"plugin\"\nplugin = \"{name}\""),
        )
        .lines()
        .filter(|l| !own.iter().any(|k| l.trim_start().starts_with(&format!("{k} ="))))
        .map(|l| format!("{l}\n"))
        .collect()
}

#[test]
fn s2_tree_run_equals_library_run() {
    let (ne, exact) = (WallFunction::NonEquilibrium, "wall_epsilon_rows = \"exact\"");
    let plain = run60(&ke("standard", ""));
    for (label, tree, lib) in [
        (
            "non-equilibrium",
            ke("non_equilibrium", ""),
            library("f1280_ne", ne, WallEpsilonRows::Penalty),
        ),
        (
            "exact rows",
            ke("standard", exact),
            library("f1280_exact", WallFunction::Standard, WallEpsilonRows::Exact),
        ),
    ] {
        let run = run60(&tree);
        let (d, effect) = (max_diff(&run, &run60(&lib)), max_diff(&run, &plain));
        println!("S2 {label}: tree against library {d:.2e}; against the default {effect:.2e}");
        assert!(d <= 1e-12, "{label}: {d:e}");
        assert!(effect > 0.0, "{label}: the key changed nothing");
    }
}
