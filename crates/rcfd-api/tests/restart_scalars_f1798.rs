//! F-1798 (ADR 1854): `restart.hold_scalars`. A steady run with scalars that is stopped and continued gives the bits of one that was
//! not (B), a scalar joins a settled flow (J1), other ways of starting from a file (T), what is refused (N1, R1), the default (A1).

mod f1317;

use f1317::{cavity, channel, chemistry, closed_chemistry, closed_scalar, simplec, NU, P_OUT, V_IN};
use rcfd_api::case::Case;
use rcfd_api::runctl::{self, RunOptions};
use rcfd_api::sim::Simulation;
use rcfd_io::container::Container;
use rcfd_post::remap::RemapMethod;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

const HOLD: &str = "[restart]\nhold_scalars = true\n";
const INLET: &str = "velocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\nturbulence_length = 0.05";
const SST: &str = "[turbulence]\nmodel = \"k_omega_sst\"\nk_initial = 0.01\nomega_initial = 10.0\n";
const KE: &str = "[turbulence]\nmodel = \"k_epsilon\"\nk_initial = 0.01\nepsilon_initial = 0.01\n";
/// One scalar of each kind, and a species.
const ALL: &str = "[scalars.dye]\ndiffusivity = 1e-3\ninitial = 0.2\n\
                   [scalars.dye.boundaries.inlet]\ntype = \"fixed\"\nvalue = 1.0\n\
                   [scalars.smoke]\nschmidt = 0.7\nsource = 0.3\n\
                   [scalars.smoke.boundaries.inlet]\ntype = \"fixed\"\nvalue = 0.0\n\
                   [scalars.sum]\nequation = \"algebraic\"\nexpression = \"2 * dye + x / 1 [m]\"\n\
                   [species.a]\ndiffusivity = 1e-3\ninitial = 0.25\n\
                   [species.a.boundaries.inlet]\ntype = \"fixed\"\nvalue = 0.75\n\
                   [species.b]\nremainder = true\ninitial = 0.75\n";
const DYE: &str = "[scalars.dye]\ndiffusivity = 0.1\ninitial = 0.5\n\
                   [scalars.dye.boundaries.inlet]\ntype = \"fixed\"\nvalue = 1.0\n\
                   [scalars.dye.boundaries.walls]\ntype = \"fixed\"\nvalue = 0.0\n";
const FIELDS: [&str; 15] = [
    "ux", "uy", "p", "T", "k", "epsilon", "omega", "nut", "dye", "smoke", "sum", "a", "b", "A", "c",
];

struct Dir(PathBuf);

