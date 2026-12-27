//! F-1488 (ADR 1616): the case key `turbulence.wall_omega_production`. K2 at its default it changes no bit, no hash and no text;
//! K4 where nothing reads it, it is refused by name; K5 every kind of run that takes k-omega SST reads it; K6 a stopped and
//! continued run gives the bits of the uninterrupted one; K7 omega of the sliding cases of ADR 1614 stays in its range with it.
#[path = "f1452/mod.rs"]
mod f1452;

use f1452::{bdf2, piso, text, SST};
use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_post::remap::RemapMethod;

const KEY: &str = "turbulence.wall_omega_production";
const ON: &str = "wall_omega_production = \"bounded\"\n";
const DEFAULT: &str = "wall_omega_production = \"limited\"\n";
/// The eddy viscosity of the start is far below that of the law of the wall, where the bound acts (amendment 1).
const LOW: &str = "[turbulence]\nmodel = \"k_omega_sst\"\nk_initial = 1e-6\nomega_initial = 200.0\n";
const FRAME: &str =
    "[sources.frame]\ntype = \"rotating_frame\"\nrotation_axis = [0.0, 0.0, 1.0]\nangular_velocity = 0.1\n";
const RIGID: &str = "[dynamic_mesh]\nenabled = true\nmoving_patches = [\"ymin\", \"ymax\"]\ndeformation = \"rigid\"\ndisplacement_expression_x = \"0.1 [m/s] * t\"\n";

fn transient(algorithm: &str) -> String {
    format!("algorithm = {algorithm}\ntime_scheme = \"bdf2\"\ndt = 0.01\nend_time = 100.0\n")
}

/// A channel whose wall cells lie near y+ 3, with the lines `key` in `[turbulence]`.
fn channel(periodic: bool, solver: &str, key: &str, tables: &str) -> String {
    let ends = if periodic {
        ""
    } else {
        "[boundaries.xmin]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\nturbulence_spec = \"values\"\nk_value = 1e-6\nomega_value = 200.0\n\
         [boundaries.xmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n"
    };
    format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 6\nny = 12\nlx = 1.0\nly = 1.0\nperiodic_x = {periodic}\n[physics]\nnu = 4.6e-3\n\
         [initial]\nvelocity = [1.0, 0.0, 0.0]\n{ends}[boundaries.ymin]\nvelocity = \"fixed\"\nturbulence = \"wall\"\n\
         [boundaries.ymax]\nvelocity = \"fixed\"\nturbulence = \"wall\"\n[solver]\nconvection = \"upwind\"\n{solver}{tables}{LOW}{key}"
    )
}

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

/// k, omega, eddy viscosity, velocity and pressure as bits.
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

