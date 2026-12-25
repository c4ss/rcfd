//! F-1397 (ADR 1505): the case key `solver.periodic_ddt_correction`. K1: a case with it gives the bits of the library settings;
//! K2: at its default it stays out of the hash and the text; K3, K4: it is refused where nothing reads it, among them every moving
//! mesh; F1: what it changes in the shipped fan passage, run in time.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;

const KEY: &str = "solver.periodic_ddt_correction";
const DRIVE: &str = "[sources.drive]\ntype = \"acceleration\"\nacceleration = [0.5, 0.0, 0.0]\nzone = \"all\"\n";
const ON: &str = "periodic_ddt_correction = true\n";

/// A periodic channel of 16 x 12 cells between plates, driven by a body force; the start flow crosses the seam unevenly.
fn text(solver: &str, tables: &str) -> String {
    format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 16\nny = 12\nperiodic_x = true\n[physics]\nnu = 1e-3\n\
         [initial]\nvelocity_expression_x = \"4.0 [1/m/s] * y * (1.0 [m] - y) * (1.0 + 0.5 * sin(6.283185307179586 [1/m] * x))\"\n\
         [boundaries.ymin]\nvelocity = \"fixed\"\n[boundaries.ymax]\nvelocity = \"fixed\"\n[solver]\n{solver}\n{tables}{DRIVE}"
    )
}

const PISO: &str =
    "algorithm = \"piso\"\nconvection = \"central\"\ntime_scheme = \"bdf2\"\ndt = 0.02\nend_time = 10.0\n";

fn parse(text: &str) -> Case {
    Case::parse_toml(text).unwrap_or_else(|d| panic!("{d:#?}"))
}

fn sim(text: &str) -> Simulation {
    Simulation::new(&parse(text)).unwrap_or_else(|d| panic!("{d:#?}"))
}

fn step(sim: &mut Simulation, n: usize) {
    for _ in 0..n {
        sim.step();
        assert!(sim.failure().is_none(), "{:?}", sim.failure());
    }
}

#[test]
fn k1_the_key_is_the_three_library_settings() {
    let run = |keys: &str, library: bool| {
        let mut sim = sim(&text(&format!("{PISO}{keys}"), ""));
        if library {
            let s = &mut sim.pimple_solver_mut().unwrap().settings;
            s.coupled_ddt_correction = true;
            s.coupled_body_pair_mean = true;
            s.periodic_partner_extrapolated = true;
        }
        step(&mut sim, 20);
        let s = sim.pimple_solver().unwrap();
        (s.u.values.iter().flatten().chain(&s.p.values).chain(&s.phi))
            .map(|v| v.to_bits())
            .collect::<Vec<_>>()
    };
    let (default, key) = (run("", false), run(ON, false));
    assert!(key == run("", true), "the key is not the library settings");
    assert!(key != default, "the key changes nothing");
}

#[test]
fn k2_the_default_stays_out_of_the_hash_and_the_text() {
    let of = |keys: &str| {
        let c = parse(&text(&format!("{PISO}{keys}"), ""));
        (c.tree.content_hash(), c.to_toml())
    };
    let without = of("");
    assert!(!without.1.contains("periodic_ddt_correction"));
    assert!(of("periodic_ddt_correction = false\n") == without);
    let on = of(ON);
    assert!(on.0 != without.0);
    assert_eq!(parse(&on.1).tree.content_hash(), on.0);
}

/// The message at the key.
fn at(text: &str) -> Option<String> {
    let d = match Case::parse_toml(text) {
        Ok(c) => match Simulation::new(&c) {
            Ok(_) => return None,
            Err(d) => d,
        },
        Err(d) => d,
    };
    d.into_iter().find(|x| x.path == KEY).map(|x| x.message)
}

#[test]
fn k3_the_refusals_at_the_key() {
    let with = |solver: &str, tables: &str| text(&format!("{solver}\n{ON}"), tables);
    let piso = "algorithm = \"piso\"";
    for (what, text) in [
        ("simplec", with("algorithm = \"simplec\"", "")),
        (
            "variable density",
            with("algorithm = \"pimple\"", "[fluid]\ndensity = \"ideal_gas\"\n"),
        ),
        ("VOF", with(piso, "[multiphase]\nenabled = true\n")),
        (
            "fractional step",
            with("algorithm = \"piso\"\ntime_advance = \"fractional_step\"", ""),
        ),
        ("no time term", with("algorithm = \"piso\"\nddt_correction = false", "")),
        ("overset", with(piso, "[mesh.overset]\n")),
    ] {
        println!(
            "K3 {what}: {}",
            at(&text).unwrap_or_else(|| panic!("{what}: nothing at {KEY}"))
        );
    }
    for clean in [with(piso, ""), with("algorithm = \"pimple\"", "")] {
        assert_eq!(at(&clean), None);
        sim(&clean);
    }
}

const ANNULUS: &str = include_str!("../../../bench/speed/c11_sliding_annulus.toml");
const SECTOR: &str = include_str!("../../../docs/investigations/f1311-linux-gate/rotor-sector-backwards.toml");

