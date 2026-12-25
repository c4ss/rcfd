//! F-1380 (ADR 1471 K1): the case key `solver.central_implicit`: a case with it gives the bits of the library call, at its default
//! it stays out of the hash and the text, and it is refused where nothing reads it.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;

const KEY: &str = "solver.central_implicit";

/// A cavity of 12 x 12 cells with a moving lid.
fn text(solver: &str, tables: &str) -> String {
    let walls: String = (["xmin", "xmax", "ymin", "ymax"].iter())
        .map(|w| {
            let speed = if *w == "ymax" { "1.0" } else { "0.0" };
            format!("[boundaries.{w}]\nvelocity = \"fixed\"\nvelocity_value = [{speed}, 0.0, 0.0]\n")
        })
        .collect();
    let mesh = "[mesh]\ngenerator = \"box_2d\"\nnx = 12\nny = 12\n[physics]\nnu = 1e-4\n";
    format!("{mesh}{walls}[solver]\n{solver}\n{tables}")
}

fn parse(text: &str) -> Case {
    Case::parse_toml(text).unwrap_or_else(|d| panic!("{d:#?}"))
}

const PISO: &str =
    "algorithm = \"piso\"\nconvection = \"central\"\ntime_scheme = \"bdf2\"\ndt = 0.05\nend_time = 1.0\n";
const ON: &str = "central_implicit = true\n";

#[test]
fn k1_the_key_is_the_library_option() {
    let run = |keys: &str, library: bool| {
        let mut sim = Simulation::new(&parse(&text(&format!("{PISO}{keys}"), ""))).unwrap_or_else(|d| panic!("{d:#?}"));
        if library {
            sim.pimple_solver_mut().unwrap().settings.central_implicit = true;
        }
        for _ in 0..10 {
            sim.step();
            assert!(sim.failure().is_none(), "{:?}", sim.failure());
        }
        let s = sim.pimple_solver().unwrap();
        (s.u.values.iter().flatten().chain(&s.p.values).chain(&s.phi))
            .map(|v| v.to_bits())
            .collect::<Vec<_>>()
    };
    let (default, key) = (run("", false), run(ON, false));
    assert!(key == run("", true), "the key is not the library option");
    assert!(key != default, "the key changes nothing");
}

#[test]
fn k1_the_default_stays_out_of_the_hash_and_the_text() {
    let of = |keys: &str| {
        let c = parse(&text(&format!("{PISO}{keys}"), ""));
        (c.tree.content_hash(), c.to_toml())
    };
    let without = of("");
    assert!(!without.1.contains("central_implicit"));
    assert!(of("central_implicit = false") == without);
    let on = of(ON);
    assert!(on.0 != without.0);
    assert_eq!(parse(&on.1).tree.content_hash(), on.0);
}

#[test]
fn k1_the_refusals_at_the_key() {
    let with = |algorithm: &str, convection: &str, tables: &str| {
        text(
            &format!("algorithm = \"{algorithm}\"\nconvection = \"{convection}\"\n{ON}"),
            tables,
        )
    };
    let at = |text: &str| {
        let d = match Case::parse_toml(text) {
            Ok(c) => c.semantic_errors(),
            Err(d) => d,
        };
        d.into_iter().find(|x| x.path == KEY).map(|x| x.message)
    };
    for (what, text) in [
        ("simplec", with("simplec", "central", "")),
        ("linear_upwind", with("piso", "linear_upwind", "")),
        (
            "variable density",
            with("pimple", "central", "[fluid]\ndensity = \"ideal_gas\"\n"),
        ),
        ("VOF", with("piso", "central", "[multiphase]\nenabled = true\n")),
        ("overset", with("piso", "central", "[mesh.overset]\n")),
    ] {
        println!(
            "K1 {what}: {}",
            at(&text).unwrap_or_else(|| panic!("{what}: nothing at {KEY}"))
        );
    }
    for clean in [with("piso", "central", ""), with("pimple", "blended", "")] {
        assert_eq!(at(&clean), None);
    }
}
