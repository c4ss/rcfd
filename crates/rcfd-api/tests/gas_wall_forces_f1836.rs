//! F-1836 (ADR 1892): forces on the walls of a gas of variable density, and reports that do not vanish. Rows B1 to B6, C1, C2, M1, R1,
//! R2 and N1
//! to N3, limits as registered; every test prints its numbers before its assertion.

use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::rules::{check_case, RuleDiagnostic, Severity};
use rcfd_api::runctl::{self, RunOptions};
use rcfd_api::sim::Simulation;
use rcfd_mesh::gen::box_2d;
use rcfd_post::integrals as ig;
use std::f64::consts::PI;
use std::sync::Mutex;

/// The gas with a density of 1.5 at a temperature of 2; `R = 1`, so `p = 3`.
const LOW_MACH: &str =
    "[energy]\nenabled = true\n[fluid]\ndensity = \"ideal_gas\"\nmode = \"low_mach\"\ngas_constant = 1.0\n\
     gamma = 1.4\nreference_pressure = 3.0\n";
/// The same density with `R = 100`, at a Mach number of 0.06, with the law of Sutherland.
const COMPRESSIBLE: &str = "[energy]\nenabled = true\n[fluid]\ndensity = \"ideal_gas\"\nmode = \"compressible\"\ngas_constant = 100.0\n\
     gamma = 1.4\nreference_pressure = 300.0\nviscosity_model = \"sutherland\"\nsutherland_t_ref = 2.0\nsutherland_s = 1.0\n";
const SST: &str = "[turbulence]\nmodel = \"k_omega_sst\"\nrelax = 0.6\n";

/// A channel 1 high with gas or liquid `physics` that enters with a speed of 1 and a temperature of 2.
struct Channel<'a> {
    mesh: &'a str,
    physics: &'a str,
    turbulence: &'a str,
    wall: &'a str,
    outlet_pressure: f64,
    solver: &'a str,
    iterations: usize,
}

impl Channel<'_> {
    fn text(&self) -> String {
        let mut inlet = String::new();
        if !self.turbulence.is_empty() {
            inlet += "turbulence_spec = \"intensity_viscosity_ratio\"\nturbulence_intensity = 0.04\nturbulence_viscosity_ratio = 10.0\n";
        }
        if self.physics.contains("[energy]") {
            inlet += "temperature = \"fixed\"\ntemperature_value = 2.0\n";
        }
        let wall = self.wall;
        let mut s = format!(
            "[mesh]\n{}\n{}[initial]\nvelocity = [1.0, 0.0, 0.0]\ntemperature = 2.0\n{}\
             [boundaries.xmin]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n{inlet}\
             [boundaries.xmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\npressure_value = {:?}\n\
             [boundaries.ymin]\nvelocity = \"fixed\"\n{wall}[boundaries.ymax]\nvelocity = \"fixed\"\n{wall}\
             [solver]\nalgorithm = \"simplec\"\nconvection = \"linear_upwind\"\nalpha_u = 0.8\nmax_iterations = {}\n\
             tolerance_u = 1e-14\ntolerance_p = 1e-14\n{}",
            self.mesh, self.physics, self.turbulence, self.outlet_pressure, self.iterations, self.solver
        );
        for side in ["xmin", "xmax", "ymin", "ymax"] {
            for part in ["total", "pressure", "viscous", "viscous_molecular"] {
                s +=
                    &format!("[reports.{part}_{side}]\ntype = \"force\"\npatch = \"{side}\"\ncomponent = \"{part}\"\n");
            }
            s += &format!("[reports.up_{side}]\ntype = \"force\"\npatch = \"{side}\"\ndirection = [0.0, 1.0, 0.0]\n");
            s += &format!("[reports.carried_{side}]\ntype = \"vector_flux\"\npatch = \"{side}\"\n");
            for (name, origin) in [("here", "[0.0, 0.0, 0.0]"), ("there", "[1.0, 2.0, 0.0]")] {
                s += &format!("[reports.turn_{name}_{side}]\ntype = \"moment\"\npatch = \"{side}\"\n");
                s += &format!("direction = [0.0, 0.0, 1.0]\norigin = {origin}\n");
            }
        }
        s
    }
}

