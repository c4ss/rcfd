//! F-1745, ADR 1801: the energy equation keeps its diffusion on slanted cells with every convection scheme. The rows S1 to S6 and
//! their limits are those of the registration.

#[path = "../../rcfd-fv/tests/tetrahedra_box/mod.rs"]
mod tetrahedra_box;

use rcfd_api::case::Case;
use rcfd_api::rules::{dynamic_setup_diagnostics, Severity};
use rcfd_api::sim::Simulation;
use std::f64::consts::PI;
use std::path::PathBuf;

const ALWAYS: &str = "slanted_diffusion = \"always\"\n";
const SCHEMES: [&str; 3] = ["upwind", "central", "blended"];
/// Conductivity, with `rho cp` = 1.
const K: f64 = 0.05;

/// A unit cube of `6 n^3` tetrahedra on disk, removed at the end of the test.
struct Cube(PathBuf);

impl Cube {
    fn new(name: &str, n: usize) -> Self {
        let dir = std::env::temp_dir().join(format!("rcfd_f1745_{name}_{}", std::process::id()));
        rcfd_io::openfoam::write_dir(&tetrahedra_box::tetrahedra(n), &dir).unwrap();
        Cube(dir)
    }

    fn mesh(&self) -> String {
        format!("source = \"file\"\nfile = {:?}\n", self.0.to_string_lossy())
    }
}

