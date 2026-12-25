// ADR 1553: the record of this file, the primary ADR of its tests.
//! F-1317 (ADR 1553): after a restart and before the first iteration the boundary pressure is that of the run which wrote the file.
//! Rows P1 to P3 and B1; N1 and N2 are ignored records of continued runs that differ from the uninterrupted one.

mod f1317;

use f1317::{channel, piso, radial, simplec, FAN_BOUNDARY, NETWORK, NU, P_OUT, TARGET, TOTAL, V_IN};
use rcfd_api::case::Case;
use rcfd_api::service::{Service, ServiceConfig};
use rcfd_api::sim::Simulation;
use rcfd_post::remap::RemapMethod;
use serde_json::{json, Value};
use std::path::PathBuf;

fn sim(t: &str) -> Simulation {
    let c = Case::parse_toml(t).unwrap_or_else(|e| panic!("{e:?}\n{t}"));
    Simulation::new(&c).unwrap_or_else(|e| panic!("{e:?}\n{t}"))
}

fn tmp(tag: &str) -> PathBuf {
    let tag: String = tag.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    let d = std::env::temp_dir().join(format!("rcfd_adr1553_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn steps(s: &mut Simulation, n: usize) {
    for _ in 0..n {
        s.step();
        assert!(s.failure().is_none(), "{:?}", s.failure());
    }
}

/// The run `t` after `n` steps, and a new simulation that has loaded its file and taken no step.
fn stopped_and_loaded(id: &str, t: &str, n: usize) -> (Simulation, Simulation) {
    let dir = tmp(id);
    let [file, again] = ["r", "again"].map(|n| dir.join(format!("{n}.rcfd")));
    let mut a = sim(t);
    steps(&mut a, n);
    a.save_restart(&file).unwrap_or_else(|e| panic!("{id}: {e}"));
    let mut b = sim(t);
    let r = b.restart_from(&file, RemapMethod::Gradient, None).unwrap();
    assert_eq!(r["restart"], "exact", "{id}: {r}");
    b.save_restart(&again).unwrap();
    assert!(
        std::fs::read(&file).unwrap() == std::fs::read(&again).unwrap(),
        "{id}: the file saved again"
    );
    std::fs::remove_dir_all(&dir).unwrap();
    (a, b)
}

/// The largest difference of two arrays, over the largest value of the first.
fn apart(a: &[f64], b: &[f64]) -> f64 {
    assert_eq!(a.len(), b.len());
    let top = a.iter().fold(1e-300_f64, |m, x| m.max(x.abs()));
    a.iter().zip(b).fold(0.0_f64, |m, (x, y)| m.max((x - y).abs())) / top
}

/// The largest difference over velocity, pressure, flux and turbulence, each over its largest value.
fn fields_apart(a: &Simulation, b: &Simulation) -> f64 {
    let names = ["ux", "uy", "uz", "p", "k", "epsilon", "omega", "nut"];
    let both = names.iter().filter_map(|n| Some((a.field(n).ok()?, b.field(n).ok()?)));
    both.map(|(x, y)| {
        if x == y {
            0.0
        } else {
            apart(&x, &y).max(f64::MIN_POSITIVE)
        }
    })
    .fold(
        if a.flux() == b.flux() {
            0.0
        } else {
            apart(a.flux(), b.flux())
        },
        f64::max,
    )
}

/// Row B1: `n` more steps of both give the same bits.
fn same_bits_later(id: &str, a: &mut Simulation, b: &mut Simulation) {
    steps(a, 12);
    steps(b, 12);
    assert_eq!(fields_apart(a, b), 0.0, "{id}: the continued run differs");
}

const VENT: &str = "bc_kind = \"vent\"\nloss_coefficient = 0.5";

#[test]
fn p1_b1_the_pressures_that_the_file_holds() {
    let run = |inlet: &str, outlet: &str, extra: &str| channel(inlet, outlet, NU, &simplec(), extra);
    let cases = [
        ("radial equilibrium", radial()),
        ("vent", run(V_IN, VENT, "")),
        ("total pressure", run(TOTAL, P_OUT, "")),
        ("target mass flow", run(TOTAL, TARGET, "")),
        ("network", run(V_IN, P_OUT, NETWORK)),
        ("fan boundary", run(P_OUT, P_OUT, FAN_BOUNDARY)),
        ("transient network", channel(V_IN, P_OUT, NU, &piso(""), NETWORK)),
    ];
    let mut bad = Vec::new();
    for (id, t) in cases {
        let (mut a, mut b) = stopped_and_loaded(id, &t, 12);
        let [pa, pb, p0] = [&a, &b, &sim(&t)].map(|s| s.boundary_field("p").unwrap());
        println!(
            "P1 {id}: loaded against the run {:.3e}; before any step {:.3e} (over the largest pressure)",
            apart(&pa, &pb),
            apart(&pa, &p0)
        );
        if pa != pb {
            bad.push(id);
        }
        same_bits_later(id, &mut a, &mut b);
    }
    assert!(bad.is_empty(), "P1: {bad:?}");
}

#[test]
fn p2_b1_the_pressures_that_follow_from_the_fields() {
    let outlet = |more: &str| format!("bc_kind = \"pressure_outlet\"\nbc_pressure = 0.0\n{more}");
    let drive = format!("{P_OUT}\npressure_value = -2.0");
    let cases = [
        (
            "opening",
            "bc_kind = \"opening\"\nbc_pressure = 0.0".to_string(),
            drive.clone(),
        ),
        ("total backflow", outlet("backflow_pressure = \"total\""), drive),
        ("area average", V_IN.to_string(), outlet("pressure_average = \"area\"")),
    ];
    for (id, inlet, outlet) in cases {
        let t = channel(&inlet, &outlet, NU, &simplec(), "");
        let (mut a, mut b) = stopped_and_loaded(id, &t, 3000);
        let [pa, pb] = [&a, &b].map(|s| s.boundary_field("p").unwrap());
        let d = apart(&pa, &pb);
        println!("P2 {id}: {d:.3e}");
        assert!(d <= 1e-8, "P2 {id}: {d}");
        same_bits_later(id, &mut a, &mut b);
    }
}

#[test]
fn p3_a_restart_that_takes_no_step_reports_the_outlet_pressure() {
    let dir = tmp("service");
    let t = format!(
        "{}\n[reports.p_radial]\ntype = \"area_average\"\npatch = \"zmax\"\nfield = \"p\"\n",
        radial()
    );
    let svc = Service::new(ServiceConfig {
        root: Some(dir.clone()),
        ..ServiceConfig::default()
    });
    let reports = |params: Value| -> Value {
        let s = svc.call("session.create", &json!({"toml": t})).unwrap();
        let mut p = params;
        p["session"] = s["session"].clone();
        svc.call("run.headless", &p).unwrap();
        svc.call("reports.get", &json!({"session": s["session"]})).unwrap()
    };
    let run = reports(json!({"max_steps": 12, "checkpoint": "r.rcfd"}));
    let read = reports(json!({"max_steps": 0, "continue_from": "r.rcfd"}));
    println!("P3 run {run}\nP3 restart without a step {read}");
    assert!(run["reports"][0]["value"].as_f64().is_some_and(|v| v != 0.0), "{run}");
    assert_eq!(run, read);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// How far the continued run is from the uninterrupted one after 1 and after 12 steps.
fn continued(id: &str, t: &str) -> f64 {
    let (mut a, mut b) = stopped_and_loaded(id, t, 12);
    let before = fields_apart(&a, &b);
    assert_eq!(before, 0.0, "{id}: after loading");
    steps(&mut a, 1);
    steps(&mut b, 1);
    let one = fields_apart(&a, &b);
    steps(&mut a, 11);
    steps(&mut b, 11);
    let twelve = fields_apart(&a, &b);
    println!("{id}: continued against uninterrupted, after 1 step {one:.3e}, after 12 {twelve:.3e}");
    one.max(twelve)
}

const KE: &str = "[turbulence]\nmodel = \"k_epsilon\"\nwall_function = \"non_equilibrium\"\nk_initial = 0.01\nepsilon_initial = 0.01\n";
const SST: &str = "[turbulence]\nmodel = \"k_omega_sst\"\nk_initial = 0.01\nomega_initial = 10.0\n";
const KE_IN: &str = "turbulence_spec = \"values\"\nk_value = 0.01\nepsilon_value = 0.01";
const SST_IN: &str = "turbulence_spec = \"values\"\nk_value = 0.01\nomega_value = 10.0";

#[test]
#[ignore = "known miss, ADR 1553 N1: the first sweep of the non-equilibrium wall function reads the boundary pressure of the initial field"]
fn n1_the_non_equilibrium_wall_function_known_miss() {
    let nu = "nu = 1e-4";
    let vent = channel(&format!("{V_IN}\n{KE_IN}"), VENT, nu, &simplec(), KE);
    let total = channel(&format!("{TOTAL}\n{KE_IN}"), P_OUT, nu, &simplec(), KE);
    let d = [("N1 vent", vent), ("N1 total pressure", total)].map(|(id, t)| continued(id, &t));
    assert_eq!(d, [0.0; 2]);
}

#[test]
#[ignore = "known miss, ADR 1553 N2: the first sweep reads the outlet velocity of the initial field"]
fn n2_an_outflow_with_a_viscosity_from_the_strain_rate_known_miss() {
    let out = "bc_kind = \"outflow\"";
    let sst = channel(&format!("{V_IN}\n{SST_IN}"), out, "nu = 1e-3", &simplec(), SST);
    let law = "[rheology]\nmodel = \"power_law\"\nconsistency_index = 0.1\npower_index = 0.6\nmax_viscosity = 100.0\nmin_viscosity = 1e-4\n";
    let power = channel(V_IN, out, NU, &simplec(), law);
    let d = [("N2 sst", sst), ("N2 power law", power)].map(|(id, t)| continued(id, &t));
    assert_eq!(d, [0.0; 2]);
}