fn run(text: &str) -> Simulation {
    let case = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:#?}"));
    let mut sim = Simulation::new(&case).unwrap_or_else(|e| panic!("{e:#?}"));
    while !sim.is_done() {
        sim.step();
    }
    assert_eq!(sim.failure(), None);
    sim
}

fn report(sim: &Simulation, name: &str) -> f64 {
    let (_, value) = sim.report_values().into_iter().find(|(n, _)| n == name).unwrap();
    value.unwrap_or_else(|e| panic!("{name}: {e}")).value
}

/// Pressure, momentum and viscous force along the channel on all four sides, over the viscous force of the walls. `walls` replaces
/// that force where it is given.
fn imbalance(sim: &Simulation, walls: Option<f64>) -> f64 {
    let of = |what: &str, side: &str| report(sim, &format!("{what}_{side}"));
    let friction = of("viscous", "ymin") + of("viscous", "ymax");
    let ends: f64 = ["xmin", "xmax"]
        .iter()
        // the reported force on a face across the flow holds the normal part twice, the momentum equation once (amendment 1)
        .map(|s| of("pressure", s) + of("carried", s) + 0.5 * of("viscous", s))
        .sum();
    println!("   friction {friction:.6e}, ends {ends:.6e}, {:?}", sim.last());
    assert!(friction > 1e-3);
    (ends + walls.unwrap_or(friction)) / friction
}

const PLAIN: &str = "generator = \"box_2d\"\nnx = 40\nny = 16\nlx = 4.0\nly = 1.0";

fn laminar<'a>(mesh: &'a str, physics: &'a str) -> Channel<'a> {
    Channel {
        mesh,
        physics,
        turbulence: "",
        wall: "",
        outlet_pressure: 0.0,
        solver: "",
        iterations: 3000,
    }
}

#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: a channel, run in release")]
fn b1_the_force_of_a_laminar_gas_closes_its_momentum() {
    let gas = format!("{LOW_MACH}viscosity = 0.015\n");
    let off = imbalance(&run(&laminar(PLAIN, &gas).text()), None).abs();
    println!("B1 off by {off:.2e}, limit 1e-8");
    assert!(off <= 1e-8, "{off}");
}

const FINE: &str = "generator = \"box_2d\"\nnx = 60\nny = 40\nlx = 20.0\nly = 1.0";

/// B2, C1 and M1.
#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: two turbulent channels, run in release")]
fn b2_c1_m1_a_turbulent_gas_against_constant_density() {
    let physics = format!("{LOW_MACH}viscosity = 6e-5\n");
    let gas = run(&Channel {
        turbulence: SST,
        ..laminar(FINE, &physics)
    }
    .text());
    let off = imbalance(&gas, None).abs();
    println!("B2 off by {off:.2e}, limit 1e-8");

    let bounded = format!("{SST}wall_omega_production = \"bounded\"\n");
    let liquid = run(&Channel {
        turbulence: &bounded,
        solver: "wall_loads = { stress = \"wall_velocity\", cell_offset = \"corrected\" }\n",
        ..laminar(FINE, "[physics]\nnu = 4e-5\nrho = 1.5\n")
    }
    .text());
    let scale = report(&liquid, "total_ymin").abs();
    let mut apart: f64 = 0.0;
    for side in ["ymin", "ymax"] {
        for what in [
            "total",
            "pressure",
            "viscous",
            "viscous_molecular",
            "up",
            "turn_here",
            "carried",
        ] {
            let name = format!("{what}_{side}");
            let (a, b) = (report(&gas, &name), report(&liquid, &name));
            println!("C1 {name}: {a:.9e} against {b:.9e}");
            // the force across and the moment of a long wall are larger than its friction
            apart = apart.max((a - b).abs() / scale.max(b.abs()));
        }
    }
    println!("C1 apart by {apart:.2e}, limit 1e-8");

    // moment about (1, 2): less the arm times the force
    let (fx, fy) = (report(&gas, "total_ymin"), report(&gas, "up_ymin"));
    let (here, there) = (report(&gas, "turn_here_ymin"), report(&gas, "turn_there_ymin"));
    let arm = (here - there - (fy - 2.0 * fx)).abs() / here.abs();
    println!("M1 off by {arm:.2e}, limit 1e-12");
    assert!(off <= 1e-8, "B2 {off}");
    assert!(apart <= 1e-8, "C1 {apart}");
    assert!(arm <= 1e-12, "M1 {arm}");
}

