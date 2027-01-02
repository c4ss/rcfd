// ADR 1887: the record of this file, the primary ADR of its tests.
//! F-1831 (ADR 1887), request 2: a developed flow of a gas on a short piece with joined ends, from a case file. Row J5 is in
//! `crates/rcfd-fv/tests/gas_seam_f1831.rs`.

use rcfd_api::case::Case;
use rcfd_api::rules::check_case;
use rcfd_api::sim::Simulation;
use serde_json::Value;

const MODES: [&str; 2] = ["compressible", "low_mach"];
const N: usize = 64;
const LX: f64 = 0.0625;
const R: f64 = 287.0;
const T: f64 = 300.0;
const P: f64 = 1e5;
const MU: f64 = 0.1;
const K: f64 = 0.05;
/// The acceleration that gives a largest speed of 1 m/s between walls 1 m apart.
const A: f64 = 8.0 * MU * R * T / P;

fn gas(mode: &str) -> String {
    format!(
        "[physics]\nbody_force = [{A:?}, 0.0, 0.0]\n[fluid]\ndensity = \"ideal_gas\"\nmode = \"{mode}\"\ngas_constant = {R:?}\n\
         gamma = 1.4\nviscosity = {MU}\nconductivity = {K}\nreference_pressure = {P:?}\nconvective_diagonal = \"kept\"\n"
    )
}

fn walls(low: f64, high: f64) -> String {
    format!(
        "[boundaries.ymin]\nvelocity = \"fixed\"\ntemperature = \"fixed\"\ntemperature_value = {low:?}\n\
         [boundaries.ymax]\nvelocity = \"fixed\"\ntemperature = \"fixed\"\ntemperature_value = {high:?}\n"
    )
}

/// A piece of 4 cells along x with joined ends and `N` cells between two walls 1 m apart.
fn piece(fluid: &str, walls: &str, more: &str) -> String {
    format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 4\nny = {N}\nlx = {LX:?}\nly = 1.0\nperiodic_x = true\n{fluid}[energy]\nenabled = true\n\
         relax = 1.0\n[initial]\ntemperature = {T:?}\n{walls}[solver]\nalgorithm = \"simplec\"\nconvection = \"linear_upwind\"\n\
         max_iterations = 6000\ntolerance_u = 1e-13\ntolerance_p = 1e-13\n{more}"
    )
}

