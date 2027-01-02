// ADR 1887: the record of this file, the primary ADR of its tests.
//! F-1831 (ADR 1887), request 1: a gas driven by `physics.body_force` and heated by `zone_sources`, in steady runs.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use serde_json::Value;

const MODES: [&str; 2] = ["compressible", "low_mach"];
const N: usize = 64;
const R: f64 = 287.0;
const T: f64 = 300.0;
const P: f64 = 1e5;
const MU: f64 = 0.1;
const K: f64 = 0.05;
/// The acceleration that gives a largest speed of 1 m/s between walls 1 m apart.
const A: f64 = 8.0 * MU * R * T / P;

fn gas(mode: &str) -> String {
    format!(
        "[fluid]\ndensity = \"ideal_gas\"\nmode = \"{mode}\"\ngas_constant = {R:?}\ngamma = 1.4\nviscosity = {MU}\n\
         conductivity = {K}\nreference_pressure = {P:?}\nconvective_diagonal = \"kept\"\n"
    )
}

/// The same gas at constant density.
fn constant() -> String {
    let rho = P / (R * T);
    format!(
        "[physics]\nnu = {:?}\nrho = {rho:?}\ncp = {:?}\nconductivity = {K}\n",
        MU / rho,
        3.5 * R
    )
}

fn walls(low: f64, high: f64) -> String {
    format!(
        "[boundaries.ymin]\nvelocity = \"fixed\"\ntemperature = \"fixed\"\ntemperature_value = {low:?}\n\
         [boundaries.ymax]\nvelocity = \"fixed\"\ntemperature = \"fixed\"\ntemperature_value = {high:?}\n"
    )
}

/// A box of 4 cells along x and `N` between two walls 1 m apart; `ends` are the conditions of its two ends.
fn slab(fluid: &str, ends: &str, walls: &str, more: &str) -> String {
    let ends: String = ["xmin", "xmax"]
        .iter()
        .map(|p| format!("[boundaries.{p}]\n{ends}\n"))
        .collect();
    format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 4\nny = {N}\nlx = 0.0625\nly = 1.0\n{fluid}[energy]\nenabled = true\nrelax = 1.0\n\
         [initial]\ntemperature = {T:?}\n{ends}{walls}[solver]\nalgorithm = \"simplec\"\nconvection = \"linear_upwind\"\n\
         simplec_boundary_compensation = true\nmax_iterations = 6000\ntolerance_u = 1e-12\ntolerance_p = 1e-12\n{more}"
    )
}

fn open(pressure: f64) -> String {
    format!("velocity = \"zero_gradient\"\npressure = \"fixed\"\npressure_value = {pressure:?}")
}

fn force(a: f64) -> String {
    format!("body_force = [{a:?}, 0.0, 0.0]\n")
}

const RATE: &str = "[reports.m]\ntype = \"mass_flow\"\npatch = \"xmax\"\n";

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