/// B3 is printed: with the default `fluid.pressure_upwind` the mass of a compressible run does not close (ADR 1705), and the balance
/// misses its limit by that (amendment 4). B6 has the key that closes it.
#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: two channels, run in release")]
fn b3_b6_a_heated_gas_closes_its_momentum() {
    let heated = |key: &str| {
        let physics = format!("{COMPRESSIBLE}{key}viscosity = 0.015\n");
        let sim = run(&Channel {
            wall: "temperature = \"fixed\"\ntemperature_value = 4.0\n",
            outlet_pressure: 300.0,
            iterations: 1000,
            ..laminar(PLAIN, &physics)
        }
        .text());
        let rho = sim.field("rho").unwrap();
        let least = rho.iter().copied().fold(f64::INFINITY, f64::min);
        let most = rho.iter().copied().fold(0.0, f64::max);
        println!("   density {most:.3} to {least:.3}");
        assert!(least < 0.67 * most, "no case: {least} {most}");
        imbalance(&sim, None).abs()
    };
    println!("B3 off by {:.2e}, limit 1e-8 (recorded miss)", heated(""));
    let off = heated("pressure_upwind = \"flux\"\n");
    println!("B6 off by {off:.2e}, limit 1e-8");
    assert!(off <= 1e-8, "{off}");
}

/// B4, and B5 without the part of the slanted cells.
#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: a channel, run in release")]
fn b4_b5_slanted_cells_close_their_momentum() {
    let plain = box_2d(40, 16, 4.0, 1.0, false, false).unwrap();
    let shift = |p: &[f64; 3]| [p[0] + 0.3 * p[1] * (1.0 - p[1]) * (PI * p[0] / 4.0).sin(), p[1], p[2]];
    let mesh = plain.with_points(plain.points().iter().map(shift).collect()).unwrap();
    let dir = std::env::temp_dir().join(format!("rcfd_f1836_slanted_{}", std::process::id()));
    rcfd_io::openfoam::write_dir(&mesh, &dir).unwrap();
    let source = format!("source = \"file\"\nfile = {:?}", dir.to_string_lossy());
    let gas = format!("{LOW_MACH}viscosity = 0.015\n");
    let sim = run(&laminar(&source, &gas).text());
    std::fs::remove_dir_all(&dir).unwrap();
    let off = imbalance(&sim, None).abs();
    println!("B4 off by {off:.2e}, limit 1e-8");
    let none = vec![0.0; sim.geom.mesh.n_boundary_faces()];
    let (g, u) = (&sim.geom, sim.velocity());
    let without: f64 = ["ymin", "ymax"]
        .iter()
        .map(|side| ig::wall_force_and_moment_wall_velocity(g, side, u, &none, 0.015, None, 1.0, [0.0; 3]).unwrap())
        .map(|(f, _)| f.viscous[0])
        .sum();
    let control = imbalance(&sim, Some(without)).abs();
    println!("B5 off by {control:.2e}, limit more than 1e-4");
    assert!(off <= 1e-8, "B4 {off}");
    assert!(control > 1e-4, "B5 {control}");
}