fn case(text: &str) -> Case {
    Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

fn run(text: &str) -> Simulation {
    let mut s = Simulation::new(&case(text)).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    while !s.is_done() {
        s.step();
    }
    assert_eq!(s.failure(), None);
    s
}

/// Friction on the two walls as the momentum equation takes it on straight cells: a gas has no force report.
fn friction(s: &Simulation) -> f64 {
    let (u, mesh) = (s.field("ux").unwrap(), &s.geom.mesh);
    let walls = ["ymin", "ymax"].map(|w| mesh.patch(w).unwrap().faces());
    (walls.into_iter().flatten())
        .map(|f| MU * u[mesh.owner()[f]] / s.geom.dn[f - s.geom.n_internal] * mesh.face_area(f))
        .sum()
}

/// Largest difference between a field and `exact(y)` over `scale`.
fn error(s: &Simulation, field: &str, scale: f64, exact: impl Fn(f64) -> f64) -> f64 {
    let v = s.field(field).unwrap();
    let c = s.geom.mesh.cell_centres();
    (v.iter().zip(c))
        .map(|(v, c)| (v - exact(c[1])).abs() / scale)
        .fold(0.0, f64::max)
}

fn whole(s: &Simulation, of: impl Fn(usize) -> f64) -> f64 {
    let v = s.geom.mesh.cell_volumes();
    (0..v.len()).map(|c| v[c] * of(c)).sum()
}

/// The rows that missed their limit; every mode is judged before the test ends.
#[derive(Default)]
struct Missed(Vec<String>);

impl Missed {
    fn judge(&mut self, row: String, value: f64, limit: f64) {
        let met = value.abs() <= limit;
        println!(
            "{row}: {value:.3e}, limit {limit:e}: {}",
            if met { "met" } else { "MISSED" }
        );
        if !met {
            self.0.push(format!("{row}: {value:e}"));
        }
    }

    fn none(self) {
        assert!(self.0.is_empty(), "{:?}", self.0);
    }
}

/// Row J6 for a settled gas: the mass of the start, equal fluxes at the two ends, and the balance of the heat that passes.
fn j6(missed: &mut Missed, name: &str, s: &Simulation, heat: f64) {
    let status = s.status_json();
    let number = |v: &Value| v.as_f64().unwrap();
    let volume = whole(s, |_| 1.0);
    let mass = number(&status["kept_mass"]["kg"]) / (P / (R * T) * volume) - 1.0;
    let mesh = &s.geom.mesh;
    let [a, b] = ["xmin", "xmax"].map(|p| mesh.patch(p).unwrap().faces());
    let rate: f64 = b.clone().map(|f| s.flux()[f]).sum();
    let gap = (a.zip(b))
        .map(|(f, g)| (s.flux()[f] + s.flux()[g]).abs())
        .fold(0.0, f64::max)
        / rate.abs().max(1e-300);
    let rest = number(&status["energy_balance"]["rest"]) / heat;
    println!(
        "J6 {name}: mass {mass:.1e}, pairs {gap:.1e}, heat {rest:.1e}; {} iterations; {} {}",
        s.iteration(),
        status["kept_mass"],
        status["energy_balance"]
    );
    missed.judge(format!("J6 {name}, mass"), mass, 1e-10);
    missed.judge(format!("J6 {name}, pairs"), gap, 1e-12);
    missed.judge(format!("J6 {name}, heat"), rest, 1e-6);
}

/// J1: the force and a source together.
#[test]
fn j1_a_force_and_a_source_give_the_two_parabolas() {
    let mut missed = Missed::default();
    let rise = 20.0;
    let q = 8.0 * K * rise;
    for mode in MODES {
        let s = run(&piece(
            &gas(mode),
            &walls(T, T),
            &format!("[zone_sources.q]\nvalue = {q:?}\n"),
        ));
        let t = error(&s, "T", rise, |y| T + rise * 4.0 * y * (1.0 - y));
        // the density follows the temperature: the force per volume is p / (R T(y)) a, so u has no plain parabola
        let p = s.status_json()["kept_mass"]["pressure_pa"].as_f64().unwrap();
        let exact = profile(|y| p / (R * (T + rise * 4.0 * y * (1.0 - y))) * A);
        let u = error(&s, "ux", 1.0, &exact);
        println!("J1 {mode}: u {u:.3e}, T {t:.3e}");
        j6(&mut missed, mode, &s, q * whole(&s, |_| 1.0));
        missed.judge(format!("J1 {mode}, u"), u, 1e-3);
        missed.judge(format!("J1 {mode}, T"), t, 1e-3);
    }
    missed.none();
}

/// L8: the settled state of J1 stays settled. Once no solve has anything left to do, each of them still starts, from rounding.
#[test]
fn l8_a_settled_state_stays_settled() {
    let mut missed = Missed::default();
    for mode in MODES {
        let heat = format!("[zone_sources.q]\nvalue = {:?}\n", 8.0 * K * 20.0);
        let mut s = Simulation::new(&case(&piece(&gas(mode), &walls(T, T), &heat))).unwrap();
        let (mut most, mut at) = (0.0f64, 0);
        while !s.is_done() {
            s.step();
            if s.iteration() > 300 {
                let rest = s.status_json()["energy_balance"]["rest"].as_f64().unwrap().abs();
                if rest.is_nan() || rest > most {
                    (most, at) = (rest, s.iteration());
                }
            }
        }
        assert_eq!(s.failure(), None);
        println!("L8 {mode}: largest rest at iteration {at}");
        missed.judge(format!("L8 {mode}"), most / (8.0 * K * 20.0 * whole(&s, |_| 1.0)), 1e-4);
    }
    missed.none();
}

/// The speed between two walls at rest under the force per volume `f(y)`, integrated on a grid far finer than the mesh.
fn profile(f: impl Fn(f64) -> f64) -> impl Fn(f64) -> f64 {
    let n = 20_000;
    let h = 1.0 / n as f64;
    // -mu u' = F - tau with F the integral of f: values at the grid points by the trapezoidal rule
    let (mut force, mut twice) = (vec![0.0; n + 1], vec![0.0; n + 1]);
    for i in 0..n {
        let y = i as f64 * h;
        force[i + 1] = force[i] + 0.5 * h * (f(y) + f(y + h));
        twice[i + 1] = twice[i] + 0.5 * h * (force[i] + force[i + 1]);
    }
    let tau = twice[n];
    move |y| {
        let x = y * n as f64;
        let i = (x as usize).min(n - 1);
        let g = twice[i] + (x - i as f64) * (twice[i + 1] - twice[i]);
        (tau * y - g) / MU
    }
}

/// J2: walls of 300 K and 600 K.
#[test]
fn j2_the_density_follows_the_temperature() {
    let mut missed = Missed::default();
    for mode in MODES {
        let s = run(&piece(&gas(mode), &walls(300.0, 600.0), ""));
        let t = |y: f64| 300.0 * (1.0 + y);
        // M R / integral(dV / T), M the mass at the start
        let level = P / T * 300.0 / std::f64::consts::LN_2;
        let p = s.status_json()["kept_mass"]["pressure_pa"].as_f64().unwrap();
        let exact = profile(|y| level / (R * t(y)) * A);
        let most = exact(0.45);
        let (u, dt) = (error(&s, "ux", most, &exact), error(&s, "T", 300.0, t));
        println!("J2 {mode}: u {u:.3e}, T {dt:.3e}, pressure {:.3e}", p / level - 1.0);
        // the heat that passes from wall to wall
        j6(&mut missed, mode, &s, K * 300.0 * whole(&s, |_| 1.0));
        missed.judge(format!("J2 {mode}, u"), u, 1e-3);
        missed.judge(format!("J2 {mode}, pressure"), p / level - 1.0, 1e-3);
    }
    missed.none();
}

/// J3: the gas against the constant density, walls 0.01 K apart.
#[test]
fn j3_a_gas_of_nearly_one_temperature_flows_as_at_constant_density() {
    let mut missed = Missed::default();
    let (low, high) = (T - 0.005, T + 0.005);
    let rho = P / (R * T);
    let constant = format!(
        "[physics]\nbody_force = [{A:?}, 0.0, 0.0]\nnu = {:?}\nrho = {rho:?}\ncp = {:?}\nconductivity = {K}\n",
        MU / rho,
        3.5 * R
    );
    let same = run(&piece(&constant, &walls(low, high), ""));
    let u = same.field("ux").unwrap();
    let rate = whole(&same, |c| rho * u[c]);
    for mode in MODES {
        let s = run(&piece(&gas(mode), &walls(low, high), ""));
        let (u, r) = (s.field("ux").unwrap(), s.field("rho").unwrap());
        let [m, f] = [
            whole(&s, |c| r[c] * u[c]) / rate - 1.0,
            friction(&s) / friction(&same) - 1.0,
        ];
        println!("J3 {mode}: mass flow {m:.2e} and friction {f:.2e} apart");
        missed.judge(format!("J3 {mode}, mass flow"), m, 1e-4);
        missed.judge(format!("J3 {mode}, friction"), f, 1e-4);
    }
    missed.none();
}

/// F4: the heat of friction between walls of one temperature. It warms the gas by 2/3 K, so the density stays even to 1e-3.
#[test]
fn f4_friction_heats_the_middle() {
    let mut missed = Missed::default();
    let rise = MU / (3.0 * K);
    for mode in MODES {
        let text =
            piece(&gas(mode), &walls(T, T), "").replace("relax = 1.0\n", "relax = 1.0\nviscous_heating = true\n");
        let s = run(&text);
        let e = error(&s, "T", rise, |y| T + rise * (1.0 - (2.0 * y - 1.0).powi(4)));
        println!("F4 {mode}: largest error {e:.3e} of the rise of {rise:.3} K");
        // the work of the force on the flow with a largest speed of 1 m/s
        j6(&mut missed, mode, &s, P / (R * T) * A * 2.0 / 3.0 * whole(&s, |_| 1.0));
        missed.judge(format!("F4 {mode}"), e, 1e-3);
    }
    missed.none();
}

/// J4: k-omega SST against the same piece at constant density.
#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: two settled turbulent flows, run in release")]
fn j4_a_turbulent_gas_flows_as_at_constant_density() {
    let of = |fluid: &str, model: &str, wall: &str| {
        let side = |p: &str| format!("[boundaries.{p}]\nvelocity = \"fixed\"\n{wall}");
        run(&format!(
            "[mesh]\ngenerator = \"box_2d\"\nnx = 4\nny = 40\nlx = 0.2\nly = 1.0\nperiodic_x = true\n{fluid}[initial]\n\
             velocity = [1.0, 0.0, 0.0]\ntemperature = 2.0\n[turbulence]\nmodel = \"k_omega_sst\"\nrelax = 0.6\n{model}{}{}\
             [solver]\nalgorithm = \"simplec\"\nconvection = \"linear_upwind\"\nalpha_u = 0.8\nmax_iterations = 20000\n\
             tolerance_u = 1e-14\ntolerance_p = 1e-14\n",
            side("ymin"),
            side("ymax")
        ))
    };
    let force = "[physics]\nbody_force = [0.005, 0.0, 0.0]\n";
    let old = of(
        &format!("{force}nu = 4e-5\nrho = 1.5\n"),
        "wall_omega_production = \"bounded\"\n",
        "",
    );
    let gas = format!(
        "{force}[energy]\nenabled = true\n[fluid]\ndensity = \"ideal_gas\"\nmode = \"low_mach\"\ngas_constant = 1.0\ngamma = 1.4\n\
         viscosity = 6e-5\nreference_pressure = 3.0\n"
    );
    let new = of(&gas, "", "temperature = \"fixed\"\ntemperature_value = 2.0\n");
    println!("J4 {:?}; {:?}", old.last(), new.last());
    let off = ["ux", "k", "omega", "nut", "y_plus"].map(|n| {
        let (a, b) = (new.field(n).unwrap(), old.field(n).unwrap());
        let most = b.iter().fold(0.0, |m: f64, x| m.max(x.abs()));
        let far = a.iter().zip(&b).map(|(x, y)| (x - y).abs()).fold(0.0, f64::max);
        (n, far / most)
    });
    println!("J4 {off:?}, limit 1e-8");
    assert!(off.iter().all(|o| o.1 <= 1e-8), "{off:?}");
}

/// R1, the part of this request: what joined ends do not take, and the warning of a heat without an end.
#[test]
fn r1_what_joined_ends_do_not_take_is_said() {
    let base = piece(&gas("low_mach"), &walls(T, T), "");
    for (text, path, words) in [
        (
            base.replace("\"simplec\"", "\"pimple\"\ndt = 0.1\nend_time = 1.0"),
            "mesh.periodic_x",
            "periodic meshes in a run in time (pimple)",
        ),
        (
            base.replace("[solver]\n", "[solver]\nbulk_velocity = 1.0\n"),
            "solver.bulk_velocity",
            "bulk",
        ),
        (
            base.replace(&format!("body_force = [{A:?}, 0.0, 0.0]\n"), "")
                .replace("[solver]\n", "[solver]\ncomponent_diagonal = \"per_component\"\n"),
            "mesh",
            "solver.component_diagonal = \"per_component\" is not available with periodic patches and a gas",
        ),
        (
            base.replace("[energy]\n", "hydrostatic_init = true\n[energy]\n"),
            "mesh",
            "fluid.hydrostatic_init is not available with periodic patches",
        ),
    ] {
        let found = match Case::parse_toml(&text) {
            Ok(c) => Simulation::new(&c).err().unwrap_or_default(),
            Err(e) => e,
        };
        assert!(
            found.iter().any(|d| d.path == path && d.message.contains(words)),
            "{path}: {found:?}"
        );
        println!("R1 {path}: met");
    }
    let warned = |text: &str| check_case(&case(text), None).into_iter().any(|d| d.id == "SV340");
    let source = "[zone_sources.q]\nvalue = 1.0\n";
    let open = base.replace("temperature = \"fixed\"", "temperature = \"zero_gradient\"");
    assert!(warned(&format!("{open}{source}")));
    assert!(!warned(&format!("{base}{source}")) && !warned(&open));
}