#[test]
fn k4_a_moving_mesh_is_refused_at_the_key() {
    let keyed = |t: &str| t.replace("[solver]", &format!("[solver]\n{ON}"));
    for (what, t) in [("annulus", ANNULUS), ("sector", SECTOR)] {
        let m = at(&keyed(t)).unwrap_or_else(|| panic!("sliding {what}: nothing at {KEY}"));
        println!("K4 sliding {what}: {m}");
        assert!(m.contains("mesh.sliding.sector_as_annulus"));
    }
    let moving = "[dynamic_mesh]\nenabled = true\nmoving_patches = [\"ymin\", \"ymax\"]\ndeformation = \"rigid\"\ndisplacement_expression_x = \"0.1 [m/s] * t\"\n";
    let m = at(&text(&format!("{PISO}{ON}"), moving)).expect("dynamic mesh: nothing at the key");
    println!("K4 dynamic mesh: {m}");

    // a k-omega SST run that is to move its mesh as a laminar case does
    let channel = |solver: &str, more: &str, wall: &str| {
        format!(
            "[mesh]\ngenerator = \"box_2d\"\nnx = 8\nny = 8\nperiodic_x = true\n[physics]\nnu = 1e-3\n\
             [initial]\nvelocity = [1.0, 0.0, 0.0]\n[boundaries.ymin]\nvelocity = \"fixed\"\n{wall}\
             [boundaries.ymax]\nvelocity = \"fixed\"\n{wall}[solver]\nalgorithm = \"pimple\"\ndt = 0.01\nend_time = 1.0\n{solver}{more}"
        )
    };
    let sst = "[turbulence]\nmodel = \"k_omega_sst\"\n";
    let mut run = sim(&channel(ON, sst, "turbulence = \"wall\"\n"));
    for (what, solver) in [("with the key too", ON), ("without the key", "")] {
        let d = (run.set_dynamic_mesh_of(&match Case::parse_toml(&channel(solver, moving, "")) {
            Ok(c) => c,
            Err(d) => {
                assert!(d.iter().any(|x| x.path == KEY), "{what}: {d:?}");
                println!("K4 moved as a case {what}: refused when the case is read");
                continue;
            }
        }))
        .expect_err("the key and a moving mesh together");
        println!("K4 moved as a case {what}: {} {}", d[0].path, d[0].message);
        assert!(d.iter().any(|x| x.path == KEY), "{what}: {d:?}");
    }
}

/// The shipped fan passage run in time from its uniform start, 800 steps to 0.04 s (ADR 1505 amendment 1; with a step of 2e-4 it
/// diverges with and without the key).
#[test]
#[ignore = "heavy: ADR 1505 F1, two runs of 800 steps of the fan passage"]
fn f1_what_the_key_changes_in_the_fan_passage() {
    let shipped = include_str!("../../../cases/axial_fan_sector/axial_fan_sector.toml").replace('\r', "");
    let run = |keys: &str| {
        let solver = format!(
            "algorithm = \"pimple\"\nn_outer = 3\nn_correctors = 2\nperiodic_partner = \"implicit\"\ndt = 5e-5\nend_time = 10.0\n{keys}"
        );
        let reports = "[reports.torque]\ntype = \"moment\"\npatch = \"blade\"\ndirection = [0.0, 0.0, 1.0]\n[reports.p_in]\ntype = \"area_average\"\nfield = \"p\"\npatch = \"inlet\"\n";
        let t = shipped
            .replace("algorithm = \"simplec\"\n", &solver)
            .replace("max_iterations = 6000\ntolerance_u = 1e-10\ntolerance_p = 1e-10\n", "");
        let mut sim = sim(&format!("{t}\n{reports}"));
        let mut out = Vec::new();
        for _ in 0..4 {
            step(&mut sim, 200);
            let get = |n: &str| {
                sim.report_values()
                    .into_iter()
                    .find(|r| r.0 == n)
                    .map(|r| format!("{:?}", r.1))
                    .unwrap()
            };
            out.push((
                sim.pimple_solver().unwrap().u.values.clone(),
                get("torque"),
                get("p_in"),
            ));
        }
        out
    };
    let (off, on) = (run(""), run(ON));
    for (k, (a, b)) in off.iter().zip(&on).enumerate() {
        let d =
            a.0.iter()
                .zip(&b.0)
                .map(|(x, y)| (0..3).map(|i| (x[i] - y[i]).powi(2)).sum::<f64>().sqrt());
        let d = d.fold(0.0, |w: f64, x| if x.is_nan() { f64::INFINITY } else { w.max(x) });
        println!(
            "F1 step {}: largest velocity difference {:.2e} of the tip speed 6",
            200 * (k + 1),
            d / 6.0
        );
        println!("F1   without: torque {} inlet pressure {}", a.1, a.2);
        println!("F1   with:    torque {} inlet pressure {}", b.1, b.2);
        assert!(d.is_finite());
    }
}
