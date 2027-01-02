//! F-1803 (ADR 1859): `solver.transport_mass_error`. A uniform temperature, scalar and species in a flow that has not settled (M), values
//! between their bounds (B), the settled answer and the balances (S), the default (A1), the refusals (R1) and the warning SV339 (W). M5, B2,
//! S3 and W1 to W3 run the cylinder of the wind tunnel example. Limits as registered.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;

const REMOVED: &str = "transport_mass_error = \"removed\"\n";
const CARRIED: [&str; 3] = ["T", "dye", "a"];

/// A channel of 4 by 1 with walls, `solver` beside the scheme; temperature, scalar and species enter with the texts of `inlet`, start
/// with `start` and see no flux at the walls.
fn channel(solver: &str, inlet: [&str; 3], start: [f64; 3]) -> String {
    format!(
        "[mesh]\ngenerator = \"channel_2d\"\nnx = 40\nny = 10\nlx = 4.0\nly = 1.0\ndepth = 0.1\n\
         [physics]\nnu = 0.01\nrho = 1.0\ncp = 1.0\nconductivity = 0.01\n\
         [initial]\nvelocity = [1.0, 0.0, 0.0]\ntemperature = {:?}\n\
         [energy]\nenabled = true\nbuoyancy = false\nrelax = 1.0\n\
         [boundaries.inlet]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\ntemperature = \"fixed\"\n{}\n\
         [boundaries.outlet]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n\
         [boundaries.walls]\nvelocity = \"fixed\"\n\
         [solver]\n{solver}\n\
         [scalars.dye]\ndiffusivity = 0.01\ninitial = {:?}\n[scalars.dye.boundaries.inlet]\ntype = \"fixed\"\n{}\n\
         [species.a]\ndiffusivity = 0.01\ninitial = {:?}\n[species.a.boundaries.inlet]\ntype = \"fixed\"\n{}\n\
         [species.b]\ninitial = {:?}\nremainder = true\n",
        start[0],
        inlet[0],
        start[1],
        inlet[1],
        start[2],
        inlet[2],
        1.0 - start[2],
    )
}

fn build(text: &str) -> Simulation {
    let case = Case::parse_toml(text).unwrap_or_else(|d| panic!("{d:#?}\n{text}"));
    Simulation::new(&case).unwrap_or_else(|d| panic!("{d:#?}"))
}

fn run(text: &str) -> Simulation {
    let mut sim = build(text);
    while !sim.is_done() {
        sim.step();
    }
    assert_eq!(sim.failure(), None);
    sim
}

const UNIFORM: [f64; 3] = [300.0, 2.0, 0.25];

fn uniform(solver: &str) -> String {
    let inlet = ["temperature_value = 300.0", "value = 2.0", "value = 0.25"];
    channel(solver, inlet, UNIFORM)
}

/// The largest relative departure of the three from their uniform values.
fn departure(sim: &Simulation) -> [f64; 3] {
    let mut off = [0.0; 3];
    for ((name, v), off) in CARRIED.iter().zip(UNIFORM).zip(&mut off) {
        let field = sim.field(name).unwrap();
        *off = field.iter().fold(0.0, |m: f64, x| {
            if x.is_nan() {
                f64::NAN
            } else {
                m.max((x / v - 1.0).abs())
            }
        });
    }
    off
}

/// `text(key)` with both settings: `removed` within `limit`, `kept` beyond `shows`.
fn uniform_stays(row: &str, limit: f64, shows: f64, text: impl Fn(&str) -> String) {
    let (removed, kept) = (run(&text(REMOVED)), run(&text("")));
    let (on, off) = (departure(&removed), departure(&kept));
    println!(
        "{row} continuity {:.1e}; T, dye, a: removed {:?}, limit {limit:.0e}; kept {:?}, above {shows:.0e}",
        removed.monitors.last("continuity").unwrap(),
        on.map(|v| format!("{v:.1e}")),
        off.map(|v| format!("{v:.1e}"))
    );
    assert!(off.iter().all(|v| *v > shows), "{row}: the fault is not there: {off:?}");
    assert!(on.iter().all(|v| *v <= limit), "{row}: {on:?}");
}

#[test]
fn m1_m2_uniform_values_in_a_steady_flow_that_has_not_settled() {
    uniform_stays("M1/M2", 1e-10, 1e-6, |key| {
        uniform(&format!(
            "algorithm = \"simplec\"\nconvection = \"linear_upwind\"\nmax_iterations = 6\npressure_rel_tol = 1e-2\n{key}"
        ))
    });
}

const LOOSE: &str =
    "algorithm = \"pimple\"\nn_outer = 1\nalpha_u = 1.0\nalpha_p = 1.0\nconvection = \"linear_upwind\"\ndt = 0.05\n\
                     end_time = 0.25\npressure_rel_tol = 1e-2\npressure_abs_tol = 1e-30\n";

