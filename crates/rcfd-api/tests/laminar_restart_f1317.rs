// ADR 1395: the record of this file, the primary ADR of its tests.
//! F-1317 (ADR 1395): a laminar run that is stopped, saved and continued gives the bits of the uninterrupted run, also with a body
//! force, a driver, components, catalogue boundaries or a controller. Rows B1 to B5 (bits), N1 and N2 (negative controls), O2 (an
//! old file), R1a and R1b (what the file lacks, and what is refused).

mod f1317;

use f1317::{
    bulk, cavity, closed_chemistry, closed_scalar, closed_udf, held, lacking, piso, simplec, small_rotating, FAN,
    TARGET, TOTAL,
};
use rcfd_api::case::Case;
use rcfd_api::runctl::{self, RunOptions};
use rcfd_api::sim::Simulation;
use rcfd_io::container::Container;
use rcfd_post::remap::RemapMethod;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

fn sim(t: &str) -> Simulation {
    let c = Case::parse_toml(t).unwrap_or_else(|e| panic!("{e:?}\n{t}"));
    Simulation::new(&c).unwrap_or_else(|e| panic!("{e:?}\n{t}"))
}

fn tmp(tag: &str) -> PathBuf {
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    let n = CALLS.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("rcfd_f1317_{tag}_{}_{n}", std::process::id()));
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

/// Everything a user can read of the state, as bits.
type State = Vec<(String, Vec<u64>)>;

fn state(s: &Simulation) -> State {
    let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
    let mut out = vec![
        ("flux".to_string(), bits(s.flux())),
        ("time".to_string(), bits(&[s.time()])),
    ];
    for name in ["ux", "uy", "uz", "p", "T", "k", "omega", "nut"] {
        if let Ok(v) = s.field(name) {
            assert!(v.iter().all(|x| x.is_finite()), "{name} is not finite");
            out.push((name.to_string(), bits(&v)));
        }
    }
    out
}

fn differing(a: &State, b: &State) -> Vec<String> {
    assert_eq!(a.len(), b.len());
    let pairs = a.iter().zip(b).filter(|(x, y)| x != y);
    pairs.map(|(x, _)| x.0.clone()).collect()
}

/// The warnings of a kind that `s` has not handed out yet.
fn warnings(s: &mut Simulation, kind: &str) -> Vec<Value> {
    let all = s.take_runtime_warnings();
    all.into_iter().filter(|w| w["kind"] == kind).collect()
}

/// `n` steps, a file, `n` more; a new simulation loads the file and makes the last `n`: the parts that differ.
fn bits_row(id: &str, t: &str, n: usize) -> Vec<String> {
    let dir = tmp("bits");
    let file = dir.join("r.rcfd");
    let mut a = sim(t);
    steps(&mut a, n);
    assert!(a.supports_restart(), "{id}: no restart file");
    a.save_restart(&file).unwrap_or_else(|e| panic!("{id}: {e}"));
    let saved = state(&a);
    let mut b = sim(t);
    let report = b.restart_from(&file, RemapMethod::Gradient, None).unwrap();
    assert_eq!(report["restart"], "exact", "{id}: {report}");
    assert!(report.get("missing").is_none(), "{id}: {report}");
    assert!(warnings(&mut b, "restart_state_missing").is_empty(), "{id}: a warning");
    let mut bad: Vec<String> = Vec::new();
    bad.extend(
        differing(&saved, &state(&b))
            .iter()
            .map(|f| format!("{id}: {f} after loading")),
    );
    // the file of the continued run is the file it came from: the number of the iteration and every held state
    let again = dir.join("again.rcfd");
    b.save_restart(&again).unwrap();
    if std::fs::read(&file).unwrap() != std::fs::read(&again).unwrap() {
        bad.push(format!("{id}: the file saved again after loading"));
    }
    steps(&mut a, n);
    steps(&mut b, n);
    if a.iteration() != b.iteration() {
        bad.push(format!("{id}: iteration {} and {}", a.iteration(), b.iteration()));
    }
    bad.extend(
        differing(&state(&a), &state(&b))
            .iter()
            .map(|f| format!("{id}: {f} at the end")),
    );
    println!("{id}: {} cells, {} parts differ", a.geom.n_cells(), bad.len());
    std::fs::remove_dir_all(&dir).unwrap();
    bad
}

/// B1 to B4: every state that the file holds, one small case each (B1 rotating frame, B2 bulk velocity).
#[test]
fn b1_to_b4_the_bits_of_the_uninterrupted_run() {
    let bad: Vec<String> = held().iter().flat_map(|(id, t)| bits_row(id, t, 12)).collect();
    assert!(bad.is_empty(), "{bad:#?}");
}