fn report(s: &Simulation, name: &str) -> f64 {
    let (_, value) = s.report_values().into_iter().find(|(n, _)| n == name).unwrap();
    value.unwrap().value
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

fn balance(s: &Simulation) -> Value {
    let b = s.status_json()["energy_balance"].clone();
    assert!(b.is_object(), "no energy_balance");
    b
}

fn of(b: &Value, key: &str) -> f64 {
    b[key].as_f64().unwrap()
}

fn driven(mode: &str, a: f64, low: f64, high: f64) -> String {
    let back = if mode == "compressible" { P } else { 0.0 };
    let fluid = format!("[physics]\n{}{}", force(a), gas(mode));
    slab(&fluid, &open(back), &walls(low, high), RATE)
}

/// F1 and F3.
#[test]
fn f1_a_force_gives_the_parabola_of_a_channel() {
    let mut missed = Missed::default();
    for mode in MODES {
        let s = run(&driven(mode, A, T, T));
        let e = error(&s, "ux", 1.0, |y| 4.0 * y * (1.0 - y));
        let weight: f64 = (s.field("rho").unwrap().iter())
            .zip(s.geom.mesh.cell_volumes())
            .map(|(r, v)| r * v * A)
            .sum();
        let wall = friction(&s);
        println!(
            "F1 {mode}: largest error {e:.3e} after {} iterations; F3: {wall:.9e} on the walls of {weight:.9e}, {:.1e} apart",
            s.iteration(),
            (wall / weight - 1.0).abs()
        );
        missed.judge(format!("F1 {mode}"), e, 1e-3);
        missed.judge(format!("F3 {mode}"), wall / weight - 1.0, 1e-6);
    }
    missed.none();
}

/// F2: a closed column at rest.
#[test]
fn f2_a_closed_column_stands_still() {
    let (a, height) = (1000.0, 1.0);
    let k = a / (R * T);
    let fluid = format!("[physics]\nbody_force = [0.0, {a:?}, 0.0]\n{}", gas("compressible"));
    let fluid = format!("{fluid}hydrostatic_init = true\n");
    let s = run(&slab(&fluid, "velocity = \"fixed\"", &walls(T, T), "").replace("6000", "300"));
    // the mean pressure is that of the start, since the mass is kept
    let foot = P * k * height / ((k * height).exp() - 1.0);
    let e = error(&s, "p_abs", P, |y| foot * (k * y).exp());
    let speed = s.field("speed").unwrap().into_iter().fold(0.0, f64::max);
    println!("F2: largest error {e:.3e}, largest speed {speed:.1e}");
    assert!(e <= 1e-3, "{e}");
}

/// F5: the gas against the constant density, walls 0.01 K apart.
#[test]
fn f5_a_gas_of_nearly_one_temperature_flows_as_at_constant_density() {
    let (low, high) = (T - 0.005, T + 0.005);
    let gas = run(&driven("low_mach", A, low, high));
    let fluid = format!("{}{}", constant(), force(A));
    let same = run(&slab(&fluid, &open(0.0), &walls(low, high), RATE));
    let [m, f] = [
        report(&gas, "m") / report(&same, "m") - 1.0,
        friction(&gas) / friction(&same) - 1.0,
    ];
    let mut missed = Missed::default();
    missed.judge("F5 mass flow".into(), m, 1e-4);
    missed.judge("F5 friction".into(), f, 1e-4);
    missed.none();
}

/// A gas at rest with the heat `q` (the lines of a zone source).
fn heated(fluid: &str, q: &str) -> String {
    slab(
        fluid,
        "velocity = \"fixed\"",
        &walls(T, T),
        &format!("[zone_sources.q]\n{q}\n"),
    )
}

/// S1.
#[test]
fn s1_a_source_gives_the_parabola_of_conduction() {
    let rise = 20.0;
    let mut missed = Missed::default();
    for mode in MODES {
        let s = run(&heated(&gas(mode), &format!("value = {:?}", 8.0 * K * rise)));
        let e = error(&s, "T", rise, |y| T + rise * 4.0 * y * (1.0 - y));
        println!(
            "S1 {mode}: largest error {e:.3e} after {} iterations; {}",
            s.iteration(),
            balance(&s)
        );
        missed.judge(format!("S1 {mode}"), e, 1e-3);
    }
    missed.none();
}

/// S2: a source in the lower half, by value and by expression.
#[test]
fn s2_the_heat_of_a_source_is_accounted_for() {
    let zone = "zone = \"box\"\nbox_min = [-1.0, -1.0, -10.0]\nbox_max = [1.0, 0.5, 10.0]\n";
    let mut missed = Missed::default();
    for mode in MODES {
        for (name, q, whole) in [
            ("value", "value = 8.0", 4.0 * 0.0625),
            // the mean of y over the lower half is 1/4
            (
                "expression",
                "value_expression = \"32 [W/m^3] * y / 1 [m]\"",
                4.0 * 0.0625,
            ),
        ] {
            let s = run(&heated(&gas(mode), &format!("{zone}{q}")));
            let depth: f64 = s.geom.mesh.cell_volumes().iter().sum::<f64>() / 0.0625;
            let b = balance(&s);
            let (given, rest) = (
                of(&b, "sources") / (whole * depth) - 1.0,
                of(&b, "rest") / of(&b, "sources"),
            );
            println!("S2 {mode}, {name}: source {given:.1e} off, rest {rest:.1e}; {b}");
            missed.judge(format!("S2 {mode}, {name}, source"), given, 1e-6);
            missed.judge(format!("S2 {mode}, {name}, rest"), rest, 1e-6);
        }
    }
    missed.none();
}

/// S3: the same source at constant density.
#[test]
fn s3_a_source_heats_a_gas_as_it_heats_a_fluid_of_constant_density() {
    let rise = 0.01;
    let q = format!("value = {:?}", 8.0 * K * rise);
    let rises = [gas("low_mach"), constant()].map(|fluid| {
        let t = run(&heated(&fluid, &q)).field("T").unwrap();
        t.into_iter().map(|t| t - T).collect::<Vec<f64>>()
    });
    let apart = (rises[0].iter().zip(&rises[1]))
        .map(|(a, b)| (a - b).abs() / rise)
        .fold(0.0, f64::max);
    println!("S3: {apart:.2e} of the rise apart");
    assert!(apart <= 1e-4, "{apart}");
}

/// B1: a gas without the new keys has no new part in its status.
#[test]
fn b1_without_the_keys_nothing_is_added() {
    let text = slab(&gas("low_mach"), "velocity = \"fixed\"", &walls(T, T + 1.0), "").replace("6000", "3");
    let s = run(&text);
    assert!(s.status_json().get("energy_balance").is_none());
}

/// R1, the part of this request.
#[test]
fn r1_what_a_gas_does_not_take_is_said() {
    let base = heated(&gas("low_mach"), "value = 8.0");
    let pushed = driven("low_mach", A, T, T);
    let in_time = |t: &str| t.replace("\"simplec\"", "\"pimple\"\ndt = 0.1\nend_time = 1.0");
    let solver = |t: &str, line: &str| t.replace("[solver]\n", &format!("[solver]\n{line}\n"));
    for (text, path, words) in [
        (
            in_time(&base),
            "zone_sources.q",
            "a zone source in a run in time (pimple) is not supported",
        ),
        (
            base.replace("value = 8.0", "kind = \"fixed_value\"\nvalue = 300.0"),
            "zone_sources.q.kind",
            "kind = \"fixed_value\" is not supported with fluid.density = \"ideal_gas\"",
        ),
        (
            format!("{base}linear_coefficient = 1.0\n"),
            "zone_sources.q.linear_coefficient",
            "a linear part is not supported with fluid.density = \"ideal_gas\"",
        ),
        (
            in_time(&pushed),
            "physics.body_force",
            "physics.body_force in a run in time (pimple) is not supported",
        ),
        (
            solver(&pushed, "velocity_correction = \"face_flux\""),
            "solver.velocity_correction",
            "where the velocity is formed from the faces already",
        ),
        (
            solver(&pushed, "component_diagonal = \"per_component\""),
            "solver.component_diagonal",
            "a body force in the variable-density solver",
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
}
