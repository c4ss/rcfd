//! ADR 1160 (F-242): the Reference FMUs' bouncing ball (v0.0.42, BSD 2-clause, files in `fmi_bouncing_ball_f242/`) read
//! from its model description, run by `rcfd_api::fmi` without native code, against its published standalone output, and
//! used as a time-dependent inlet function of a transient channel run. Checks A1 to A5 of ADR 1160, limits fixed there.

use rcfd_api::case::Case;
use rcfd_api::fmi::{self, BouncingBall, CoSimulation, ModelDescription};
use rcfd_api::sim::Simulation;
use rcfd_io::datapack::sha256_hex;

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fmi_bouncing_ball_f242");
/// sha256 of the upstream files at tag v0.0.42 (ADR 1160, "What was read").
const FILES: [(&str, &str); 4] = [
    (
        "FMI2.xml",
        "164f51d4373bc1a932d443edcafafaec20a28fc088e1405a7a950e9454b4d792",
    ),
    (
        "FMI3.xml",
        "a3ea534af11ccb72f41b9cb6aba6c37f14b6c1c78e3321a592d96daf54763e52",
    ),
    (
        "BouncingBall_out.csv",
        "7123af5e548a120e20a8167a7ece4df442474b7788a31bf57d2c0c177702a150",
    ),
    (
        "LICENSE.txt",
        "3bd19affe120c783d1bb63f423ba1e5b31fed892d98d583001aac013a3432041",
    ),
];

fn read(name: &str) -> String {
    let bytes = std::fs::read(format!("{DIR}/{name}")).unwrap();
    let want = FILES.iter().find(|(n, _)| *n == name).unwrap().1;
    assert_eq!(sha256_hex(&bytes), want, "{name} is not the upstream file");
    String::from_utf8(bytes).unwrap()
}

/// (time, h, v) rows of the published output.
fn reference() -> Vec<[f64; 3]> {
    read("BouncingBall_out.csv")
        .lines()
        .skip(1)
        .map(|l| {
            let v: Vec<f64> = l.split(',').map(|s| s.parse().unwrap()).collect();
            [v[0], v[1], v[2]]
        })
        .collect()
}

fn cosim(xml: &str) -> CoSimulation<BouncingBall> {
    let md = ModelDescription::parse(xml).unwrap();
    let step = md.fixed_internal_step.unwrap_or(1e-3);
    CoSimulation::new(
        BouncingBall::from_description(&md).unwrap(),
        md.start_time.unwrap(),
        step,
    )
}

/// (time, h, v) at the communication points 0, 0.01, ..., 3.
fn run_standalone(xml: &str) -> Vec<[f64; 3]> {
    let mut cs = cosim(xml);
    let mut out = vec![[0.0, cs.model.h, cs.model.v]];
    let mut t = 0.0;
    for _ in 0..300 {
        cs.do_step(t, 0.01).unwrap();
        t += 0.01;
        out.push([t, cs.model.h, cs.model.v]);
    }
    out
}

#[test]
fn f242_a1_standalone_matches_the_published_output() {
    let r = reference();
    let s = run_standalone(&read("FMI3.xml"));
    assert_eq!(r.len(), 301);
    let (mut et, mut eh, mut ev) = (0.0f64, 0.0f64, 0.0f64);
    for (a, b) in s.iter().zip(&r) {
        et = et.max((a[0] - b[0]).abs());
        eh = eh.max((a[1] - b[1]).abs());
        ev = ev.max((a[2] - b[2]).abs() / b[2].abs().max(1.0));
    }
    eprintln!("A1: max |dt| {et:.3e}, max |dh| {eh:.3e} m, max |dv| {ev:.3e}");
    assert!(
        et <= 1e-12 && eh <= 1e-12 && ev <= 1e-12,
        "A1 missed: dt {et:e}, dh {eh:e}, dv {ev:e}"
    );
    // A1n: the continuum closed form is told apart from the discrete scheme
    let cont = r
        .iter()
        .filter(|x| x[0] <= 0.4)
        .map(|x| (1.0 - 9.81 * x[0] * x[0] / 2.0 - x[1]).abs())
        .fold(0.0, f64::max);
    eprintln!("A1n: continuum closed form against the published h, t <= 0.4 s: {cont:.3e} m");
    assert!(cont > 1e-4, "A1n: the control does not differ ({cont:e})");
}

const CASE: &str = r#"
[mesh]
generator = "channel_2d"
nx = 8
ny = 4
lx = 2.0
ly = 0.5
depth = 0.1
[physics]
nu = 0.01
rho = 1.0
[initial]
velocity = [1.0, 0.0, 0.0]
[boundaries.inlet]
velocity = "fixed"
[boundaries.outlet]
velocity = "zero_gradient"
pressure = "fixed"
[boundaries.walls]
velocity = "fixed"
[solver]
algorithm = "piso"
dt = 0.01
end_time = 3.0
pressure_rel_tol = 1e-10
pressure_max_iter = 2000
[reports.m_in]
type = "mass_flow"
patch = "inlet"
[reports.m_out]
type = "mass_flow"
patch = "outlet"
"#;

