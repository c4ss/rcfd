//! F-1695, ADR 1780: a gas run says when it does not keep its mass. The rows M1 to M6 and M8 and their limits are those of the
//! registration and its amendments.

use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::sim::Simulation;
use rcfd_mesh::mesh::{BoundarySpec, Mesh, PatchKind};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// A box of `n` bricks, each cut into six tetrahedra about its diagonal; patches `open` (x = 0), `piston` (x = l) and `side`.
fn tetrahedra(n: [usize; 3], l: [f64; 3]) -> Mesh {
    let id = |p: [usize; 3]| p[0] + (n[0] + 1) * (p[1] + (n[1] + 1) * p[2]);
    let mut points = Vec::new();
    for k in 0..=n[2] {
        for j in 0..=n[1] {
            for i in 0..=n[0] {
                points.push([0, 1, 2].map(|d| l[d] * [i, j, k][d] as f64 / n[d] as f64));
            }
        }
    }
    let mut cells: Vec<Vec<Vec<usize>>> = Vec::new();
    for q in 0..n[0] * n[1] * n[2] {
        let at = [q % n[0], q / n[0] % n[1], q / (n[0] * n[1])];
        for order in [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
            let mut p = at;
            let mut v = vec![id(p)];
            for d in order {
                p[d] += 1;
                v.push(id(p));
            }
            let face = |out: usize| (0..4).filter(|&i| i != out).map(|i| v[i]).collect();
            cells.push((0..4).map(face).collect());
        }
    }
    let mut seen: BTreeMap<Vec<usize>, usize> = BTreeMap::new();
    for f in cells.iter().flatten() {
        let mut f = f.clone();
        f.sort_unstable();
        *seen.entry(f).or_default() += 1;
    }
    // the ends of x, and the rest
    let outer: Vec<Vec<usize>> = seen.into_iter().filter(|(_, n)| *n == 1).map(|(f, _)| f).collect();
    let names = ["side", "open", "piston"];
    let name_of = |f: &[usize]| {
        let at = |x: f64| f.iter().all(|&p| (points[p][0] - x).abs() < 1e-12);
        names[usize::from(at(0.0)) + 2 * usize::from(at(l[0]))]
    };
    let patches = names.map(|name| BoundarySpec {
        name: name.into(),
        kind: PatchKind::Wall,
        faces: outer.iter().filter(|f| name_of(f) == name).cloned().collect(),
    });
    Mesh::from_cell_faces(points.clone(), &cells, &patches).unwrap()
}

/// The duct of 1080 tetrahedra on disk, removed at the end.
struct Duct(PathBuf);

impl Duct {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("rcfd_f1695_{name}_{}", std::process::id()));
        rcfd_io::openfoam::write_dir(&tetrahedra([20, 3, 3], [0.1, 0.015, 0.015]), &dir).unwrap();
        Duct(dir)
    }
}

impl Drop for Duct {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const FIXED: &str = "temperature = \"fixed\"\ntemperature_value = 300.0";
const FREE: &str = "temperature = \"zero_gradient\"";
const IDEAL: &str = "density = \"ideal_gas\"\ninner_iterations = 100\ninner_tolerance = 1e-9\n";
const MOVES: &str = "[dynamic_mesh]\nenabled = true\ndeformation = \"smoothing\"\nmoving_patches = [\"piston\"]\n\
                     fixed_patches = [\"open\"]\n\
                     displacement_expression_x = \"-0.015 [m] * (1 - cos(2 * 3.141592653589793 * t / 0.1 [s]))\"\n";

/// A case of the duct: gas at the start, conditions of the two ends, keys of `[fluid]`, time scheme, more tables.
struct Setting<'a> {
    start: f64,
    open: String,
    piston: &'a str,
    fluid: &'a str,
    scheme: &'a str,
    more: &'a str,
}

const REAL: &str = "eos = \"peng_robinson\"\nspecies = \"N2\"\n";
const DT: f64 = 2.5e-4;