const SST: &str = "[turbulence]\nmodel = \"k_omega_sst\"\nk_initial = 0.01\nomega_initial = 10.0\n";

/// B5: the same additional sections in the file of a turbulent run.
#[test]
fn b5_turbulent_runs_with_a_target_mass_flow_and_a_fan() {
    let target = f1317::channel(
        "velocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\nturbulence_length = 0.05",
        f1317::P_OUT,
        "nu = 1e-3",
        &simplec(),
        &format!("{SST}{FAN}"),
    );
    let mut bad = bits_row("sst, fan", &target, 12);
    let inlet = format!("{TOTAL}\nturbulence_spec = \"values\"\nk_value = 0.01\nomega_value = 10.0");
    let t = f1317::channel(&inlet, TARGET, "nu = 1e-3", &simplec(), SST);
    bad.extend(bits_row("sst, target mass flow", &t, 12));
    assert!(bad.is_empty(), "{bad:#?}");
}

/// B4: the shipped cylinder with `corrector_control = "adaptive"` and a step so large that three correctors are in use.
fn cylinder() -> String {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../example-projects/wind-tunnel/cases/cylinder-re100.toml");
    let t = std::fs::read_to_string(path).unwrap();
    assert!(t.contains("dt = 0.0625"));
    t.replace("dt = 0.0625", "dt = 0.25")
        .replacen("[solver]\n", "[solver]\ncorrector_control = \"adaptive\"\n", 1)
}

#[test]
fn b4_the_adaptive_corrector_count() {
    let bad = bits_row("adaptive correctors", &cylinder(), 40);
    assert!(bad.is_empty(), "{bad:#?}");
}

/// Is `name` one of the sections of ADR 1395?
fn is_new(name: &str) -> bool {
    let groups = [
        "lagged.",
        "driver.",
        "pseudo.",
        "bc.",
        "frozen.",
        "lumped.",
        "correctors.",
        "mixing.",
    ];
    groups.iter().any(|g| name.starts_with(g))
}

fn copy_with(c: &Container, edit: &dyn Fn(&str) -> Option<Vec<f64>>, drop: &dyn Fn(&str) -> bool) -> Container {
    let mut d = Container::new();
    for n in c.names().into_iter().filter(|n| !drop(n)) {
        match edit(n) {
            Some(v) => d.put_f64s(n, &v),
            None => d.put(n, c.get(n).unwrap().to_vec()),
        }
    }
    d
}

/// N1 and N2 for one case: each new section with whether its removal changes the 12 steps after the file. Each is refused by its
/// name when its length is wrong, and the simulation stays as it was.
fn controls(id: &str, t: &str, before_file: usize) -> Vec<(String, bool)> {
    let dir = tmp("control");
    let [file, changed] = ["r", "changed"].map(|n| dir.join(format!("{n}.rcfd")));
    let mut a = sim(t);
    steps(&mut a, before_file);
    a.save_restart(&file).unwrap();
    steps(&mut a, 12);
    let c = Container::read_file(&file).unwrap();
    let mut out = Vec::new();
    for name in c.names().into_iter().filter(|n| is_new(n)) {
        copy_with(&c, &|_| None, &|n| n == name).write_file(&changed).unwrap();
        let mut b = sim(t);
        b.load_restart(&changed).unwrap_or_else(|e| panic!("{id} {name}: {e}"));
        let said = warnings(&mut b, "restart_state_missing");
        assert_eq!(said.len(), 1, "{id} {name}: {said:?}");
        steps(&mut b, 12);
        let n = differing(&state(&a), &state(&b)).len() + usize::from(a.iteration() != b.iteration());
        println!("N1 {id}: without {name}: {n} parts differ");
        out.push((name.to_string(), n > 0));
        let mut wrong = c.get_f64s(name).unwrap();
        wrong.push(1.0);
        copy_with(&c, &|n| (n == name).then(|| wrong.clone()), &|_| false)
            .write_file(&changed)
            .unwrap();
        let mut b = sim(t);
        let before = state(&b);
        let e = b.load_restart(&changed).expect_err(name).to_string();
        assert!(e.contains(name), "{id} {name}: {e}");
        assert!(differing(&before, &state(&b)).is_empty(), "{id} {name}: changed");
        assert!(b.take_runtime_warnings().is_empty(), "{id} {name}: a warning");
    }
    std::fs::remove_dir_all(&dir).unwrap();
    out
}