#[test]
fn f242_a2_coupled_inlet_and_outlet_follow_the_fmu() {
    let r = reference();
    let md = ModelDescription::parse(&read("FMI3.xml")).unwrap();
    let (t0, dt, stop) = (md.start_time.unwrap(), md.step_size.unwrap(), md.stop_time.unwrap());
    let mut cs = cosim(&read("FMI3.xml"));
    let samples = fmi::sample(&mut cs, "h", t0, dt, stop).unwrap();
    let mut case = Case::parse_toml(CASE).unwrap();
    fmi::set_inlet_function(&mut case, "inlet", 0, "ball", &samples, "m/s").unwrap();
    let mut sim = Simulation::new(&case).unwrap();
    let scale = 1.0 * 0.5 * 0.1; // rho A 1 m/s
    let (mut e_in, mut e_out, mut n) = (0.0f64, 0.0f64, 0usize);
    while !sim.is_done() {
        sim.step();
        n += 1;
        assert!(sim.failure().is_none(), "run failed: {:?}", sim.failure());
        let get = |k: &str| {
            sim.report_values()
                .into_iter()
                .find(|(x, _)| x == k)
                .unwrap()
                .1
                .unwrap()
                .value
        };
        let h = r[n][1];
        assert!(
            (sim.time() - r[n][0]).abs() < 1e-9,
            "step {n} at t = {} not {}",
            sim.time(),
            r[n][0]
        );
        e_in = e_in.max((-get("m_in") / scale - h).abs());
        e_out = e_out.max((get("m_out") / scale - h).abs());
    }
    eprintln!("A2: {n} steps, max |m_in/(rho A) + h| {e_in:.3e}; A3: max |m_out/(rho A) - h| {e_out:.3e}");
    assert_eq!(n, 300);
    assert!(e_in <= 1e-12, "A2 missed: {e_in:e}");
    assert!(e_out <= 1e-6, "A3 missed: {e_out:e}");
}

#[test]
fn f242_a4_model_descriptions_of_fmi2_and_fmi3() {
    let names = ["time", "h", "der(h)", "v", "der(v)", "g", "e", "v_min"];
    let causal = [
        "independent",
        "output",
        "local",
        "output",
        "local",
        "parameter",
        "parameter",
        "local",
    ];
    for (file, version, fixed) in [("FMI2.xml", "2.0", None), ("FMI3.xml", "3.0", Some(1e-3))] {
        let md = ModelDescription::parse(&read(file)).unwrap();
        assert_eq!(md.fmi_version, version);
        assert_eq!(md.model_name, "BouncingBall");
        assert_eq!(md.token, fmi::BOUNCING_BALL_TOKEN);
        assert_eq!(
            (md.start_time, md.stop_time, md.step_size),
            (Some(0.0), Some(3.0), Some(0.01))
        );
        assert_eq!(md.fixed_internal_step, fixed, "{file}");
        assert_eq!(md.variables.len(), 8, "{file}");
        for (i, v) in md.variables.iter().enumerate() {
            assert_eq!(
                (v.name.as_str(), v.value_reference, v.causality.as_str()),
                (names[i], i as u32, causal[i]),
                "{file}"
            );
        }
        for (n, s) in [("h", 1.0), ("v", 0.0), ("g", -9.81), ("e", 0.7), ("v_min", 0.1)] {
            assert_eq!(md.start(n).unwrap(), s, "{file} {n}");
        }
        assert_eq!(
            md.variable("der(h)").unwrap().derivative_of.as_deref(),
            Some("h"),
            "{file}"
        );
        assert_eq!(
            md.variable("der(v)").unwrap().derivative_of.as_deref(),
            Some("v"),
            "{file}"
        );
        assert_eq!(md.variable("h").unwrap().derivative_of, None, "{file}");
    }
    let bits = |s: Vec<[f64; 3]>| s.iter().flat_map(|x| x.map(f64::to_bits)).collect::<Vec<u64>>();
    assert_eq!(
        bits(run_standalone(&read("FMI2.xml"))),
        bits(run_standalone(&read("FMI3.xml")))
    );
}

#[test]
fn f242_a5_foreign_or_broken_descriptions_are_refused() {
    let xml = read("FMI3.xml");
    let other = ModelDescription::parse(&xml.replace("{1AE5E10D-9521-4DE3-80B9-D0EAAA7D5AF1}", "{0}")).unwrap();
    let e = BouncingBall::from_description(&other).unwrap_err();
    assert!(e.contains("instantiation token"), "{e}");
    let no_e = ModelDescription::parse(&xml.replace("name=\"e\"", "name=\"restitution\"")).unwrap();
    let e = BouncingBall::from_description(&no_e).unwrap_err();
    assert!(e.contains("'e'"), "{e}");
    let e = ModelDescription::parse("<?xml version=\"1.0\"?><model/>").unwrap_err();
    assert!(e.contains("fmiModelDescription"), "{e}");
    let e = ModelDescription::parse(&xml.replace("fmiVersion=\"3.0\"", "fmiVersion=\"1.0\"")).unwrap_err();
    assert!(e.contains("version"), "{e}");
    let mut cs = cosim(&xml);
    cs.do_step(0.0, 0.01).unwrap();
    let e = cs.do_step(0.0, 0.01).unwrap_err();
    assert!(e.contains("communication"), "{e}");
}
