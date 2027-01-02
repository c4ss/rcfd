//! F-1822 (ADR 1878): the case key `turbulence.wall_omega_near` and the hint SV336. A1 at its default the key changes no bit, no hash
//! and no text; A5 where it has no form it is refused by name; A6 a stopped and continued run gives the bits of the uninterrupted one;
//! A7 the hint speaks for first centres between y+ 0.5 and 5 and not beside.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_post::remap::RemapMethod;

const KEY: &str = "turbulence.wall_omega_near";
const ON: &str = "wall_omega_near = \"viscous\"\n";
const DEFAULT: &str = "wall_omega_near = \"first_cell\"\n";

/// A periodic channel of height 2 with even cells, driven by a body force that gives the friction velocity 1.
fn channel(nu: f64, solver: &str, key: &str) -> String {
    format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 4\nny = 40\nlx = 1.0\nly = 2.0\nperiodic_x = true\n[physics]\nnu = {nu}\n\
         body_force = [1.0, 0.0, 0.0]\n[initial]\nvelocity = [10.0, 0.0, 0.0]\n[boundaries.ymin]\nvelocity = \"fixed\"\n\
         turbulence = \"wall\"\n[boundaries.ymax]\nvelocity = \"fixed\"\nturbulence = \"wall\"\n[solver]\nconvection = \"upwind\"\n{solver}\
         [turbulence]\nmodel = \"k_omega_sst\"\nk_initial = 1.0\nomega_initial = 100.0\n{key}"
    )
}

const STEADY: &str = "algorithm = \"simplec\"\nmax_iterations = 1000\n";

/// y+ of the first centre near 0.6, with two more rows below 3.5.
const NU: f64 = 0.04;

fn case(text: &str) -> Case {
    Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

fn sim(text: &str) -> Simulation {
    Simulation::new(&case(text)).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

fn step(s: &mut Simulation, n: usize) {
    for _ in 0..n {
        s.step();
        assert!(s.failure().is_none(), "{:?}", s.failure());
    }
}

fn bits(s: &Simulation) -> Vec<Vec<u64>> {
    ["k", "omega", "nut", "ux", "uy", "p"]
        .iter()
        .map(|q| s.field(q).unwrap().iter().map(|x| x.to_bits()).collect())
        .collect()
}

fn after(text: &str, n: usize) -> Vec<Vec<u64>> {
    let mut s = sim(text);
    step(&mut s, n);
    bits(&s)
}

#[test]
fn a1_at_its_default_the_key_changes_nothing() {
    let [left_out, default, on] = ["", DEFAULT, ON].map(|k| channel(NU, STEADY, k));
    let (a, b, c) = (case(&left_out), case(&default), case(&on));
    assert_eq!(a.tree.content_hash(), b.tree.content_hash());
    assert!(!b.to_toml().contains("wall_omega_near"));
    assert_eq!(after(&left_out, 5), after(&default, 5));
    assert_ne!(a.tree.content_hash(), c.tree.content_hash());
    assert!(c.to_toml().contains(ON.trim()));
    assert_ne!(after(&left_out, 5)[1], after(&on, 5)[1], "the key does nothing");
}

#[test]
fn a5_the_key_is_refused_where_it_has_no_form() {
    let transient = "algorithm = \"piso\"\ndt = 0.001\nend_time = 1.0\n";
    let rough = format!("{ON}roughness_height = 0.01\n");
    let ke = channel(NU, STEADY, ON)
        .replace("k_omega_sst", "k_epsilon")
        .replace("omega_initial", "epsilon_initial");
    for (t, why) in [
        (channel(NU, transient, ON), "steady algorithms"),
        (channel(NU, STEADY, &rough), "smooth walls"),
        (ke, "applies to k_omega_sst only, not to k_epsilon"),
    ] {
        let d = match Case::parse_toml(&t) {
            Err(d) => d,
            Ok(c) => c.semantic_errors(),
        };
        let own: Vec<_> = d.iter().filter(|d| d.path == KEY).collect();
        assert_eq!(own.len(), 1, "A5 {why}: {d:?}");
        assert!(own[0].message.contains(why), "A5 {}", own[0].message);
    }
}

#[test]
fn a6_a_continued_run_gives_the_bits_of_the_uninterrupted_one() {
    let on = channel(NU, STEADY, ON);
    let dir = std::env::temp_dir().join(format!("rcfd_f1822_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("r.rcfd");
    let mut a = sim(&on);
    step(&mut a, 3);
    a.save_restart(&file).unwrap_or_else(|e| panic!("A6: {e}"));
    let mut b = sim(&on);
    let report = b.restart_from(&file, RemapMethod::Gradient, None);
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(report.unwrap_or_else(|e| panic!("A6: {e}"))["restart"], "exact");
    step(&mut a, 3);
    step(&mut b, 3);
    assert_eq!(bits(&a), bits(&b), "A6");
}

#[test]
fn a7_the_hint_speaks_between_half_and_five() {
    // (viscosity, key, whether it speaks); y+ of the first centre is about 0.025 / viscosity
    for (nu, key, speaks) in [
        (0.1, "", false),
        (NU, "", true),
        (NU, ON, false),
        (0.01, "", true),
        (0.01, ON, true),
        (1e-3, "", false),
    ] {
        let mut s = sim(&channel(nu, STEADY, key));
        step(&mut s, 200);
        let hint = s.first_cells();
        println!("A7 nu {nu} {key:?}: {:?}", hint.as_ref().map(|d| &d.message));
        assert_eq!(hint.is_some(), speaks, "A7 nu {nu} {key:?}");
        if let Some(d) = hint {
            assert_eq!(d.id, "SV336");
            assert!(
                d.message.contains("ymin") && d.message.contains("ymax"),
                "{}",
                d.message
            );
        }
    }
}