#[test]
fn m3_uniform_values_in_time() {
    uniform_stays("M3", 1e-8, 1e-6, |key| uniform(&format!("{LOOSE}{key}")));
}

#[test]
fn m4_uniform_values_across_a_periodic_side() {
    // amendment 4: a looser pressure and a more uneven start, so that scalar and species show the fault too
    let loose = LOOSE.replace("pressure_rel_tol = 1e-2", "pressure_rel_tol = 0.5");
    uniform_stays("M4", 1e-8, 1e-2, |key| {
        format!(
            "[mesh]\ngenerator = \"box_2d\"\nnx = 20\nny = 10\nperiodic_x = true\n\
             [physics]\nnu = 0.01\nrho = 1.0\ncp = 1.0\nconductivity = 0.01\n\
             [initial]\ntemperature = 300.0\n\
             velocity_expression_x = \"4.0 [1/m/s] * y * (1.0 [m] - y) * (1.0 + 4.0 * sin(6.283185307179586 [1/m] * x))\"\n\
             [energy]\nenabled = true\nbuoyancy = false\n\
             [boundaries.ymin]\nvelocity = \"fixed\"\n[boundaries.ymax]\nvelocity = \"fixed\"\n\
             [solver]\n{loose}periodic_scheme = \"internal\"\n{key}\
             [scalars.dye]\ndiffusivity = 0.01\ninitial = 2.0\n\
             [species.a]\ndiffusivity = 0.01\ninitial = 0.25\n[species.b]\ninitial = 0.75\nremainder = true\n"
        )
    });
}

#[test]
fn b1_a_scalar_stays_between_its_bounds() {
    let inlet = ["temperature_value = 1.0", "value = 1.0", "value = 1.0"];
    let beyond = |key: &str| {
        let solver = format!("algorithm = \"simplec\"\nconvection = \"upwind\"\nmax_iterations = 40\n{key}");
        let mut sim = build(&channel(&solver, inlet, [0.0; 3]));
        let mut beyond = [0.0_f64; 3];
        for _ in 0..40 {
            sim.step();
            for (name, beyond) in CARRIED.iter().zip(&mut beyond) {
                for x in sim.field(name).unwrap() {
                    assert!(x.is_finite());
                    *beyond = beyond.max(-x).max(x - 1.0);
                }
            }
        }
        beyond
    };
    let (removed, kept) = (beyond(REMOVED), beyond(""));
    println!("B1 T, dye, a beyond 0 and 1: removed {removed:?}, limit 1e-10; kept {kept:?}");
    assert!(removed.iter().all(|x| *x <= 1e-10), "{removed:?}");
}

/// The cylinder of `example-projects/wind-tunnel/cases/cylinder-re100.toml` from a uniform velocity: same mesh, step and solver settings,
/// 20 steps, with a temperature of 300 K; `wall` is the text of the cylinder.
fn cylinder(wall: &str, convection: &str, key: &str) -> Simulation {
    build(&cylinder_text(wall, convection, key))
}

fn cylinder_text(wall: &str, convection: &str, key: &str) -> String {
    format!(
        "[mesh]\ngenerator = \"cylinder_ogrid\"\nnx = 64\nny = 48\nr_in = 0.5\nr_out = 15.0\ngrading = 100.0\ndepth = 0.1\n\
         [physics]\nnu = 0.01\nrho = 1.0\ncp = 1.0\nconductivity = 0.0143\n\
         [initial]\nvelocity = [1.0, 0.0, 0.0]\ntemperature = 300.0\n\
         [energy]\nenabled = true\nbuoyancy = false\n\
         [boundaries.cylinder]\nvelocity = \"fixed\"\n{wall}\
         [boundaries.farfield]\nvelocity = \"freestream\"\nvelocity_value = [1.0, 0.0, 0.0]\npressure = \"freestream\"\n\
         temperature = \"fixed\"\ntemperature_value = 300.0\n\
         [solver]\nalgorithm = \"piso\"\nconvection = \"{convection}\"\ndt = 0.0625\nend_time = 1.25\n{key}\
         [reports.wall]\ntype = \"heat_flow\"\npatch = \"cylinder\"\n[reports.far]\ntype = \"heat_flow\"\npatch = \"farfield\"\n"
    )
}

/// How far the temperature leaves `lo..hi` (K) in any step.
fn leaves(mut sim: Simulation, lo: f64, hi: f64) -> f64 {
    let mut beyond: f64 = 0.0;
    while !sim.is_done() {
        sim.step();
        for t in sim.field("T").unwrap() {
            assert!(t.is_finite());
            beyond = beyond.max(lo - t).max(t - hi);
        }
    }
    assert_eq!(sim.failure(), None);
    beyond
}

