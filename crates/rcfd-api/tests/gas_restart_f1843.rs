// ADR 1899: the record of this file, the primary ADR of its tests.
//! F-1843 (ADR 1899): a steady run with an ideal gas that is stopped, saved and carried on gives the bits of the uninterrupted
//! run. Rows B1 to B3 and B6 (bits), N1 and N2 (each array), W1 (files of the wrong kind), W2 (other gas data), W3 (the warning of a run
//! that writes no file). Row B4 and B5 are in `rcfd-cli`.

mod f1843;

use f1843::{compressible, held, Channel, CHANNEL, FLOW, TOTAL};
use rcfd_api::case::Case;
use rcfd_api::runctl::{self, RunOptions};
use rcfd_api::sim::Simulation;
use rcfd_io::container::Container;
use rcfd_post::remap::RemapMethod;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

const HALF: usize = 12;

fn sim(t: &str) -> Simulation {
    let c = Case::parse_toml(t).unwrap_or_else(|e| panic!("{e:?}\n{t}"));
    Simulation::new(&c).unwrap_or_else(|e| panic!("{e:?}\n{t}"))
}

fn tmp(tag: &str) -> PathBuf {
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    let n = CALLS.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("rcfd_f1843_{tag}_{}_{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Named numbers as bits.
type Bits = Vec<(String, Vec<u64>)>;

fn bits(v: &[f64]) -> Vec<u64> {
    v.iter().map(|x| x.to_bits()).collect()
}

/// `n` iterations: index and residuals of each.
fn steps(s: &mut Simulation, n: usize) -> Bits {
    let mut out = Bits::new();
    for _ in 0..n {
        let i = s.step();
        assert!(s.failure().is_none(), "{:?}", s.failure());
        out.push((
            format!("iteration {}", i.index),
            bits(&[i.res_u, i.res_p, i.continuity]),
        ));
    }
    out
}

const FIELDS: [&str; 12] = [
    "ux", "uy", "uz", "p", "T", "rho", "mach", "p_abs", "k", "omega", "nut", "y_plus",
];

/// Cell fields and flux.
fn cells(s: &Simulation) -> Bits {
    let mut out = vec![("flux".to_string(), bits(s.flux()))];
    for name in FIELDS {
        if let Ok(v) = s.field(name) {
            assert!(v.iter().all(|x| x.is_finite()), "{name} is not finite");
            out.push((name.to_string(), bits(&v)));
        }
    }
    out
}

/// Everything else a user can read after iteration `from`: boundary values, monitors, reports.
fn outputs(s: &Simulation, from: usize) -> Bits {
    let mut out = Bits::new();
    for name in FIELDS {
        if let Ok(v) = s.boundary_field(name) {
            out.push((format!("{name} on the boundary"), bits(&v)));
        }
    }
    for name in s.monitors.names() {
        if let Some(x) = s.monitors.since(name, from as f64) {
            out.push((format!("monitor {name}"), [bits(&x.x), bits(&x.y)].concat()));
        }
    }
    for (name, v) in s.report_values() {
        out.push((format!("report {name}"), bits(&[v.unwrap().value])));
    }
    out
}

fn differing(a: &Bits, b: &Bits) -> Vec<String> {
    let names = |x: &Bits| x.iter().map(|(n, _)| n.clone()).collect::<Vec<_>>();
    assert_eq!(names(a), names(b));
    let pairs = a.iter().zip(b).filter(|(x, y)| x != y);
    pairs.map(|(x, _)| x.0.clone()).collect()
}

/// B1 to B3 and B6.
#[test]
fn b1_to_b3_the_bits_of_the_uninterrupted_run() {
    let dir = tmp("bits");
    let mut bad = Vec::new();
    for (id, t) in held() {
        let before = bad.len();
        let (file, again) = (dir.join("r.rcfd"), dir.join("again.rcfd"));
        let mut a = sim(&t);
        steps(&mut a, HALF);
        assert!(a.supports_restart(), "{id}: {}", a.no_restart_because());
        a.save_restart(&file).unwrap();
        let mut b = sim(&t);
        let report = b.restart_from(&file, RemapMethod::Gradient, None).unwrap();
        assert_eq!(report["restart"], "exact", "{id}: {report}");
        assert!(report.get("fluid").is_none(), "{id}: {report}");
        assert!(b.take_runtime_warnings().is_empty(), "{id}: a warning");
        let mut note = |what: Vec<String>, when: &str| {
            bad.extend(what.into_iter().map(|w| format!("{id}: {w} {when}")));
        };
        note(differing(&cells(&a), &cells(&b)), "after loading");
        b.save_restart(&again).unwrap();
        let equal = |x: &Path, y: &Path| std::fs::read(x).unwrap() == std::fs::read(y).unwrap();
        if !equal(&file, &again) {
            note(vec!["the file".into()], "written again after loading");
        }
        let (x, y) = (steps(&mut a, HALF), steps(&mut b, HALF));
        note(differing(&x, &y), "");
        assert_eq!(b.iteration(), 2 * HALF, "{id}");
        note(differing(&cells(&a), &cells(&b)), "at the end");
        let (x, y) = (outputs(&a, HALF), outputs(&b, HALF));
        assert!(x.iter().any(|o| o.0 == "report heat") && x.iter().any(|o| o.0.starts_with("monitor")));
        note(differing(&x, &y), "at the end");
        a.save_restart(&file).unwrap();
        b.save_restart(&again).unwrap();
        if !equal(&file, &again) {
            note(vec!["the file".into()], "at the end");
        }
        println!("{id}: {} parts of {} differ", bad.len() - before, x.len());
    }
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(bad.is_empty(), "{bad:#?}");
}

/// The file `from` with `change` made to each of its sections; `None` leaves the section out.
fn changed(from: &Path, to: &Path, change: impl Fn(&str, Vec<u8>) -> Option<Vec<u8>>) {
    let c = Container::read_file(from).unwrap();
    let mut out = Container::new();
    for name in c.names() {
        if let Some(b) = change(name, c.get(name).unwrap().to_vec()) {
            out.put(name, b);
        }
    }
    out.write_file(to).unwrap();
}

/// N1: what the next iteration needs; `mass` holds the kept mass and the reference density. `body_ratio` is not in the list: the
/// solver keeps it, and no number of a steady run follows from it today (amendment 2).
#[test]
fn n1_each_array_is_read_by_the_next_iteration() {
    let dir = tmp("needed");
    let needed = [
        "u",
        "p",
        "T",
        "rho",
        "phi",
        "vflux",
        "p_th",
        "mass 0",
        "mass 1",
        "h",
        "turb.k",
        "turb.omega",
        "turb.mu_t",
        "turb.wall_mu_t",
        "turb.started",
    ];
    let mut seen = vec![Vec::new(); needed.len()];
    for (id, t) in held() {
        let (file, other) = (dir.join("r.rcfd"), dir.join("other.rcfd"));
        let mut a = sim(&t);
        steps(&mut a, HALF);
        a.save_restart(&file).unwrap();
        steps(&mut a, HALF);
        let end = cells(&a);
        for (i, name) in needed.iter().enumerate() {
            let (section, only) = match name.split_once(' ') {
                Some((s, n)) => (s, n.parse::<usize>().ok()),
                None => (*name, None),
            };
            let c = Container::read_file(&file).unwrap();
            let Ok(mut v) = c.get_f64s(section) else { continue };
            for (j, x) in v.iter_mut().enumerate() {
                if only.is_none() || only == Some(j) {
                    *x = if section == "turb.started" {
                        0.0
                    } else {
                        *x * (1.0 + 1e-3)
                    };
                }
            }
            let mut with = Container::new();
            with.put_f64s(section, &v);
            changed(&file, &other, |n, b| {
                Some(if n == section { with.get(n).unwrap().to_vec() } else { b })
            });
            let mut b = sim(&t);
            b.load_restart(&other).unwrap();
            steps(&mut b, HALF);
            if !differing(&end, &cells(&b)).is_empty() {
                seen[i].push(id.clone());
            }
        }
    }
    std::fs::remove_dir_all(&dir).unwrap();
    for (name, by) in needed.iter().zip(&seen) {
        println!("N1 {name}: {by:?}");
    }
    let unread: Vec<_> = needed
        .iter()
        .zip(&seen)
        .filter(|x| x.1.is_empty())
        .map(|x| x.0)
        .collect();
    assert!(unread.is_empty(), "no case reads {unread:?}");
}

/// `load_restart` and `restart_from` both refuse `file` with words that hold each of `words`, and leave the run as it was.
fn refused(id: &str, t: &str, file: &Path, words: &[&str]) {
    let mut s = sim(t);
    let before = cells(&s);
    let (a, b) = (s.load_restart(file), s.restart_from(file, RemapMethod::Gradient, None));
    for e in [a.map(|()| Value::Null), b] {
        let e = e.expect_err(id).to_string();
        println!("{id}: {e}");
        for w in words {
            assert!(e.contains(w), "{id}: '{w}' is not in: {e}");
        }
    }
    assert!(differing(&before, &cells(&s)).is_empty(), "{id}: the run was changed");
    assert_eq!(s.step().index, 1, "{id}: the count was changed");
}

/// N2.
#[test]
fn n2_an_array_of_another_length_or_none_is_refused() {
    let dir = tmp("cut");
    let low_mach = Channel { inlet: FLOW, ..CHANNEL }.text();
    for (t, count) in [(low_mach, 22), (compressible("simplec", true, TOTAL), 24)] {
        cut_or_left_out(&dir, &t, count);
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

fn cut_or_left_out(dir: &Path, t: &str, count: usize) {
    let (file, other) = (dir.join("r.rcfd"), dir.join("other.rcfd"));
    let mut a = sim(t);
    steps(&mut a, 2);
    a.save_restart(&file).unwrap();
    let c = Container::read_file(&file).unwrap();
    let arrays = c.names().into_iter().filter(|n| !matches!(*n, "meta" | "mesh"));
    let arrays: Vec<&str> = arrays.collect();
    assert_eq!(arrays.len(), count, "{arrays:?}");
    for name in arrays {
        let short = name.trim_start_matches("turb.");
        changed(&file, &other, |n, b| (n != name).then_some(b));
        refused("N2 left out", t, &other, &[&format!("'{short}'")]);
        // a section is its numbers of 8 bytes, whatever stands before them
        let mut cut = Container::new();
        let v = c.get_f64s(name).unwrap();
        cut.put_f64s(name, &v[1..]);
        changed(&file, &other, |n, b| {
            Some(if n == name { cut.get(n).unwrap().to_vec() } else { b })
        });
        refused(
            "N2 cut",
            t,
            &other,
            &[&format!("'{short}'"), &format!("{} values", v.len() - 1)],
        );
    }
}

const WALLS: &str = "[boundaries.xmin]\nvelocity = \"fixed\"\n[boundaries.xmax]\nvelocity = \"fixed\"\n[boundaries.ymin]\nvelocity = \"fixed\"\n[boundaries.ymax]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n";

/// A lid-driven box at constant density.
fn cavity(solver: &str, extra: &str) -> String {
    format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 8\nny = 8\nlx = 1.0\nly = 1.0\n[physics]\nnu = 0.01\n{WALLS}[solver]\n{solver}\nconvection = \"upwind\"\n{extra}"
    )
}

const STEADY: &str = "algorithm = \"simplec\"\nmax_iterations = 1000\ntolerance_u = 1e-14\ntolerance_p = 1e-14";
const IN_TIME: &str = "algorithm = \"piso\"\ndt = 0.01\nend_time = 10.0";
const K_EPSILON: &str = "[turbulence]\nmodel = \"k_epsilon\"\nk_initial = 0.01\nepsilon_initial = 0.01\n";

/// The moving lid asks for a turbulence length.
fn k_epsilon() -> String {
    let lid = "velocity_value = [1.0, 0.0, 0.0]\n";
    cavity(STEADY, K_EPSILON).replace(lid, &format!("{lid}turbulence_length = 0.07\n"))
}

fn gas(solver: &str, mode: &str, density: &str) -> String {
    format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 8\nny = 8\nlx = 1.0\nly = 1.0\n[fluid]\nmode = \"{mode}\"\nviscosity = 1e-2\n{density}\n\
         [energy]\nenabled = true\n[initial]\ntemperature = 300.0\n{WALLS}[solver]\n{solver}\nconvection = \"upwind\"\n"
    )
}
const IDEAL: &str = "density = \"ideal_gas\"";
const PIMPLE: &str = "algorithm = \"pimple\"\ndt = 1e-3\nend_time = 10.0";

/// W1.
#[test]
fn w1_a_file_of_the_wrong_kind_is_refused() {
    let dir = tmp("kind");
    let write = |name: &str, t: &str| {
        let file = dir.join(name);
        let mut s = sim(t);
        steps(&mut s, 2);
        s.save_restart(&file).unwrap();
        file
    };
    let (sst, laminar) = (
        CHANNEL.text(),
        Channel {
            turbulence: "",
            ..CHANNEL
        }
        .text(),
    );
    let constant = cavity(STEADY, "");
    let with_gas = gas(STEADY, "low_mach", IDEAL);
    let (of_sst, of_laminar) = (write("sst", &sst), write("laminar", &laminar));
    let (of_gas, of_constant) = (write("gas", &with_gas), write("constant", &constant));
    let of_time = write("time", &cavity(IN_TIME, ""));
    let of_k_epsilon = write("ke", &k_epsilon());
    let needs_gas = ["fluid.density = \"ideal_gas\"", "only a case with this gas"];
    refused("W1 gas into constant density", &constant, &of_gas, &needs_gas);
    refused("W1 gas into a run in time", &cavity(IN_TIME, ""), &of_gas, &needs_gas);
    refused("W1 gas into k_epsilon", &k_epsilon(), &of_sst, &needs_gas);
    for file in [&of_constant, &of_time, &of_k_epsilon] {
        refused(
            "W1 no gas into gas",
            &with_gas,
            file,
            &["without a gas", "fluid.density = \"ideal_gas\""],
        );
    }
    let models = ["turbulence.model = \"laminar\"", "turbulence.model = \"k_omega_sst\""];
    refused("W1 laminar into k_omega_sst", &sst, &of_laminar, &models);
    refused("W1 k_omega_sst into laminar", &laminar, &of_sst, &models);
    let finer = Channel {
        cells: [26, 12],
        ..CHANNEL
    }
    .text();
    refused("W1 another mesh", &finer, &of_sst, &["different mesh"]);
    refused(
        "W1 gas into gas in time",
        &gas(PIMPLE, "low_mach", IDEAL),
        &of_gas,
        &["solver.algorithm = \"pimple\""],
    );
    let compressible = gas(STEADY, "compressible", IDEAL);
    let of_compressible = write("compressible", &compressible);
    let modes = ["fluid.mode = \"compressible\"", "fluid.mode = \"low_mach\""];
    refused("W1 low_mach into compressible", &compressible, &of_gas, &modes);
    refused("W1 compressible into low_mach", &with_gas, &of_compressible, &modes);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// W2.
#[test]
fn w2_other_data_of_the_gas() {
    let dir = tmp("data");
    let file = dir.join("r.rcfd");
    let t = CHANNEL.text();
    let mut a = sim(&t);
    steps(&mut a, 2);
    a.save_restart(&file).unwrap();
    for (key, old, new) in [
        ("gas_constant", "1.0", "1.1"),
        ("gamma", "1.4", "1.3"),
        ("reference_pressure", "3.0", "3.1"),
    ] {
        let other = t.replace(&format!("\n{key} = {old}\n"), &format!("\n{key} = {new}\n"));
        assert_ne!(other, t);
        refused(
            "W2",
            &other,
            &file,
            &[&format!("fluid.{key} is {new} in the case and {old} in the file")],
        );
    }
    let other = t.replace("viscosity = 6e-5", "viscosity = 7e-5");
    assert_ne!(other, t);
    let mut b = sim(&other);
    let report = b.restart_from(&file, RemapMethod::Gradient, None).unwrap();
    println!("W2 {report}");
    let entry = serde_json::json!({"viscosity": {"file": 6e-5, "run": 7e-5}});
    assert_eq!(report["fluid"], entry);
    assert_eq!(steps(&mut b, 1)[0].0, "iteration 3");
    let said: Vec<Value> = b.take_runtime_warnings();
    let said: Vec<&Value> = said.iter().filter(|w| w["kind"] == "restart_gas_data").collect();
    println!("W2 {said:?}");
    assert_eq!(said.len(), 1);
    assert_eq!(said[0]["fluid"], entry);
    assert!(said[0]["message"]
        .as_str()
        .unwrap()
        .contains("fluid.viscosity is 0.00007, in the file 0.00006"));
    std::fs::remove_dir_all(&dir).unwrap();
}

/// W3.
#[test]
fn w3_the_warning_names_the_setting_that_is_the_reason() {
    let dir = tmp("reason");
    let real = "density = \"real_gas\"\nspecies = \"CO2\"\nspecific_heat = 940.0\nreference_pressure = 1e5";
    let two =
        "[multiphase]\nenabled = true\ndensity_1 = 1000.0\ndensity_2 = 1.0\nviscosity_1 = 1e-3\nviscosity_2 = 1.8e-5\n\
               [multiphase.initial]\nshape = \"half_space\"\nnormal = [0.0, 1.0, 0.0]\npoint = [0.0, 0.5, 0.0]\n";
    let energy = "[energy]\nenabled = true\n";
    let sa = "[turbulence]\nmodel = \"spalart_allmaras\"\n";
    let scalar = "[scalars.c]\ndiffusivity = 0.1\ninitial = 0.5\n";
    let statistics = "[statistics]\nenabled = true\n";
    let slip = "compressible_bc = \"slip\"\n";
    let compressible = format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 8\nny = 8\nlx = 1.0\nly = 1.0\n[solver]\nalgorithm = \"compressible\"\nend_time = 1.0\n\
         [compressible]\ngas_constant = 287.0\ngamma = 1.4\n[compressible.initial.left]\ndensity = 1.2\npressure = 1e5\n\
         [boundaries.xmin]\n{slip}[boundaries.xmax]\n{slip}[boundaries.ymin]\n{slip}[boundaries.ymax]\n{slip}"
    );
    let rows: Vec<(String, Vec<&str>)> = vec![
        (
            gas(PIMPLE, "low_mach", IDEAL),
            vec!["solver.algorithm = \"pimple\"", "fluid.density = \"ideal_gas\""],
        ),
        (gas(STEADY, "compressible", real), vec!["fluid.density = \"real_gas\""]),
        (
            cavity(IN_TIME, two).replace("velocity_value = [1.0, 0.0, 0.0]\n", ""),
            vec!["multiphase.enabled = true"],
        ),
        (compressible, vec!["solver.algorithm = \"compressible\""]),
        (
            cavity(&STEADY.replace("simplec", "coupled"), ""),
            vec!["solver.algorithm = \"coupled\""],
        ),
        (cavity(STEADY, sa), vec!["turbulence.model = \"spalart_allmaras\""]),
        (
            cavity(IN_TIME, energy),
            vec!["energy.enabled = true", "solver.algorithm = \"piso\""],
        ),
        (
            cavity(IN_TIME, scalar),
            vec!["[scalars]", "solver.algorithm = \"piso\""],
        ),
        (
            cavity(IN_TIME, statistics),
            vec!["statistics.enabled = true", "solver.algorithm = \"piso\""],
        ),
        (
            cavity(&format!("{IN_TIME}\ntime_advance = \"fractional_step\""), ""),
            vec!["solver.time_advance = \"fractional_step\""],
        ),
    ];
    for (t, words) in rows {
        let file = dir.join("r.rcfd");
        let opts = RunOptions {
            max_steps: Some(1),
            checkpoint: Some(file.clone()),
            checkpoint_every: 1,
            ..RunOptions::default()
        };
        let s = sim(&t);
        assert!(!s.supports_restart(), "{words:?}");
        let mut said = Vec::new();
        let m = Mutex::new(s);
        runctl::drive(&m, &opts, &|| false, &mut |e| {
            let text = e["message"].as_str().unwrap_or("").to_string();
            if e["event"] == "warning" && text.contains("cannot be restarted") {
                said.push(text);
            }
        });
        println!("W3 {said:?}");
        assert_eq!(said.len(), 1, "{words:?}: {said:?}");
        for w in &words {
            assert!(said[0].contains(w), "'{w}' is not in: {}", said[0]);
        }
        assert!(!said[0].contains("supported"), "{}", said[0]);
        assert!(!file.exists(), "{words:?}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}