impl Dir {
    fn new(tag: &str) -> Dir {
        let path = std::env::temp_dir().join(format!("rcfd_f1798_{}_{tag}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        Dir(path)
    }

    fn file(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        if let Err(e) = std::fs::remove_dir_all(&self.0) {
            eprintln!("{}: {e}", self.0.display());
        }
    }
}

fn parse(text: &str) -> Case {
    Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:#?}\n{text}"))
}

fn sim(text: &str) -> Simulation {
    Simulation::new(&parse(text)).unwrap_or_else(|e| panic!("{e:#?}\n{text}"))
}

fn steps(s: &mut Simulation, n: usize) {
    for _ in 0..n {
        s.step();
        assert!(s.failure().is_none(), "{:?}", s.failure());
    }
}

fn bits(v: &[f64]) -> Vec<u64> {
    v.iter().map(|x| x.to_bits()).collect()
}

/// The flux and every field of [`FIELDS`] that the run has.
fn state(s: &Simulation) -> Vec<(&'static str, Vec<u64>)> {
    let mut out = vec![("flux", bits(s.flux()))];
    out.extend(FIELDS.iter().filter_map(|n| Some((*n, bits(&s.field(n).ok()?)))));
    out
}

/// What differs between two runs of the same case.
fn differing(a: &Simulation, b: &Simulation) -> Vec<&'static str> {
    let (a, b) = (state(a), state(b));
    assert_eq!(a.len(), b.len());
    let pairs = a.iter().zip(&b).filter(|(x, y)| x != y);
    pairs.map(|(x, _)| x.0).collect()
}

fn warnings(s: &mut Simulation) -> Vec<Value> {
    let all = s.take_runtime_warnings().into_iter();
    all.filter(|w| w["kind"] == "restart_state_missing").collect()
}

/// `n` iterations, a file, `n` more; a new simulation continues from the file. The names of what differs at the end.
fn continued(row: &str, text: &str, carried: &[&str], n: usize) -> Vec<String> {
    let dir = Dir::new(&row.replace([' ', ','], "_"));
    let file = dir.file("r.rcfd");
    let text = format!("{text}{HOLD}");
    let mut whole = sim(&text);
    steps(&mut whole, n);
    assert!(whole.supports_restart(), "{row}: no restart file");
    assert!(whole.restart_not_held_warning().is_none(), "{row}");
    whole.save_restart(&file).unwrap();
    let mut second = sim(&text);
    // the row means nothing if the start is the state of the file
    for name in carried {
        assert_ne!(whole.field(name).unwrap(), second.field(name).unwrap(), "{row}: {name}");
    }
    let said = second.restart_from(&file, RemapMethod::Gradient, None).unwrap();
    assert_eq!(said["restart"], "exact", "{row}: {said}");
    assert!(said.get("missing").is_none(), "{row}: {said}");
    assert!(warnings(&mut second).is_empty(), "{row}");
    let mut bad: Vec<String> = Vec::new();
    bad.extend(differing(&whole, &second).iter().map(|d| format!("{row}, loaded: {d}")));
    steps(&mut whole, n);
    steps(&mut second, n);
    bad.extend(
        differing(&whole, &second)
            .iter()
            .map(|d| format!("{row}, continued: {d}")),
    );
    println!("{row}: {} parts compared, {} differ", state(&whole).len(), bad.len());
    bad
}

#[test]
fn b1_b2_turbulent_runs_continue_with_their_scalars() {
    let all = ["dye", "smoke", "a"];
    let mut bad = Vec::new();
    for (row, model) in [("B1 sst", SST), ("B1 k-epsilon", KE)] {
        let text = channel(INLET, P_OUT, "nu = 1e-3", &simplec(), &format!("{model}{ALL}"));
        bad.extend(continued(row, &text, &all, 12));
    }
    let heat = "[energy]\nenabled = true\nbuoyancy = false\nrelax = 1.0\n[initial]\ntemperature = 300.0\n";
    let text = channel(
        &format!("{INLET}\ntemperature = \"fixed\"\ntemperature_value = 300.0"),
        P_OUT,
        "nu = 1e-3\ncp = 1.0\nconductivity = 1e-3",
        &simplec(),
        &format!("{SST}{heat}{ALL}"),
    )
    .replace(
        "[boundaries.walls]\n",
        "[boundaries.walls]\ntemperature = \"fixed\"\ntemperature_value = 310.0\n",
    );
    bad.extend(continued(
        "B2 sst with temperature",
        &text,
        &["T", "dye", "smoke", "a"],
        12,
    ));
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn b3_laminar_runs_continue_with_their_scalars() {
    let (mech, thermo) = rcfd_reactor::toy::isomer_texts(5.0, 0.0, 0.0, false);
    // only the start sets the level: no sink and no fixed value, and a start that is not uniform
    let start = "[scalars.c]\ndiffusivity = 0.01\ninitial_expression = \"0.3 + x / 1 [m]\"\n";
    let mut bad = Vec::new();
    for (row, text, carried) in [
        ("B3 fixed values", channel(V_IN, P_OUT, NU, &simplec(), DYE), "dye"),
        ("B3 linear sink", closed_scalar(2.0), "c"),
        ("B3 only the start", cavity(&simplec(), start), "c"),
        ("B3 chemistry", chemistry(&mech, &thermo, 0.0, 0.1, ""), "A"),
        ("B3 closed chemistry", closed_chemistry(), "A"),
    ] {
        bad.extend(continued(row, &text, &[carried], 12));
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn j1_a_scalar_joins_a_settled_flow() {
    let dir = Dir::new("J1");
    let file = dir.file("flow.rcfd");
    let to_the_end = |s: &mut Simulation| {
        for _ in 0..20000 {
            steps(s, 1);
            if s.is_converged() {
                return;
            }
        }
        panic!("no convergence");
    };
    let solver = simplec().replace("1e-14", "1e-10");
    let mut flow = sim(&channel(V_IN, P_OUT, NU, &solver, ""));
    to_the_end(&mut flow);
    flow.save_restart(&file).unwrap();
    let text = channel(V_IN, P_OUT, NU, &solver, &format!("{DYE}{HOLD}"));
    let mut whole = sim(&text);
    to_the_end(&mut whole);
    let mut later = sim(&text);
    let said = later.restart_from(&file, RemapMethod::Gradient, None).unwrap();
    assert!(said["missing"].to_string().contains("scalars"), "{said}");
    let warned = warnings(&mut later);
    assert_eq!(warned.len(), 1, "{warned:?}");
    assert!(later.field("dye").unwrap().iter().all(|v| *v == 0.5));
    to_the_end(&mut later);
    let (a, b) = (whole.field("dye").unwrap(), later.field("dye").unwrap());
    let size = a.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
    let off = a.iter().zip(&b).map(|(x, y)| (x - y).abs()).fold(0.0, f64::max) / size;
    println!("J1 off by {off:.2e}, limit 1e-8");
    assert!(off <= 1e-8, "{off:e}");
}

/// A file of a laminar channel after 12 iterations, with its simulation.
fn written(file: &Path, extra: &str) -> Simulation {
    let mut s = sim(&channel(V_IN, P_OUT, NU, &simplec(), &format!("{extra}{HOLD}")));
    steps(&mut s, 12);
    s.save_restart(file).unwrap();
    s
}

#[test]
fn t1_t2_other_ways_from_a_steady_file() {
    let dir = Dir::new("T");
    let file = dir.file("steady.rcfd");
    let steady = written(&file, DYE);
    let mut in_time = sim(&channel(V_IN, P_OUT, NU, &f1317::piso(""), &format!("{DYE}{HOLD}")));
    let said = in_time.restart_from(&file, RemapMethod::Gradient, None).unwrap();
    assert_eq!(said["restart"], "initialised", "{said}");
    assert!(said.get("missing").is_none(), "{said}");
    assert_eq!(
        bits(&steady.field("dye").unwrap()),
        bits(&in_time.field("dye").unwrap()),
        "T1"
    );
    steps(&mut in_time, 2);

    let even = "[scalars.even]\ndiffusivity = 0.1\ninitial = 0.7\n\
                [scalars.even.boundaries.inlet]\ntype = \"fixed\"\nvalue = 0.7\n";
    let two = format!("{DYE}{even}");
    let other = dir.file("two.rcfd");
    written(&other, &two);
    // the mass error of the unsettled flow must not act on the uniform one before it is written
    let uniform = Container::read_file(&other).unwrap();
    let mut flat = Container::new();
    for n in uniform.names() {
        match n {
            "scalar.even" => flat.put_f64s(n, &vec![0.7; uniform.get_f64s(n).unwrap().len()]),
            _ => flat.put(n, uniform.get(n).unwrap().to_vec()),
        }
    }
    flat.write_file(&other).unwrap();
    let fine =
        channel(V_IN, P_OUT, NU, &simplec(), &format!("{two}{HOLD}")).replace("nx = 20\nny = 8", "nx = 40\nny = 16");
    let mut fine = sim(&fine);
    let said = fine.restart_from(&other, RemapMethod::Gradient, None).unwrap();
    assert_eq!(said["restart"], "transferred", "{said}");
    assert!(said.get("missing").is_none(), "{said}");
    let range = |v: &[f64]| {
        let low = v.iter().copied().fold(f64::INFINITY, f64::min);
        (low, v.iter().copied().fold(f64::NEG_INFINITY, f64::max))
    };
    let (low, high) = range(&fine.field("dye").unwrap());
    let (a, b) = range(&fine.field("even").unwrap());
    println!("T2 dye {low} to {high}, in 0 to 1; even {a} to {b}");
    assert!(low >= -1e-12 && high <= 1.0 + 1e-12 && high - low > 0.1);
    assert!((a - 0.7).abs() <= 1e-12 && (b - 0.7).abs() <= 1e-12);
}

#[test]
fn n1_a_damaged_file_changes_nothing() {
    let dir = Dir::new("N1");
    let (file, cut) = (dir.file("r.rcfd"), dir.file("cut.rcfd"));
    written(&file, DYE);
    let c = Container::read_file(&file).unwrap();
    let mut short = Container::new();
    for n in c.names() {
        match n {
            "scalar.dye" => short.put_f64s(n, &c.get_f64s(n).unwrap()[1..]),
            _ => short.put(n, c.get(n).unwrap().to_vec()),
        }
    }
    short.write_file(&cut).unwrap();
    for solver in [simplec(), f1317::piso("")] {
        let text = channel(V_IN, P_OUT, NU, &solver, &format!("{DYE}{HOLD}"));
        let (fresh, mut s) = (sim(&text), sim(&text));
        let e = s
            .restart_from(&cut, RemapMethod::Gradient, None)
            .unwrap_err()
            .to_string();
        println!("N1 {e}");
        assert!(e.contains("scalar.dye"), "{e}");
        assert_eq!(differing(&fresh, &s), Vec::<&str>::new());
    }
}

#[test]
fn r1_what_still_writes_no_file() {
    let dir = Dir::new("R1");
    let (mech, thermo) = rcfd_reactor::toy::isomer_texts(5.0, 0.0, 0.0, false);
    let burning = chemistry(&mech, &thermo, 0.0, 0.1, SST).replace(V_IN, INLET);
    let sst = |more: &str| channel(INLET, P_OUT, "nu = 1e-3", &simplec(), &format!("{SST}{DYE}{more}"));
    for (what, text, says) in [
        ("turbulent, without the key", sst(""), "restart.hold_scalars"),
        ("turbulent with chemistry", format!("{burning}{HOLD}"), "chemistry"),
        (
            "in time, turbulent",
            channel(
                INLET,
                P_OUT,
                "nu = 1e-3",
                &f1317::piso(""),
                &format!("{SST}{DYE}{HOLD}"),
            ),
            "scalars",
        ),
        (
            "in time, laminar",
            channel(V_IN, P_OUT, NU, &f1317::piso(""), &format!("{DYE}{HOLD}")),
            "scalars",
        ),
    ] {
        let s = sim(&text);
        assert!(!s.supports_restart(), "{what}");
        let e = s.save_restart(&dir.file("none")).unwrap_err().to_string();
        println!("R1 {what}: {e}");
        assert!(e.contains(says), "{what}: {e}");
        assert!(!dir.file("none").exists(), "{what}");
    }
}

#[test]
fn r2_the_messages_name_the_key() {
    let dir = Dir::new("R2");
    let key = "restart.hold_scalars";
    let file = dir.file("r.rcfd");
    let text = channel(V_IN, P_OUT, NU, &simplec(), DYE);
    let mut s = sim(&text);
    steps(&mut s, 3);
    assert!(s.restart_not_held_warning().unwrap().to_string().contains(key));
    s.save_restart(&file).unwrap();
    for solver in [simplec(), f1317::piso("")] {
        let mut b = sim(&channel(V_IN, P_OUT, NU, &solver, DYE));
        b.restart_from(&file, RemapMethod::Gradient, None).unwrap();
        let said = warnings(&mut b);
        println!("R2 {said:?}");
        assert!(said.len() == 1 && said[0].to_string().contains(key), "{said:?}");
    }
    let closed = cavity(&simplec(), "[scalars.c]\ndiffusivity = 0.1\ninitial = 0.5\n");
    let turbulent = channel(INLET, P_OUT, "nu = 1e-3", &simplec(), &format!("{SST}{DYE}"));
    for text in [closed, turbulent] {
        let seen = Mutex::new(Vec::new());
        let none = dir.file("none.rcfd");
        let opts = RunOptions {
            max_steps: Some(3),
            checkpoint: Some(none.clone()),
            ..RunOptions::default()
        };
        let run = Mutex::new(sim(&text));
        runctl::drive(&run, &opts, &|| false, &mut |e| {
            seen.lock().unwrap().push(e.to_string())
        });
        let seen = seen.into_inner().unwrap();
        let about: Vec<_> = seen.iter().filter(|e| e.contains("cannot be restarted")).collect();
        println!("R2 {about:?}");
        assert!(about.len() == 1 && about[0].contains(key), "{about:?}");
        assert!(!none.exists());
    }
}

#[test]
fn a1_the_default_is_the_old_file() {
    let dir = Dir::new("A1");
    let text = channel(V_IN, P_OUT, NU, &simplec(), DYE);
    let texts = [text.clone(), format!("{text}[restart]\nhold_scalars = false\n")];
    let cases = [0, 1].map(|i| parse(&texts[i]));
    assert_eq!(cases[0].tree.content_hash(), cases[1].tree.content_hash());
    assert_eq!(cases[0].to_toml(), cases[1].to_toml());
    let files = [0, 1].map(|i| {
        let file = dir.file(["a.rcfd", "b.rcfd"][i]);
        let mut s = sim(&texts[i]);
        steps(&mut s, 5);
        s.save_restart(&file).unwrap();
        std::fs::read(&file).unwrap()
    });
    assert!(files[0] == files[1], "the files differ");
    let held = Container::read_file(&dir.file("a.rcfd")).unwrap();
    assert!(held.names().iter().all(|n| !n.starts_with("scalar")));
}