/// The warnings SV339 of a built simulation.
fn warned(sim: &Simulation) -> Vec<String> {
    let all = rcfd_api::rules::dynamic_setup_diagnostics(sim);
    let mine = all.iter().filter(|d| d.id == "SV339");
    mine.map(|d| {
        assert_eq!(d.path, "solver.transport_mass_error");
        assert_eq!(d.severity, rcfd_api::rules::Severity::Warning);
        d.message.clone()
    })
    .collect()
}

#[test]
fn w1_w3_a_start_that_does_not_go_around_the_body_is_named() {
    let text = cylinder_text("", "linear_upwind", "");
    for (row, text) in [
        ("W1 piso", text.clone()),
        ("W1 pimple", text.replace("\"piso\"", "\"pimple\"")),
        ("W3", text.replace("r_out = 15.0", "r_out = 30.0")),
    ] {
        let sim = build(&text);
        let said = warned(&sim);
        println!("{row} {said:?}");
        assert_eq!(said.len(), 1, "{row}");
        assert!(said[0].contains("transport_mass_error = \"removed\""), "{row}");
        let cell = said[0].split("in cell ").nth(1).unwrap().split(' ').next().unwrap();
        let x = sim.geom.mesh.cell_centres()[cell.parse::<usize>().unwrap()];
        assert!(
            x[0].hypot(x[1]) < 0.6,
            "{row}: the cell is not beside the cylinder: {x:?}"
        );
    }
}

#[test]
fn w2_where_the_start_harms_no_temperature_nothing_is_said() {
    let text = cylinder_text("", "linear_upwind", "");
    let mut stepped = build(&text);
    stepped.step();
    assert!(warned(&stepped).is_empty());
    let (no_heat, _) = text.split_once("[reports.wall]").unwrap();
    for (what, text) in [
        ("removed", cylinder_text("", "linear_upwind", REMOVED)),
        ("no temperature", no_heat.replace("enabled = true", "enabled = false")),
        ("a start that closes", uniform(LOOSE)),
        ("steady", uniform("algorithm = \"simplec\"\n")),
    ] {
        assert_eq!(warned(&build(&text)), Vec::<String>::new(), "{what}");
    }
}

#[test]
fn m5_a_uniform_temperature_past_a_cylinder_in_time() {
    let [removed, kept] = [REMOVED, ""].map(|key| leaves(cylinder("", "linear_upwind", key), 300.0, 300.0) / 300.0);
    println!("M5 removed {removed:.1e}, limit 1e-8; kept {kept:.1e}, above 1e-2");
    assert!(kept > 1e-2, "the fault is not there: {kept}");
    assert!(removed <= 1e-8, "{removed}");
}

const HOT: &str = "temperature = \"fixed\"\ntemperature_value = 310.0\n";

#[test]
fn b2_the_flow_past_a_hot_cylinder_stays_between_its_temperatures() {
    let [removed, kept] = [REMOVED, ""].map(|key| leaves(cylinder(HOT, "upwind", key), 300.0, 310.0));
    println!("B2 beyond 300 and 310 K: removed {removed:.1e}, limit 1e-7; kept {kept:.1e}, above 1");
    assert!(kept > 1.0, "the fault is not there: {kept}");
    assert!(removed <= 1e-7, "{removed}");
}

#[test]
fn s3_the_heat_of_the_first_step_closes_with_the_monitor() {
    let mut sim = cylinder(HOT, "upwind", REMOVED);
    let start = sim.flux().to_vec(); // carries the temperature in the first step
    sim.step();
    let g = &sim.geom;
    let (t, vol) = (sim.field("T").unwrap(), g.mesh.cell_volumes());
    let over = t.iter().zip(vol).map(|(t, v)| (t - 300.0) * v).sum::<f64>();
    let mean = over / vol.iter().sum::<f64>();
    let net: f64 = start[g.n_internal..].iter().sum();
    let heat = |name: &str| {
        let (_, v) = sim.report_values().into_iter().find(|(n, _)| n == name).unwrap();
        v.unwrap().value
    };
    // counted from 300 K, the value of every open face
    let given = sim.monitors.last("mass_error_heat").unwrap();
    let open = (over / 0.0625 + heat("wall") + heat("far") - mean * net - given) / heat("wall");
    println!(
        "S3 heat {:.6} W, mass error {given:.3e} W, open {:.1e}, limit 1e-6",
        heat("wall"),
        open.abs()
    );
    assert!(open.abs() <= 1e-6, "{open}");
}