impl Setting<'_> {
    /// The trial: gas of the temperature `start`, the opening with `temperature`, the other end moving.
    fn trial(start: f64, temperature: &str) -> Self {
        Setting {
            start,
            open: format!("velocity = \"zero_gradient\"\npressure = \"fixed\"\npressure_value = 1e5\n{temperature}\n"),
            piston: "velocity = \"fixed\"\n",
            fluid: IDEAL,
            scheme: "euler",
            more: MOVES,
        }
    }

    fn start(&self, duct: &Duct) -> Simulation {
        let text = format!(
            "[mesh]\nsource = \"file\"\nfile = {:?}\n[fluid]\n{}viscosity = 1.8e-5\nconductivity = 0.03\nreference_pressure = 1e5\n\
             [energy]\nenabled = true\nrelax = 1.0\n[initial]\ntemperature = {:?}\npressure = 1e5\n\
             [boundaries.side]\nvelocity = \"symmetry\"\n[boundaries.open]\n{}[boundaries.piston]\n{}\
             [solver]\nalgorithm = \"pimple\"\ntime_scheme = \"{}\"\ndt = {DT:?}\nend_time = 0.1\nconvection = \"upwind\"\n\
             momentum_rel_tol = 1e-6\npressure_rel_tol = 1e-6\n\
             [reports.mass]\ntype = \"volume_integral\"\nfield = \"rho\"\n\
             [reports.out_open]\ntype = \"mass_flow\"\npatch = \"open\"\n\
             [reports.out_piston]\ntype = \"mass_flow\"\npatch = \"piston\"\n{}",
            duct.0.to_string_lossy(),
            self.fluid,
            self.start,
            self.open,
            self.piston,
            self.scheme,
            self.more,
        );
        let said = |e: Vec<Diagnostic>| -> String { e.iter().map(|d| format!("\n  {d}")).collect() };
        let case = Case::parse_toml(&text).unwrap_or_else(|e| panic!("{}", said(e)));
        Simulation::new(&case).unwrap_or_else(|e| panic!("{}", said(e)))
    }
}

/// What a run of 100 steps says: its last errors, the balance made here from the reports, and its warnings.
struct Told {
    mass: f64,
    energy: Option<f64>,
    by_hand: f64,
    kinds: Vec<String>,
    texts: String,
    status: serde_json::Value,
    sim: Simulation,
}

fn run(name: &str, s: &Setting) -> Told {
    let duct = Duct::new(&name.replace(' ', "_"));
    let mut sim = s.start(&duct);
    let report = |sim: &Simulation, name: &str| -> f64 {
        let (_, v) = sim.report_values().into_iter().find(|(n, _)| n == name).unwrap();
        v.unwrap().value
    };
    let start = report(&sim, "mass");
    let (mut out, mut came, mut worst, mut warned) = (0.0, 0.0, 0.0_f64, Vec::new());
    for n in 1..=100 {
        sim.run(1);
        assert_eq!(sim.failure(), None, "{name}: step {n}");
        for w in ["out_open", "out_piston"].map(|r| DT * report(&sim, r)) {
            out += w;
            came -= w.min(0.0);
        }
        worst = worst.max(((report(&sim, "mass") - start + out) / (start + came)).abs());
        warned.extend(sim.take_runtime_warnings());
    }
    warned.retain(|w| w["kind"].as_str().is_some_and(|k| k.starts_with("gas_")));
    let told = Told {
        mass: sim.monitors.last("mass_error").expect("no monitor mass_error"),
        energy: sim.monitors.last("energy_error"),
        by_hand: worst,
        kinds: warned.iter().map(|w| w["kind"].as_str().unwrap().to_string()).collect(),
        texts: warned.iter().map(|w| format!("{}\n", w["message"])).collect(),
        status: sim.status_json()["gas_balance"].clone(),
        sim,
    };
    println!(
        "{name}: mass_error {:.3e}, by hand {:.3e}, energy_error {:?}, {}\n{}",
        told.mass, told.by_hand, told.energy, told.status, told.texts
    );
    told
}

