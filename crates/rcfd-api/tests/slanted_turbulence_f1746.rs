//! F-1746, ADR 1802: the key `turbulence.slanted_diffusion`, row R1. The exact solutions are in
//! `rcfd-turb/tests/slanted_diffusion_f1746.rs`. Every case text is a `format!` template, so `rules_w19c` E2 does not evaluate it.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;

const KEY: &str = "turbulence.slanted_diffusion";
const ALWAYS: &str = "slanted_diffusion = \"always\"\n";
const SECOND_ORDER: &str = "convection = \"linear_upwind\"\n";
const MODELS: [&str; 4] = ["k_epsilon", "k_omega_sst", "k_omega_wilcox", "spalart_allmaras"];

/// Flow between two plates on free tetrahedra; `more` goes into the turbulence table, `solver` into the solver table.
fn plates(model: &str, more: &str, solver: &str) -> String {
    let file = format!("{}/tests/data/f1747_free_tetrahedra.msh", env!("CARGO_MANIFEST_DIR")).replace('\\', "/");
    format!(
        "[mesh]\nsource = \"file\"\nfile = \"{file}\"\n[physics]\nnu = 1e-3\nrho = 1.0\n\
         [boundaries.zmin]\nvelocity = \"symmetry\"\n[boundaries.zmax]\nvelocity = \"symmetry\"\n\
         [boundaries.ymin]\nvelocity = \"fixed\"\n[boundaries.ymax]\nvelocity = \"fixed\"\n\
         [boundaries.xmin]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n\
         [boundaries.xmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n\
         [solver]\nalgorithm = \"simplec\"\n{solver}\
         [turbulence]\nmodel = \"{model}\"\nk_initial = 0.01\nomega_initial = 10.0\nepsilon_initial = 0.01\n{more}"
    )
}

fn parse(text: &str) -> Case {
    Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

fn bits(text: &str) -> Vec<u64> {
    let mut sim = Simulation::new(&parse(text)).unwrap_or_else(|e| panic!("{e:?}"));
    sim.run(20);
    assert!(sim.failure().is_none(), "{:?}", sim.failure());
    let all = ["ux", "p"].map(|f| sim.field(f).unwrap().iter().map(|v| v.to_bits()).collect::<Vec<_>>());
    all.concat()
}

#[test]
fn r1_the_default_written_out_changes_nothing() {
    let [plain, written, with] = ["", "slanted_diffusion = \"by_scheme\"\n", ALWAYS].map(|k| plates(MODELS[1], k, ""));
    let [a, b, c] = [&plain, &written, &with].map(|t| parse(t));
    assert_eq!(a.tree.content_hash(), b.tree.content_hash());
    assert_eq!(a.to_toml(), b.to_toml());
    assert!(!a.to_toml().contains("slanted_diffusion"));
    assert_ne!(a.tree.content_hash(), c.tree.content_hash());
    assert!(c.to_toml().contains("slanted_diffusion"));
    assert_eq!(bits(&plain), bits(&written));
}

#[test]
fn r1_it_acts_where_the_scheme_has_no_gradient_and_only_there() {
    for model in MODELS {
        let [off, on] = ["", ALWAYS].map(|k| bits(&plates(model, k, "")));
        assert_ne!(off, on, "{model}: the key does nothing with upwind");
        let [off, on] = ["", ALWAYS].map(|k| bits(&plates(model, &format!("{SECOND_ORDER}{k}"), "")));
        assert_eq!(off, on, "{model}: linear_upwind has the part already");
    }
}

#[test]
fn r1_the_gradient_options_act_on_the_part() {
    let options = "gradient_boundary = \"dropped\"\ngradient_equations = { turbulence = true }\n";
    let [without, with] = ["", ALWAYS].map(|k| Simulation::new(&parse(&plates(MODELS[1], k, options))));
    assert!(without.is_err(), "no part for the options to act on");
    assert!(with.is_ok(), "{:?}", with.err());
}

#[test]
fn r1_refused_where_it_was_not_tried() {
    let base = plates(MODELS[1], ALWAYS, "");
    let algorithm = |name: &str| base.replace("\"simplec\"", &format!("\"{name}\""));
    let cases = [
        ("laminar", plates("laminar", ALWAYS, "")),
        ("rsm", plates("rsm", ALWAYS, "")),
        ("smagorinsky", plates("smagorinsky", ALWAYS, "")),
        ("coupled", algorithm("coupled")),
        ("piso", algorithm("piso")),
        ("pimple", algorithm("pimple")),
        ("compressible", algorithm("compressible")),
        ("fluid.density", format!("{base}[fluid]\ndensity = \"ideal_gas\"\n")),
        ("multiphase.enabled", format!("{base}[multiphase]\nenabled = true\n")),
        ("frozen_flow", plates(MODELS[1], ALWAYS, "frozen_flow = true\n")),
        ("mrf", format!("{base}[sources.turning]\ntype = \"mrf\"\n")),
        ("fan", format!("{base}[components.fan]\ntype = \"fan\"\n")),
    ];
    for (what, text) in cases {
        let found = Case::parse_toml(&text).expect_err(what);
        let mine: Vec<_> = found.iter().filter(|d| d.path == KEY).collect();
        assert_eq!(mine.len(), 1, "R1 {what}: {found:?}");
        assert!(mine[0].message.contains(what), "R1 {what}: {}", mine[0].message);
    }
    parse(&base);
}