#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: run in release")]
fn c2_the_force_of_a_gas_heated_in_a_closed_box() {
    let mut text = format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 8\nny = 8\nlx = 1.0\nly = 1.0\n{LOW_MACH}viscosity = 0.015\n\
         [initial]\ntemperature = 2.0\n[solver]\nalgorithm = \"simplec\"\nmax_iterations = 400\ntolerance_u = 1e-14\n\
         tolerance_p = 1e-14\n[reports.push]\ntype = \"force\"\npatch = \"xmax\"\n"
    );
    for side in ["xmin", "xmax", "ymin", "ymax"] {
        text +=
            &format!("[boundaries.{side}]\nvelocity = \"fixed\"\ntemperature = \"fixed\"\ntemperature_value = 3.0\n");
    }
    let sim = run(&text);
    let m = &sim.geom.mesh;
    let area: f64 = m
        .patch("xmax")
        .unwrap()
        .faces()
        .map(|f| m.face_area_vectors()[f][0])
        .sum();
    let (push, want) = (report(&sim, "push"), 1.5 * area);
    let off = (push / want - 1.0).abs();
    println!("C2 {push:.9} against {want:.9}, off by {off:.2e}, limit 1e-6");
    assert!(off <= 1e-6, "{off}");
}

fn said(text: &str) -> Vec<Diagnostic> {
    match Case::parse_toml(text) {
        Err(e) => e,
        Ok(c) => c.semantic_errors(),
    }
}

/// R1 and N3 (amendment 3): what the gas solver cannot give is told before the run and once in it, and the case runs.
#[test]
fn r1_n3_an_empty_report_of_a_gas_is_told() {
    let gas = Channel {
        iterations: 3,
        ..laminar(PLAIN, &format!("{LOW_MACH}viscosity = 0.015\n"))
    }
    .text();
    let warned = |text: &str| -> Vec<RuleDiagnostic> {
        assert!(said(text).is_empty(), "{:#?}", said(text));
        let case = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:#?}"));
        let all = check_case(&case, None);
        all.into_iter().filter(|d| d.id == "SV337").collect()
    };
    assert!(warned(&gas).is_empty());
    let text = format!(
        "{gas}[reports.a]\ntype = \"force_coefficient\"\npatch = \"ymin\"\n\
         [reports.b]\ntype = \"force\"\npatch = \"ymin\"\ncomponent = \"total_second_order\"\n"
    );
    let found = warned(&text);
    let (end, told, sim) = drive(&text);
    println!("R1 {found:#?}\nN3 {end:?} {told:#?}");
    let page = sim.html_report();
    assert_eq!((found.len(), told.len()), (2, 2));
    for (name, key, words) in [
        ("a", "type", "the density in its reference pressure is not one number"),
        ("b", "component", "assumes one viscosity"),
    ] {
        let path = format!("reports.{name}.{key}");
        let hit = |d: &RuleDiagnostic| d.path == path && d.severity == Severity::Warning && d.message.contains(words);
        assert!(found.iter().any(hit), "{path}");
        let says = |w: &serde_json::Value| w["message"].as_str().is_some_and(|m| m.contains(words));
        assert!(
            told.iter().any(|w| w["report"] == name && w["step"] == 1 && says(w)),
            "{name}"
        );
        assert!(page.contains(&format!("Report {name}")), "{name}");
    }
}