impl Drop for Cube {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn start(text: &str) -> Result<Simulation, Vec<rcfd_api::case::Diagnostic>> {
    Simulation::new(&Case::parse_toml(text)?)
}

fn sim(text: &str) -> Simulation {
    start(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

/// Conduction at rest between `xmin` at 300 K and `xmax` at 400 K; `sides` is the temperature of the other four. `tables` are more
/// tables, `solver` more keys of `[solver]`.
fn at_rest(mesh: &str, scheme: &str, energy: &str, sides: &str, tables: &str, solver: &str) -> String {
    let mut s = format!(
        "[mesh]\n{mesh}[initial]\ntemperature = 350.0\n[energy]\nenabled = true\nbuoyancy = false\nrelax = 1.0\n{energy}\
         [solver]\nconvection = \"{scheme}\"\n{solver}{tables}"
    );
    let line = "temperature = \"fixed\"\ntemperature_expression = \"300 [K] + 100 [K/m] * x\"\n";
    for side in ["xmin", "xmax", "ymin", "ymax", "zmin", "zmax"] {
        let t = if side.starts_with('x') || sides == "line" {
            line
        } else {
            sides
        };
        s += &format!("[boundaries.{side}]\nvelocity = \"fixed\"\n{t}");
    }
    for side in ["xmin", "xmax"] {
        s += &format!("[reports.{side}]\ntype = \"heat_flow\"\npatch = \"{side}\"\n");
    }
    s
}

const LIQUID: &str = "[physics]\nnu = 0.05\nrho = 1.0\ncp = 1.0\nconductivity = 0.05\n";
const FROZEN: &str = "algorithm = \"simplec\"\nfrozen_flow = true\nmax_iterations = 400\ntolerance_u = 1e-13\n";

/// The heat that a report gives.
fn heat(sim: &Simulation, name: &str) -> f64 {
    let all = sim.report_values();
    let found = all.iter().find(|r| r.0 == name).expect(name);
    found.1.as_ref().unwrap_or_else(|e| panic!("{e:?}")).value
}

fn show([a, b]: [f64; 2]) -> String {
    format!("{a:.2e}, {b:.2e}")
}

/// The largest deviation of a run at rest from the linear temperature, over 100 K, and that of the heat through the two ends.
fn off_the_line(mut sim: Simulation, steps: usize) -> [f64; 2] {
    for _ in 0..steps {
        sim.step();
        assert!(sim.failure().is_none(), "{:?}", sim.failure());
    }
    let t = sim.field("T").unwrap();
    let mut worst = 0.0_f64;
    for (t, x) in t.iter().zip(sim.geom.mesh.cell_centres()) {
        assert!(t.is_finite());
        worst = worst.max((t - 300.0 - 100.0 * x[0]).abs() / 100.0);
    }
    let heats = [heat(&sim, "xmin"), -heat(&sim, "xmax")].map(|q| (q / (100.0 * K) - 1.0).abs());
    assert!(heats.iter().all(|q| q.is_finite()));
    [worst, heats[0].max(heats[1])]
}

#[test]
fn s1_a_linear_temperature_is_exact_with_the_key_and_far_off_without() {
    let cube = Cube::new("s1", 4);
    for scheme in SCHEMES {
        let run = |energy: &str| off_the_line(sim(&at_rest(&cube.mesh(), scheme, energy, "line", LIQUID, FROZEN)), 400);
        let (with, without) = (run(ALWAYS), run(""));
        println!(
            "S1 {scheme}: {} (1e-7); S1c: {} (heat at least 3e-2)",
            show(with),
            show(without)
        );
        assert!(with.iter().all(|x| *x <= 1e-7), "S1 {scheme}: {with:?}");
        assert!(without[1] >= 0.03, "S1c {scheme}: {without:?}");
    }
}

#[test]
fn s2_a_gas_at_rest() {
    let cube = Cube::new("s2", 4);
    let gas = "[fluid]\ndensity = \"ideal_gas\"\nmode = \"low_mach\"\nreference_pressure = 1e5\nconductivity = 0.05\n";
    let solver = "algorithm = \"simplec\"\nmax_iterations = 400\ntolerance_u = 1e-14\ntolerance_p = 1e-14\n";
    let off = off_the_line(sim(&at_rest(&cube.mesh(), "upwind", ALWAYS, "line", gas, solver)), 400);
    println!("S2: {} (1e-6)", show(off));
    assert!(off.iter().all(|x| *x <= 1e-6), "S2: {off:?}");
}

/// Heat through the two walls over that of the closed form: 1 m/s between walls at 0, `sin(pi y)` at the inlet, no gradient at the end.
fn flow(n: usize) -> f64 {
    let cube = Cube::new(&format!("s3_{n}"), n);
    let mut text = format!(
        "[mesh]\n{}{LIQUID}[initial]\nvelocity = [1.0, 0.0, 0.0]\ntemperature = 0.5\n[energy]\nenabled = true\nbuoyancy = false\n\
         relax = 1.0\n{ALWAYS}[solver]\nconvection = \"central\"\n{FROZEN}\
         [boundaries.xmin]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\ntemperature = \"fixed\"\n\
         temperature_expression = \"1 [K] * sin(3.141592653589793 [1/m] * y)\"\n\
         [boundaries.xmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n\
         [boundaries.zmin]\nvelocity = \"symmetry\"\n[boundaries.zmax]\nvelocity = \"symmetry\"\n",
        cube.mesh()
    );
    for side in ["ymin", "ymax"] {
        text += &format!(
            "[boundaries.{side}]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\ntemperature = \"fixed\"\ntemperature_value = 0.0\n\
             [reports.{side}]\ntype = \"heat_flow\"\npatch = \"{side}\"\n"
        );
    }
    let mut sim = sim(&text);
    sim.run(400);
    assert!(sim.failure().is_none(), "{:?}", sim.failure());
    // T = X(x) sin(pi y) with X(0) = 1 and X'(1) = 0, a sum of e^(a x) and e^(b x)
    let root = (1.0 + (2.0 * K * PI).powi(2)).sqrt();
    let [a, b] = [(1.0 - root) / (2.0 * K), (1.0 + root) / (2.0 * K)];
    let mean = (b / a * (a.exp() - 1.0) - a / b * a.exp() * (1.0 - (-b).exp())) / (b - a * (a - b).exp());
    let exact = 2.0 * PI * K * mean;
    (heat(&sim, "ymin") + heat(&sim, "ymax")) / exact
}

#[test]
fn s3_the_heat_of_a_flow_between_walls() {
    let off = [8, 16].map(|n| (flow(n) - 1.0).abs());
    println!("S3: {} (2e-2, 1e-2)", show(off));
    assert!(off[0] <= 0.02 && off[1] <= 0.01, "S3: {off:?}");
}

#[test]
fn s4_in_time_and_with_radiation_and_no_bit_where_the_scheme_has_it() {
    let cube = Cube::new("s4", 4);
    let in_time = "algorithm = \"pimple\"\nfrozen_flow = true\ndt = 0.1\nend_time = 1.0\n";
    let steady = "algorithm = \"simplec\"\nmax_iterations = 20\n";
    let p1 = format!("{LIQUID}[radiation]\nmodel = \"p1\"\nabsorption_coefficient = 1.0\n");
    for (name, tables, solver) in [("in time", LIQUID, in_time), ("P1", p1.as_str(), steady)] {
        let run = |scheme: &str, energy: &str| {
            let mut sim = sim(&at_rest(&cube.mesh(), scheme, energy, "", tables, solver));
            for _ in 0..5 {
                sim.step();
            }
            assert!(sim.failure().is_none(), "S4 {name}: {:?}", sim.failure());
            let t = sim.field("T").unwrap();
            assert!(t.iter().all(|t| t.is_finite()), "S4 {name}");
            t.iter().map(|t| t.to_bits()).collect::<Vec<_>>()
        };
        assert_ne!(
            run("upwind", ALWAYS),
            run("upwind", ""),
            "S4 {name}: the key does nothing"
        );
        assert_eq!(run("linear_upwind", ALWAYS), run("linear_upwind", ""), "S4 {name}");
    }
}

#[test]
fn s5_the_key_is_refused_where_nothing_reads_it() {
    // every case starts without the key, so a refusal is that of the key
    let refused = |key: &str, tables: &str| {
        let walls = ["xmin", "xmax", "ymin", "ymax"].map(|w| format!("[boundaries.{w}]\nvelocity = \"fixed\"\n"));
        let text = |key: &str| {
            let walls = walls.concat();
            format!("[mesh]\ngenerator = \"box_2d\"\n[energy]\n{key}{walls}{tables}")
        };
        let plain = key.replace(ALWAYS, "");
        assert!(plain != key, "S5: the key is missing in {key}");
        sim(&text(&plain));
        let found = start(&text(key)).err().unwrap_or_default();
        found.iter().any(|d| d.path == "energy.slanted_diffusion")
    };
    let on = format!("enabled = true\n{ALWAYS}");
    assert!(!refused(&on, ""), "S5: refused where it belongs");
    assert!(refused(ALWAYS, ""), "S5: no energy equation");
    let melting = "[phase_change]\nenabled = true\nsolidus = 290.0\nliquidus = 300.0\nlatent_heat = 1000.0\n\
                   [solver]\nalgorithm = \"pimple\"\nfrozen_flow = true\n";
    assert!(refused(&on, melting), "S5: phase change");
    let free = "[multiphase]\nenabled = true\ndensity_1 = 1000.0\ndensity_2 = 1.0\nviscosity_1 = 1e-3\n\
                viscosity_2 = 1e-5\ninitial = { shape = \"half_space\", normal = [0.0, 1.0, 0.0], point = [0.0, 0.5, 0.0] }\n\
                [solver]\nalgorithm = \"pimple\"\n";
    assert!(refused(ALWAYS, free), "S5: free surface");
}

#[test]
fn s6_the_warning_sv326() {
    let cube = Cube::new("s6", 4);
    let found = |mesh: &str, scheme: &str, energy: &str, sides: &str| {
        let sim = sim(&at_rest(mesh, scheme, energy, sides, LIQUID, FROZEN));
        dynamic_setup_diagnostics(&sim).into_iter().find(|d| d.id == "SV326")
    };
    for scheme in SCHEMES {
        let d = found(&cube.mesh(), scheme, "", "").unwrap_or_else(|| panic!("S6: silent with {scheme}"));
        println!("{}", d.message);
        assert_eq!(
            (d.severity, d.path.as_str()),
            (Severity::Warning, "energy.slanted_diffusion")
        );
        assert_eq!(d.fix.unwrap()["value"], "always");
        assert!(
            found(&cube.mesh(), scheme, ALWAYS, "").is_none(),
            "S6: the fix, {scheme}"
        );
    }
    assert!(
        found(&cube.mesh(), "linear_upwind", "", "").is_none(),
        "S6: linear_upwind"
    );
    let bricks = "generator = \"box_3d\"\nnx = 4\nny = 4\nnz = 4\n";
    assert!(found(bricks, "upwind", "", "").is_none(), "S6: bricks");
    // no wall has a given temperature
    let text = at_rest(&cube.mesh(), "upwind", "", "", LIQUID, FROZEN);
    let warm = "temperature = \"fixed\"\ntemperature_expression = \"300 [K] + 100 [K/m] * x\"\n";
    let sim = sim(&text.replace(warm, ""));
    assert!(
        dynamic_setup_diagnostics(&sim).iter().all(|d| d.id != "SV326"),
        "S6: adiabatic"
    );
}