/// Every kind of section matters in at least one case: `bc.<patch>.p` and `lumped.<name>` count per case, the others per name.
#[test]
fn n1_n2_every_new_section_is_needed_and_checked() {
    let mut all: Vec<(String, bool)> = Vec::new();
    for (id, t) in held() {
        let of_case = controls(id, &t, 12).into_iter();
        all.extend(of_case.map(|(n, needed)| {
            let per_case = n.starts_with("bc.") || n.starts_with("lumped.");
            (if per_case { format!("{id}: {n}") } else { n }, needed)
        }));
    }
    all.extend(controls("adaptive correctors", &cylinder(), 40));
    // read by the next estimate only: see the test below
    all.retain(|x| x.0 != "correctors.mode");
    let needed: Vec<&String> = all.iter().filter(|x| x.1).map(|x| &x.0).collect();
    let idle: Vec<&String> = all.iter().map(|x| &x.0).filter(|n| !needed.contains(n)).collect();
    assert!(idle.is_empty(), "{idle:#?}");
    let groups = [
        "lagged.",
        "driver.",
        "pseudo.",
        "bc.",
        "frozen.",
        "lumped.",
        "correctors.",
        "mixing.",
    ];
    assert!(
        groups.iter().all(|g| needed.iter().any(|n| n.contains(g))),
        "{needed:?}"
    );
}

/// BR (ADR 1395 amendment 3): with `solver.bulk_velocity` the ratio is read where the driver is not parallel to a wall, so it is
/// in the file.
#[test]
fn br_the_wall_pressure_of_an_oblique_driver_needs_the_ratio() {
    let of = |id: &str| {
        let (_, t) = held().into_iter().find(|c| c.0 == id).unwrap();
        let all = controls(id, &t, 12);
        all.into_iter().find(|x| x.0 == "lagged.body_ratio").unwrap().1
    };
    assert!(of("bulk velocity, oblique"));
    assert!(!of("bulk velocity simplec"), "parallel to both walls: nothing to read");
}