/// R2 and N2 (amendment 2): with a free surface such a report stays empty; the check warns, the run starts and says it again.
#[test]
fn r2_n2_an_empty_report_beside_a_free_surface_is_told() {
    let mut two = "[mesh]\ngenerator = \"box_2d\"\nnx = 4\nny = 4\nlx = 1.0\nly = 1.0\n\
                   [multiphase]\nenabled = true\ndensity_1 = 1000.0\ndensity_2 = 1.0\nviscosity_1 = 1e-3\nviscosity_2 = 1.8e-5\n\
                   [multiphase.initial]\nshape = \"half_space\"\nnormal = [0.0, 1.0, 0.0]\npoint = [0.0, 0.5, 0.0]\n\
                   [solver]\nalgorithm = \"piso\"\nconvection = \"upwind\"\ndt = 1e-3\nend_time = 2e-3\n"
        .to_string();
    for side in ["xmin", "xmax", "ymin", "ymax"] {
        two += &format!("[boundaries.{side}]\nvelocity = \"fixed\"\n");
    }
    let case = Case::parse_toml(&two).unwrap_or_else(|e| panic!("{e:#?}"));
    assert!(check_case(&case, None).iter().all(|d| d.id != "SV337"));
    let kinds = [
        "force",
        "moment",
        "force_coefficient",
        "heat_flow",
        "mass_flow",
        "mass_weighted_average",
        "vector_flux",
    ];
    for kind in kinds {
        two += &format!("[reports.{kind}]\ntype = \"{kind}\"\npatch = \"ymin\"\n");
    }
    assert!(said(&two).is_empty(), "{:#?}", said(&two));
    let case = Case::parse_toml(&two).unwrap_or_else(|e| panic!("{e:#?}"));
    let found = check_case(&case, None);
    let (end, told, sim) = drive(&two);
    println!("N2 {end:?} {told:#?}");
    assert_eq!(end.0, "finished");
    assert_eq!(told.len(), kinds.len());
    let page = sim.html_report();
    for kind in kinds {
        let path = format!("reports.{kind}.type");
        let hit = |d: &&RuleDiagnostic| d.id == "SV337" && d.path == path && d.severity == Severity::Warning;
        assert_eq!(found.iter().filter(hit).count(), 1, "{path}: {found:#?}");
        assert!(told.iter().any(|w| w["report"] == kind && w["step"] == 1), "{kind}");
        assert!(page.contains(&format!("Report {kind}")), "{kind}");
    }
}

/// Runs a case as the command line does: its end, the warnings about reports and the simulation.
fn drive(text: &str) -> ((String, String), Vec<serde_json::Value>, Simulation) {
    let case = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:#?}"));
    let sim = Mutex::new(Simulation::new(&case).unwrap_or_else(|e| panic!("{e:#?}")));
    let mut told = Vec::new();
    let out = runctl::drive(&sim, &RunOptions::default(), &|| false, &mut |e| {
        if e["kind"] == "report_without_value" {
            told.push(e.clone());
        }
    });
    let end = (out.state.to_string(), out.reason.clone());
    (end, told, sim.into_inner().unwrap())
}

#[test]
fn n1_a_report_that_fails_is_told_once() {
    let text = |more: &str| {
        format!(
            "[mesh]\ngenerator = \"box_2d\"\nnx = 6\nny = 6\nlx = 1.0\nly = 1.0\n[physics]\nnu = 0.1\n\
             [boundaries.xmin]\nvelocity = \"fixed\"\n[boundaries.xmax]\nvelocity = \"fixed\"\n\
             [boundaries.ymin]\nvelocity = \"fixed\"\n\
             [boundaries.ymax]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n\
             [solver]\nmax_iterations = 5\ntolerance_u = 1e-14\ntolerance_p = 1e-14\n{more}"
        )
    };
    // constant density has no field `rho`
    let broken = "[reports.lightest]\ntype = \"minimum\"\nfield = \"rho\"\n\
                  [reports.twice]\ntype = \"expression\"\nexpression = \"2 * lightest\"\n";
    let (end, told, sim) = drive(&text(broken));
    println!("N1 {told:#?}");
    let names: Vec<&str> = told.iter().filter_map(|w| w["report"].as_str()).collect();
    assert_eq!(names, ["lightest", "twice"]);
    assert_eq!(told[0]["step"], 1);
    assert_eq!(told[1]["step"], 5);
    let message = told[0]["message"].as_str().unwrap();
    assert!(message.contains("'lightest'") && message.contains("'rho'"), "{message}");
    let page = sim.html_report();
    assert!(page.contains("Report lightest") && page.contains("Report twice"));
    let (same, none, _) = drive(&text(""));
    assert_eq!(end, same);
    assert!(none.is_empty());
}