impl Told {
    fn count(&self, kind: &str) -> usize {
        self.kinds.iter().filter(|k| *k == kind).count()
    }
}

#[test]
fn m1_m2_the_loss_of_the_trial_is_measured_and_said() {
    let mut told = run("M1", &Setting::trial(900.0, FIXED));
    assert!((told.mass - told.by_hand).abs() <= 1e-10, "M1");
    assert_eq!(told.count("gas_not_kept"), 1, "M2");
    for part in ["zero_gradient", "'open'", "limit 1e-4"] {
        assert!(told.texts.contains(part), "M2: no {part} in {}", told.texts);
    }
    assert!(told.status["sound"] == false, "M2");
    while !told.sim.is_done() {
        told.sim.run(50);
    }
    let reason = told.sim.stop_reason().unwrap_or_default().to_string();
    println!("M2 {reason}");
    assert!(
        reason.contains("not sound") && reason.contains("zero_gradient"),
        "M2: {reason}"
    );
    assert!(told.sim.html_report().contains("Mass or energy not kept"), "M2");
    panic!("numbers only");
}

#[test]
fn m3_m8_a_sound_run_is_not_blamed() {
    for (name, start, open, limit) in [("M3", 300.0, FIXED, 1e-5), ("M8", 900.0, FREE, 1e-6)] {
        let told = run(name, &Setting::trial(start, open));
        assert!((told.mass - told.by_hand).abs() <= 1e-10, "{name}");
        assert!(told.mass <= limit && told.energy.unwrap() <= 1e-5, "{name}");
        assert!(told.kinds.is_empty() && told.status["sound"] == true, "{name}");
    }
    panic!("numbers only");
}

#[test]
fn m4_the_energy_of_a_closed_box_with_a_moving_wall_and_warm_walls() {
    let warm = "velocity = \"fixed\"\ntemperature = \"fixed\"\ntemperature_value = 400.0\n";
    let s = Setting {
        open: warm.into(),
        piston: warm,
        ..Setting::trial(300.0, FIXED)
    };
    let told = run("M4", &s);
    assert!(told.energy.unwrap() <= 1e-5 && told.mass <= 1e-5, "M4");
    assert!(told.kinds.is_empty(), "M4");
    panic!("numbers only");
}

#[test]
fn m5_bdf2_a_real_gas_and_low_mach() {
    let low = format!("{IDEAL}mode = \"low_mach\"\n");
    let real = IDEAL.replace("ideal_gas", "real_gas") + REAL;
    // cold gas comes in slowly at one end and drives the hot gas out at the other
    let inflow =
        "velocity = \"fixed\"\nvelocity_value = [-1.0, 0.0, 0.0]\ntemperature = \"fixed\"\ntemperature_value = 300.0\n";
    for (name, fluid, scheme) in [
        ("M5 bdf2", IDEAL, "bdf2"),
        ("M5 low_mach", low.as_str(), "euler"),
        ("M5 real_gas", real.as_str(), "euler"),
    ] {
        let s = Setting {
            piston: inflow,
            fluid,
            scheme,
            more: "",
            ..Setting::trial(600.0, FREE)
        };
        let told = run(name, &s);
        assert!(told.mass <= 1e-6, "{name}: {:.3e}", told.mass);
        assert_eq!(told.energy, None, "{name}");
    }
    panic!("numbers only");
}

#[test]
fn m6_many_open_steps_are_said_once() {
    let fluid = IDEAL.replace("= 100", "= 2");
    let s = Setting {
        fluid: &fluid,
        ..Setting::trial(900.0, FIXED)
    };
    assert_eq!(run("M6", &s).count("gas_steps_open"), 1, "M6");
    panic!("numbers only");
}