/// N1 for `correctors.mode`: the estimate after the file starts from it. The growth monitor in the file is set, so that the
/// next step makes one.
#[test]
fn n1_the_mode_of_the_last_corrector_estimate_is_read() {
    let dir = tmp("mode");
    let [file, changed, after] = ["r", "changed", "after"].map(|n| dir.join(format!("{n}.rcfd")));
    let mut a = sim(&cylinder());
    steps(&mut a, 40);
    a.save_restart(&file).unwrap();
    let c = Container::read_file(&file).unwrap();
    let mut due = c.get_f64s("correctors.state").unwrap();
    due[5] = 1.0;
    let mode_after = |without: &str| {
        copy_with(&c, &|n| (n == "correctors.state").then(|| due.clone()), &|n| {
            n == without
        })
        .write_file(&changed)
        .unwrap();
        let mut b = sim(&cylinder());
        b.load_restart(&changed).unwrap();
        steps(&mut b, 1);
        b.save_restart(&after).unwrap();
        let d = Container::read_file(&after).unwrap();
        (
            d.get_f64s("correctors.state").unwrap()[1],
            d.get_f64s("correctors.mode").unwrap(),
        )
    };
    let (with, without) = (mode_after(""), mode_after("correctors.mode"));
    assert_eq!((with.0, without.0), (41.0, 41.0), "no new estimate");
    assert_ne!(with.1, without.1);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A run of `t` by the driver with a restart file: its warnings about the file, and the names in `meta.not_held`.
fn driven(t: &str, max_steps: usize, file: &Path) -> (Vec<Value>, Value) {
    let seen = Mutex::new(Vec::new());
    let opts = RunOptions {
        max_steps: Some(max_steps),
        checkpoint: Some(file.to_path_buf()),
        checkpoint_every: 4,
        ..RunOptions::default()
    };
    let m = Mutex::new(sim(t));
    runctl::drive(&m, &opts, &|| false, &mut |e| seen.lock().unwrap().push(e.clone()));
    let about = |e: &Value| {
        e["event"] == "warning"
            && (e["kind"] == "restart_state_not_held"
                || e["message"].as_str().is_some_and(|m| m.contains("cannot be restarted")))
    };
    let said = seen.into_inner().unwrap().into_iter().filter(about).collect();
    let names = Container::read_file(file).map_or(Value::Null, |c| {
        let meta: Value = serde_json::from_slice(c.get("meta").unwrap()).unwrap();
        meta["not_held"].clone()
    });
    (said, names)
}

/// The same run once stopped at 10 iterations and once ended by its own `max_iterations` of 10.
fn stopped_and_ended(t: &str, dir: &Path) -> Vec<(Vec<Value>, Value, bool)> {
    let own_end = t
        .replace("max_iterations = 100000", "max_iterations = 10")
        .replace("end_time = 1000.0", "end_time = 0.2");
    assert_ne!(own_end, t);
    let run = |(tag, t, n): (&str, &str, usize)| {
        let f = dir.join(format!("{tag}.rcfd"));
        let _ = std::fs::remove_file(&f);
        let (said, names) = driven(t, n, &f);
        (said, names, f.exists())
    };
    [("stopped", t, 10), ("ended", own_end.as_str(), 1000)].map(run).into()
}

/// R1a: a file that lacks the state of another equation is written, names it, and both runs say so once.
#[test]
fn r1a_a_file_that_lacks_a_state_says_so() {
    let dir = tmp("lacks");
    // the sink 1 - 2 c of a user function
    let module = dir.join("s.wasm");
    let wat = format!(
        "(module (func (export \"rcfd_abi_version\") (result i32) i32.const {})
         (func (export \"scalar_source\") (param f64 f64 f64 f64 f64) (result f64)
         (f64.sub (f64.const 1) (f64.mul (f64.const 2) (local.get 4)))))",
        rcfd_api::udf::ABI_VERSION
    );
    std::fs::write(&module, wat::parse_str(wat).unwrap()).unwrap();
    let mut cases = lacking();
    // SK4: the case does not show whether the sink sets the level
    cases.push(("open, chemistry", closed_chemistry()));
    cases.push((
        "open, udf",
        closed_udf(&module.display().to_string().replace('\\', "/")),
    ));
    for (id, t) in cases {
        let open = "keeps its level only if";
        let word = match id {
            "scalar" | "scalar, sink" | "chemistry" | "open, chemistry" | "open, udf" => "scalars or species",
            "p1 radiation" => "P1 model",
            "two-way particles" => "two-way particles",
            _ => "electric potential",
        };
        for (said, names, exists) in stopped_and_ended(&t, &dir) {
            assert!(exists, "{id}: no file");
            assert_eq!(said.len(), 1, "{id}: {said:?}");
            let message = said[0]["message"].as_str().unwrap();
            assert!(
                message.contains(word) && message.contains("starts from"),
                "{id}: {message}"
            );
            assert_eq!(message.contains(open), id.starts_with("open"), "{id}: {message}");
            assert_eq!(
                message.contains("to the same solution"),
                !id.starts_with("open"),
                "{id}: {message}"
            );
            assert_eq!(names.as_array().map(Vec::len), Some(1), "{id}: {names}");
            assert!(names[0].as_str().unwrap().contains(word), "{id}: {names}");
        }
        let mut b = sim(&t);
        let report = b
            .restart_from(&dir.join("stopped.rcfd"), RemapMethod::Gradient, None)
            .unwrap();
        assert!(report["missing"].to_string().contains(word), "{id}: {report}");
        let said = warnings(&mut b, "restart_state_missing");
        assert_eq!(said.len(), 1, "{id}: {said:?}");
        let message = said[0]["message"].as_str().unwrap();
        assert_eq!(message.contains(open), id.starts_with("open"), "{id}: {message}");
        println!("R1a {id}: {}", said[0]["message"]);
        steps(&mut b, 2);
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// SK1 (ADR 1395 amendment 4): a linear sink sets the level of a scalar without a fixed value, so a run that starts the scalar anew
/// reaches the solution of the uninterrupted one.
#[test]
fn sk1_a_linear_sink_sets_the_level_of_a_scalar() {
    let dir = tmp("sink");
    let file = dir.join("r.rcfd");
    // the end is where the residuals of velocity, pressure and scalar are below 1e-10
    let t = closed_scalar(2.0).replace("1e-14", "1e-10");
    let to_the_end = |s: &mut Simulation| {
        for _ in 0..20000 {
            steps(s, 1);
            if s.is_converged() {
                return;
            }
        }
        panic!("no convergence");
    };
    let mut whole = sim(&t);
    steps(&mut whole, 40);
    whole.save_restart(&file).unwrap();
    let mut b = sim(&t);
    b.load_restart(&file).unwrap();
    assert!(
        b.field("c").unwrap().iter().all(|v| *v == 0.5),
        "the scalar starts anew"
    );
    to_the_end(&mut whole);
    to_the_end(&mut b);
    for name in ["ux", "uy", "p", "c"] {
        let (x, y) = (whole.field(name).unwrap(), b.field(name).unwrap());
        let largest = x.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
        let most = x.iter().zip(&y).map(|(p, q)| (p - q).abs()).fold(0.0, f64::max) / largest;
        println!("SK1 {name}: {most:e}");
        assert!(most <= 1e-8, "{name}: {most:e}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

const PISTON: &str = "[mesh]\ngenerator = \"box_2d\"\nnx = 20\nny = 2\nlx = 1.0\nly = 0.2\n[physics]\nnu = 0.01\n[boundaries.xmin]\nvelocity = \"fixed\"\n[boundaries.xmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n[boundaries.ymin]\nvelocity = \"zero_gradient\"\n[boundaries.ymax]\nvelocity = \"zero_gradient\"\n[solver]\nalgorithm = \"piso\"\nconvection = \"central\"\ndt = 0.02\nend_time = 1000.0\n[dynamic_mesh]\nenabled = true\nmoving_patches = [\"xmin\"]\ndeformation = \"smoothing\"\ndisplacement_expression_x = \"1 [m/s^2] * t^2\"\nfixed_patches = [\"xmax\"]\n";

/// R1b: a run whose continuation would take another course writes no file and gives the reason once.
#[test]
fn r1b_a_run_that_cannot_be_continued_gives_the_reason() {
    let dir = tmp("refused");
    for (id, t, word) in [
        (
            "scalar, closed",
            cavity(&simplec(), "[scalars.c]\ndiffusivity = 0.1\ninitial = 0.5\n"),
            "fixed value",
        ),
        (
            "scalar, sink of 0",
            closed_scalar(0.0).replace("\nvalue = 1.0", "\nvalue = 0.0"),
            "linear sink",
        ),
        ("dynamic mesh", PISTON.to_string(), "dynamic mesh"),
    ] {
        for (said, _, exists) in stopped_and_ended(&t, &dir) {
            assert!(!exists, "{id}: a file");
            assert_eq!(said.len(), 1, "{id}: {said:?}");
            assert!(said[0]["message"].as_str().unwrap().contains(word), "{id}: {said:?}");
        }
        let s = sim(&t);
        assert!(!s.supports_restart() && !s.supports_checkpoint(), "{id}");
        let f = dir.join("direct.rcfd");
        assert!(s.save_restart(&f).unwrap_err().to_string().contains(word), "{id}");
        assert!(s.save_checkpoint(&f).is_err() && !f.exists(), "{id}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// O2: a file of the program before F-1317 (d73ce1749, 12 iterations) is continued, and one warning names what it lacks. A new
/// file, and a file of a run that needs none of the new sections, bring no warning.
#[test]
fn o2_an_old_file_is_continued_and_named() {
    let old = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/f1317/old_rotating.rcfd");
    assert!(!Container::read_file(&old).unwrap().names().iter().any(|n| is_new(n)));
    let mut s = sim(&small_rotating());
    let report = s.restart_from(&old, RemapMethod::Gradient, None).unwrap();
    assert_eq!(
        report["missing"],
        json!(["the wall pressure terms of the last iteration"])
    );
    let said = warnings(&mut s, "restart_state_missing");
    assert_eq!(said.len(), 1, "{said:?}");
    println!("O2: {}", said[0]["message"]);
    steps(&mut s, 12);
    assert_eq!(s.iteration(), 24);
    let dir = tmp("plain");
    for t in [cavity(&simplec(), ""), cavity(&piso(""), "")] {
        let mut a = sim(&t);
        steps(&mut a, 3);
        a.save_restart(&dir.join("r.rcfd")).unwrap();
        assert!(!Container::read_file(dir.join("r.rcfd"))
            .unwrap()
            .names()
            .iter()
            .any(|n| is_new(n)));
        let mut b = sim(&t);
        b.load_restart(&dir.join("r.rcfd")).unwrap();
        assert!(b.take_runtime_warnings().is_empty());
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The driver's own words: the bulk velocity of the acceptance through `runctl::drive`, stopped and continued.
#[test]
fn b2_through_the_driver() {
    let dir = tmp("driver");
    let (file, t) = (dir.join("r.rcfd"), bulk(&simplec()));
    let (said, names) = driven(&t, 12, &file);
    assert!(said.is_empty() && names.is_null(), "{said:?} {names}");
    let (mut whole, mut b) = (sim(&t), sim(&t));
    steps(&mut whole, 24);
    b.load_restart(&file).unwrap();
    steps(&mut b, 12);
    assert_eq!(differing(&state(&whole), &state(&b)), Vec::<String>::new());
    std::fs::remove_dir_all(&dir).unwrap();
}
