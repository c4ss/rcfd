//! F-1486 (ADR 1614, amendment 2): omega of k_omega_sst runs away with `upwind` on the small sliding sector of F-1452 with `bdf2`,
//! and the message says what kept it in its range. M1 the sentence, M2 that it is true, M3 who gets it, M4 the rule SV309.
#[path = "f1452/mod.rs"]
mod f1452;

use f1452::{bdf2, change, piso, text, SST};
use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_api::turbulence_range::{RangeWatch, Runaway};
use serde_json::json;

const ADVICE: &str = "; ADR 1614: k_omega_sst with turbulence.wall_omega = \"automatic\" can do this with any turbulence.convection, from the cells at the wall; in a sliding ring with 4 cells across each side a quarter of the time step, or wall_omega = \"low_re\", kept omega in its range";
const OLD: &str = "has no limiter: use \"tvd_van_leer\", or \"upwind\", the default (ADR 1415)";
const NO_GUARANTEE: &str = "; ADR 1614: \"upwind\" is no guarantee, omega of k_omega_sst ran away with it too";

fn sector() -> String {
    piso(&bdf2(&text(true))) + SST
}

/// The runaway of the first `steps` steps, if any.
fn run(t: &str, steps: usize) -> Option<Runaway> {
    let case = Case::parse_toml(t).unwrap_or_else(|e| panic!("{e:?}"));
    let mut s = Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}"));
    for _ in 0..steps {
        s.step();
        if s.turbulence_runaway().is_some() {
            break;
        }
        assert!(s.failure().is_none(), "{:?}", s.failure());
    }
    s.turbulence_runaway().cloned()
}

#[test]
fn m1_the_message_says_what_kept_omega_in_its_range() {
    let r = run(&sector(), 20).expect("a runaway");
    println!("M1 {}", r.message());
    assert_eq!((r.quantity.as_str(), r.step, r.cell), ("omega", 9, 50));
    assert!(r.message().ends_with(ADVICE), "{}", r.message());
}

#[test]
fn m2_the_advice_is_true_on_that_mesh() {
    let quarter = change(&sector(), "dt = 0.1553", "dt = 0.038825");
    let low_re = change(&sector(), "wall_omega = \"automatic\"", "wall_omega = \"low_re\"");
    for (id, t, steps) in [("a quarter of the step", quarter, 80), ("low_re", low_re, 20)] {
        let r = run(&t, steps);
        assert!(r.is_none(), "M2 {id}: {}", r.unwrap().message());
    }
}

/// The runaway of `quantity` as the watch hands it out for `case`.
fn advised(case: &Case, quantity: &'static str) -> String {
    use rcfd_fv::{FvGeometry, ScalarField, VectorField};
    let mesh = rcfd_mesh::gen::cavity_2d(2, 1.0).unwrap();
    let geom = FvGeometry::new(std::sync::Arc::new(mesh)).unwrap();
    let mut q = ScalarField::uniform(quantity, &geom, 1.0);
    let u = VectorField::uniform("U", &geom, [0.0; 3]);
    let mut watch = RangeWatch::default();
    watch.start(&geom, &[], &[(quantity, &q)]);
    q.values[3] = 1e9;
    assert!(watch.observe(&geom, &u, &[(quantity, &q)], 1));
    watch.advise(case);
    watch.found().unwrap().message()
}

#[test]
fn m3_only_omega_from_a_wall_cell_gets_it() {
    let case = |sets: &[(&str, &str)]| {
        let mut c = Case::default();
        for (k, v) in [("turbulence.model", "k_omega_sst"), ("solver.algorithm", "pimple")]
            .iter()
            .chain(sets)
        {
            c.set(k, json!(v)).unwrap();
        }
        c
    };
    assert!(advised(&case(&[]), "omega").ends_with(ADVICE));
    for (sets, quantity) in [
        (vec![], "k"),
        (vec![("solver.algorithm", "simple")], "omega"),
        (vec![("turbulence.wall_omega", "low_re")], "omega"),
        (vec![("turbulence.model", "k_omega_wilcox")], "omega"),
    ] {
        let m = advised(&case(&sets), quantity);
        assert!(m.ends_with("are not a solution"), "{sets:?} {quantity}: {m}");
    }
    let m = advised(&case(&[("turbulence.convection", "linear_upwind")]), "omega");
    assert!(m.ends_with(&format!("{OLD}{NO_GUARANTEE}")), "{m}");
}

#[test]
fn m4_the_rule_says_that_upwind_is_no_guarantee() {
    for scheme in ["central", "blended", "linear_upwind", "quick"] {
        let mut c = Case::default();
        c.set("turbulence.model", json!("k_omega_sst")).unwrap();
        c.set("turbulence.convection", json!(scheme)).unwrap();
        let all = rcfd_api::rules::check_case(&c, None);
        let d = all.iter().find(|d| d.id == "SV309").expect(scheme);
        let end = ". ADR 1614: \"upwind\" is no guarantee either, with bdf2 omega ran away in a sliding ring with it";
        assert!(d.message.ends_with(end), "{scheme}: {}", d.message);
    }
}