#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: two settled channels, run in release")]
fn s1_s2_the_settled_answer_and_its_balance() {
    let step = |lo: f64, hi: f64, unit: &str| format!("{lo:?}{unit} + {:?}{unit} * step(y - 0.5 [m])", hi - lo);
    let inlet = [
        format!("temperature_expression = \"{}\"", step(300.0, 310.0, " [K]")),
        format!("value_expression = \"{}\"", step(1.0, 2.0, "")),
        format!("value_expression = \"{}\"", step(0.25, 0.5, "")),
    ];
    let low = [300.0, 1.0, 0.25];
    let text = |key: &str| {
        let solver = format!(
            "algorithm = \"simplec\"\nconvection = \"linear_upwind\"\nmax_iterations = 3000\ntolerance_u = 1e-12\n\
             tolerance_p = 1e-12\npressure_rel_tol = 1e-13\npressure_abs_tol = 1e-22\npressure_max_iter = 5000\n{key}"
        );
        channel(&solver, [&inlet[0], &inlet[1], &inlet[2]], low)
            + "[reports.dye_out]\ntype = \"scalar_flux\"\nscalar = \"dye\"\n"
    };
    let (removed, kept) = (run(&text(REMOVED)), run(&text("")));
    let mut ok = true;
    for (name, range) in CARRIED.iter().zip([10.0, 1.0, 0.25]) {
        let (a, b) = (removed.field(name).unwrap(), kept.field(name).unwrap());
        let off = a.iter().zip(&b).fold(0.0, |m: f64, (x, y)| {
            let d = (x - y).abs() / range;
            if d.is_nan() {
                f64::INFINITY
            } else {
                m.max(d)
            }
        });
        println!("S1 {name}: removed against kept {off:.1e}, limit 1e-8");
        ok &= off <= 1e-8;
    }
    // the inlet brings 0.1 m3/s of a scalar of 1.5
    let g = &removed.geom;
    let (dye, vol) = (removed.field("dye").unwrap(), g.mesh.cell_volumes());
    let mean = dye.iter().zip(vol).map(|(s, v)| s * v).sum::<f64>() / vol.iter().sum::<f64>();
    let net: f64 = removed.flux()[g.n_internal..].iter().sum();
    let (_, out) = removed
        .report_values()
        .into_iter()
        .find(|(n, _)| n == "dye_out")
        .unwrap();
    let open = out.unwrap().value - mean * net - removed.monitors.last("mass_error_dye").unwrap();
    println!("S2 balance with the monitor {:.1e}, limit 1e-9", (open / 0.15).abs());
    assert!(removed.monitors.last("mass_error_heat").is_some() && removed.monitors.last("mass_error_a").is_some());
    assert!(kept.monitors.last("mass_error_dye").is_none() && kept.monitors.last("mass_error_heat").is_none());
    assert!((open / 0.15).abs() <= 1e-9, "{open}");
    assert!(ok);
}

#[test]
fn a1_the_default_changes_nothing() {
    let solver = "algorithm = \"simplec\"\nconvection = \"linear_upwind\"\nmax_iterations = 6\n";
    let texts = [
        uniform(solver),
        uniform(&format!("{solver}transport_mass_error = \"kept\"\n")),
    ];
    let cases = [0, 1].map(|i| Case::parse_toml(&texts[i]).unwrap());
    assert_eq!(cases[0].tree.content_hash(), cases[1].tree.content_hash());
    assert_eq!(cases[0].to_toml(), cases[1].to_toml());
    let sims = [0, 1].map(|i| run(&texts[i]));
    for name in ["ux", "uy", "p", "T", "dye", "a"] {
        let [a, b] = [0, 1].map(|i| sims[i].field(name).unwrap());
        assert!(a.iter().zip(&b).all(|(x, y)| x.to_bits() == y.to_bits()), "{name}");
    }
}

#[test]
fn r1_where_nothing_reads_the_key() {
    let refused = |text: &str| -> String {
        let found = match Case::parse_toml(text) {
            Err(e) => e,
            Ok(case) => match Simulation::new(&case) {
                Err(e) => e,
                Ok(_) => panic!("accepted:\n{text}"),
            },
        };
        let mine = found.iter().find(|d| d.path == "solver.transport_mass_error");
        mine.unwrap_or_else(|| panic!("{found:#?}")).message.clone()
    };
    let text = uniform(&format!("algorithm = \"simplec\"\n{REMOVED}"));
    let bare = text
        .split("[scalars.dye]")
        .next()
        .unwrap()
        .replace("enabled = true", "enabled = false");
    for (case, says) in [
        (bare, "a scalar or a species"),
        (format!("{text}[fluid]\ndensity = \"ideal_gas\"\n"), "fluid.density"),
        (format!("{text}[multiphase]\nenabled = true\n"), "multiphase.enabled"),
        (
            format!("{text}[phase_change]\nenabled = true\n"),
            "phase_change.enabled",
        ),
        (text.replace("simplec", "compressible"), "compressible"),
    ] {
        let said = refused(&case);
        println!("R1 {said}");
        assert!(said.contains(says), "{said}");
    }
}