/// Steady and transient channel.
fn both(key: &str) -> [(&'static str, String); 2] {
    let steady = "algorithm = \"simplec\"\nmax_iterations = 1000\n";
    [
        ("steady", channel(false, steady, key, "")),
        (
            "transient",
            channel(true, &transient("\"pimple\"\nn_outer = 2"), key, ""),
        ),
    ]
}

#[test]
fn k2_at_its_default_the_key_changes_nothing() {
    for ((id, left_out), (_, default)) in both("").into_iter().zip(both(DEFAULT)) {
        let (a, b) = (case(&left_out), case(&default));
        assert_eq!(a.tree.content_hash(), b.tree.content_hash(), "K2 {id}");
        assert!(!b.to_toml().contains("wall_omega_production"), "K2 {id}");
        assert_eq!(after(&left_out, 5), after(&default, 5), "K2 {id}");
        // and the default is the form of today, set in the model itself
        let mut library = sim(&left_out);
        let model = library.turbulence_model_mut().unwrap();
        model.set_option("wall_omega_production", "limited").unwrap();
        step(&mut library, 5);
        assert_eq!(after(&left_out, 5), bits(&library), "K2 {id}");
    }
    let on = case(&both(ON)[0].1);
    assert_ne!(on.tree.content_hash(), case(&both("")[0].1).tree.content_hash());
    assert!(on.to_toml().contains(ON.trim()));
}

#[test]
fn k4_the_key_is_refused_where_nothing_reads_it() {
    let low_re = format!("{ON}wall_omega = \"low_re\"\n");
    let sst = &both(ON)[0].1;
    let ke = sst
        .replace("k_omega_sst", "k_epsilon")
        .replace("omega_initial", "epsilon_initial")
        .replace("omega_value = 200.0", "epsilon_value = 1e-4");
    for (id, t, why) in [
        (
            "low_re",
            both(&low_re)[0].1.clone(),
            "needs turbulence.wall_omega = \"automatic\"",
        ),
        ("k_epsilon", ke, "applies to k_omega_sst only, not to k_epsilon"),
    ] {
        let d = match Case::parse_toml(&t) {
            Err(d) => d,
            Ok(c) => c.semantic_errors(),
        };
        let own: Vec<_> = d.iter().filter(|d| d.path == KEY).collect();
        assert_eq!(own.len(), 1, "K4 {id}: {d:?}");
        assert!(
            own[0].message.contains(KEY) && own[0].message.contains(why),
            "K4 {id}: {}",
            own[0].message
        );
    }
}

#[test]
fn k5_every_kind_of_run_that_takes_the_model_reads_the_key() {
    let steady = |a: &str| format!("algorithm = \"{a}\"\nmax_iterations = 1000\n");
    let pimple = transient("\"pimple\"\nn_outer = 2");
    // a dynamic mesh takes euler only (ADR 0033 D2; addendum 2)
    let moving = transient("\"piso\"").replace("bdf2", "euler");
    let ring = |piso_: bool, key: &str| {
        let t = bdf2(&text(false)) + SST + key;
        let t = t.replace(
            "k_initial = 0.01\nomega_initial = 5.0",
            "k_initial = 1e-6\nomega_initial = 200.0",
        );
        if piso_ {
            piso(&t)
        } else {
            t
        }
    };
    let row = |key: &str| {
        [
            ("simple", channel(false, &steady("simple"), key, "")),
            ("simplec", channel(false, &steady("simplec"), key, "")),
            ("pimple", channel(true, &pimple, key, "")),
            ("rotating frame", channel(true, &pimple, key, FRAME)),
            ("dynamic mesh, piso", channel(true, &moving, key, RIGID)),
            ("sliding ring, pimple", ring(false, key)),
            ("sliding ring, piso", ring(true, key)),
        ]
    };
    let mut idle = Vec::new();
    for ((id, off), (_, on)) in row("").iter().zip(&row(ON)) {
        let (a, b) = (after(off, 2), after(on, 2));
        println!("K5 {id}: omega {}", if a[1] == b[1] { "the same" } else { "changed" });
        if a[1] == b[1] {
            idle.push(*id);
        }
    }
    // the model of a run in progress is exchanged
    let [(_, off), _] = both("");
    let [(_, on), _] = both(ON);
    let run = |to: &str| {
        let mut s = sim(&off);
        step(&mut s, 1);
        s.reconfigure_turbulence(&case(to)).unwrap_or_else(|e| panic!("{e:?}"));
        step(&mut s, 2);
        bits(&s)
    };
    if run(&off)[1] == run(&on)[1] {
        idle.push("reconfigure_turbulence");
    }
    assert!(idle.is_empty(), "K5 {idle:?}");
}

#[test]
fn k6_a_continued_run_gives_the_bits_of_the_uninterrupted_one() {
    for ((id, on), (_, off)) in both(ON).into_iter().zip(both("")) {
        let dir = std::env::temp_dir().join(format!("rcfd_f1488_{id}_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("r.rcfd");
        let mut a = sim(&on);
        step(&mut a, 3);
        a.save_restart(&file).unwrap_or_else(|e| panic!("K6 {id}: {e}"));
        let mut b = sim(&on);
        let report = b.restart_from(&file, RemapMethod::Gradient, None);
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(
            report.unwrap_or_else(|e| panic!("K6 {id}: {e}"))["restart"],
            "exact",
            "K6 {id}"
        );
        step(&mut a, 3);
        step(&mut b, 3);
        assert_eq!(bits(&a), bits(&b), "K6 {id}");
        assert_ne!(bits(&a), after(&off, 6), "K6 {id}: the key does nothing in this run");
    }
}

#[test]
fn k7_omega_of_the_sliding_cases_stays_in_its_range() {
    for (id, sector) in [("ring", false), ("sector", true)] {
        let base = bdf2(&text(sector)) + SST;
        for (key, runs_away) in [("", true), (ON, false)] {
            let mut s = sim(&format!("{base}{key}"));
            for _ in 0..20 {
                s.step();
                if s.turbulence_runaway().is_some() {
                    break;
                }
            }
            let found = s.turbulence_runaway().map(|r| r.message());
            println!("K7 {id} {key:?}: {found:?}");
            assert_eq!(found.is_some(), runs_away, "K7 {id} {key:?}: {found:?}");
        }
    }
}
