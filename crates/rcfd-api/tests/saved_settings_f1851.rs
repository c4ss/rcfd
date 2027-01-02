// ADR 1907: the record of this file, the primary ADR of its tests.
//! F-1851 (ADR 1907): a run that goes on from a restart file names the settings that changed since the file was written (SV340).
//! Each test is a row of the ADR.

mod f1317;
mod f1353;

use f1317::{buoyant, cavity, piso, simplec, PIMPLE};
use rcfd_api::case::Case;
use rcfd_api::restart::FREE_SETTINGS;
use rcfd_api::service::{Service, ServiceConfig};
use rcfd_api::sim::Simulation;
use rcfd_io::container::Container;
use rcfd_post::remap::RemapMethod;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

/// A folder of its own, removed at the end.
struct Dir(PathBuf);

impl Dir {
    fn new() -> Dir {
        static CALLS: AtomicUsize = AtomicUsize::new(0);
        let n = CALLS.fetch_add(1, Ordering::Relaxed);
        let d = std::env::temp_dir().join(format!("rcfd_f1851_{}_{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        Dir(d)
    }
    fn file(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn case(t: &str) -> Case {
    Case::parse_toml(t).unwrap_or_else(|e| panic!("{e:?}\n{t}"))
}

fn sst(solver: &str) -> String {
    let model = "[turbulence]\nmodel = \"k_omega_sst\"\nk_initial = 0.01\nomega_initial = 10.0\n";
    let wall = "velocity_value = [1.0, 0.0, 0.0]";
    cavity(solver, model).replace(wall, &format!("{wall}\nturbulence_length = 0.07"))
}

/// The five runs of S1 and C1, each with a key of its schemes, another value, and the words of both.
fn five() -> Vec<(&'static str, String, &'static str, Value, [&'static str; 2])> {
    vec![
        (
            "steady",
            cavity(&simplec(), ""),
            "solver.convection",
            json!("linear_upwind"),
            ["\"upwind\"", "\"linear_upwind\""],
        ),
        (
            "sst",
            sst(&simplec()),
            "turbulence.convection",
            json!("linear_upwind"),
            ["\"upwind\"", "\"linear_upwind\""],
        ),
        (
            "energy",
            buoyant(&simplec()),
            "solver.alpha_u",
            json!(0.8),
            ["0.9", "0.8"],
        ),
        (
            "piso",
            cavity(&piso(""), ""),
            "solver.time_scheme",
            json!("euler"),
            ["\"bdf2\"", "\"euler\""],
        ),
        ("pimple", cavity(PIMPLE, ""), "solver.n_outer", json!(3), ["2", "3"]),
    ]
}

fn sim(c: &Case) -> Simulation {
    Simulation::new(c).unwrap_or_else(|e| panic!("{e:?}"))
}

fn steps(s: &mut Simulation, n: usize) {
    for _ in 0..n {
        s.step();
        assert!(s.failure().is_none(), "{:?}", s.failure());
    }
}

/// The file of `c` after `n` steps.
fn saved(c: &Case, n: usize, file: &Path) {
    let mut s = sim(c);
    steps(&mut s, n);
    s.save_restart(file).unwrap();
}

fn go_on(c: &Case, file: &Path) -> Simulation {
    let mut s = sim(c);
    s.load_restart(file).unwrap();
    s
}

/// The words of SV340.
fn said(s: &Simulation) -> Option<String> {
    let d = s.changed_settings()?;
    assert_eq!((d.id.as_str(), d.severity.name()), ("SV340", "warning"));
    let all = rcfd_api::rules::dynamic_setup_diagnostics(s);
    assert_eq!(all.iter().filter(|x| x.id == "SV340").count(), 1);
    Some(d.message)
}

/// The keys that the words name.
fn keys(words: &str) -> Vec<String> {
    let (_, list) = words
        .split_once("other settings: ")
        .unwrap_or_else(|| panic!("{words}"));
    list.split("; ")
        .map(|x| x.split(": then ").next().unwrap().to_string())
        .collect()
}

fn with(c: &Case, changes: &[(&str, Value)]) -> Case {
    let mut c = c.clone();
    for (key, v) in changes {
        c.set(key, v.clone()).unwrap_or_else(|e| panic!("{key}: {e}"));
    }
    c
}

/// Everything of the state that a user can read, as bits.
fn bits(s: &Simulation) -> Vec<(String, Vec<u64>)> {
    let of = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
    let mut out = vec![("flux".to_string(), of(s.flux())), ("time".into(), of(&[s.time()]))];
    for name in ["ux", "uy", "uz", "p", "T", "k", "omega", "nut"] {
        if let Ok(v) = s.field(name) {
            out.push((name.into(), of(&v)));
        }
    }
    out
}

fn meta(file: &Path) -> Value {
    serde_json::from_slice(Container::read_file(file).unwrap().get("meta").unwrap()).unwrap()
}

/// A copy of `file` with another `meta`.
fn with_meta(file: &Path, to: &Path, edit: impl Fn(&mut Value)) {
    let (c, mut m) = (Container::read_file(file).unwrap(), meta(file));
    edit(&mut m);
    let mut d = Container::new();
    for n in c.names() {
        match n {
            "meta" => d.put(n, m.to_string().into_bytes()),
            _ => d.put(n, c.get(n).unwrap().to_vec()),
        }
    }
    d.write_file(to).unwrap();
}

#[test]
fn s1_the_same_case_says_nothing() {
    let d = Dir::new();
    for (id, t, ..) in five() {
        let (c, f) = (case(&t), d.file(id));
        saved(&c, 3, &f);
        println!(
            "S1 {id}: the settings have {} bytes",
            meta(&f)["settings"].to_string().len()
        );
        assert_eq!(said(&go_on(&c, &f)), None, "{id}");
    }
}

#[test]
fn c1_one_changed_key_is_named_with_both_values() {
    let d = Dir::new();
    for (id, t, key, value, [then, now]) in five() {
        let (c, f) = (case(&t), d.file(id));
        saved(&c, 3, &f);
        let words = said(&go_on(&with(&c, &[(key, value)]), &f)).unwrap_or_else(|| panic!("C1 {id}: nothing said"));
        println!("C1 {id}: {words}");
        assert_eq!(keys(&words), [key], "{id}: {words}");
        assert!(
            words.ends_with(&format!("{key}: then {then}, now {now}")),
            "{id}: {words}"
        );
    }
}

#[test]
fn c2_every_changed_key_is_named() {
    let d = Dir::new();
    let (c, f) = (case(&cavity(&simplec(), "")), d.file("r"));
    saved(&c, 3, &f);
    let other = with(
        &c,
        &[
            ("solver.convection", json!("central")),
            ("physics.nu", json!(0.02)),
            ("boundaries.ymax.velocity_value", json!([2.0, 0.0, 0.0])),
            ("boundaries.ymin.velocity_value", json!([0.5, 0.0, 0.0])),
            ("registers.corner.box_max", json!([0.1, 0.1, 1.0])),
        ],
    );
    let words = said(&go_on(&other, &f)).unwrap();
    println!("C2: {words}");
    let mut named = keys(&words);
    named.sort();
    let all = [
        "boundaries.ymax.velocity_value",
        "boundaries.ymin.velocity_value",
        "physics.nu",
        "registers.corner",
        "solver.convection",
    ];
    assert_eq!(named, all, "{words}");
    assert!(
        words.contains("velocity_value: then [1.0,0.0,0.0], now [2.0,0.0,0.0]"),
        "{words}"
    );
    assert!(words.contains("registers.corner: then not there, now there"), "{words}");
    // the exact start of restart.from has the same list in its report, and no warning
    let mut s = sim(&other);
    let r = s.restart_from(&f, RemapMethod::Gradient, None).unwrap();
    assert_eq!(r["settings"].as_array().map(Vec::len), Some(all.len()), "{r}");
    assert_eq!(said(&s), None);
}

/// Settings that are changed together, since a table is no case without its other keys.
type Group = Vec<(&'static str, Value)>;

/// Another value of every free setting, for a steady run and for one in time.
fn free_changes() -> [Vec<Group>; 2] {
    let both = || {
        vec![
            vec![("solver.min_iterations", json!(5))],
            vec![("solver.stop_when", json!("all"))],
            vec![
                ("reports.drag.type", json!("force")),
                ("reports.drag.patch", json!("ymax")),
            ],
            vec![("convergence.still.monitor", json!("res_u"))],
            vec![("postprocessing.derived", json!(["vorticity"]))],
            vec![("decomposition.method", json!("bisection"))],
            vec![
                ("output.directory", json!("elsewhere")),
                ("output.write_interval", json!(7)),
            ],
        ]
    };
    let (mut steady, mut in_time) = (both(), both());
    steady.extend([
        vec![("solver.max_iterations", json!(90000))],
        vec![("solver.tolerance_u", json!(1e-13))],
        vec![("solver.tolerance_p", json!(1e-13))],
        vec![("solver.steady_divergence_guard", json!("residual_growth"))],
        vec![
            ("iteration_means.from", json!(50000)),
            ("iteration_means.fields", json!(["p"])),
        ],
    ]);
    in_time.extend([
        vec![("solver.end_time", json!(900.0))],
        vec![("solver.divergence_courant_limit", json!(500.0))],
        vec![("solver.pressure_lag_check", json!("off"))],
    ]);
    [steady, in_time]
}

/// F1 and R1: no free setting is named, and none changes a bit of the next iterations or steps, neither alone nor with the others.
#[test]
fn f1_r1_a_free_setting_is_not_named_and_changes_no_bit() {
    let d = Dir::new();
    let one_corrector = PIMPLE.replace("n_outer = 2", "n_outer = 2\nn_correctors = 1");
    let runs = [("sst", sst(&simplec())), ("pimple", cavity(&one_corrector, ""))];
    let mut measured = Vec::new();
    for ((id, t), changes) in runs.iter().zip(free_changes()) {
        let (c, f) = (case(t), d.file(id));
        saved(&c, 3, &f);
        let after = |c: &Case, what: &str| {
            let mut s = go_on(c, &f);
            assert_eq!(said(&s), None, "F1 {id} {what}");
            steps(&mut s, 3);
            bits(&s)
        };
        let same = after(&c, "the same");
        for group in &changes {
            let other = with(&c, group);
            assert_ne!(other.tree.to_json(), c.tree.to_json(), "{group:?} is no change");
            assert!(
                after(&other, group[0].0) == same,
                "R1 {id}: {group:?} changes the state"
            );
            measured.extend(group.iter().map(|x| x.0));
        }
        assert!(
            after(&with(&c, &changes.concat()), "all") == same,
            "R1 {id}: all together change the state"
        );
    }
    let no_solver_reads = ["mesh.file", "title", "restart", "chain", "study"];
    for free in FREE_SETTINGS.iter().filter(|f| !no_solver_reads.contains(f)) {
        let under = |m: &&str| m.strip_prefix(free).is_some_and(|r| r.is_empty() || r.starts_with('.'));
        assert!(
            measured.iter().any(|m| under(&m)),
            "R1: {free} is free and not measured"
        );
    }
    println!("R1: {} settings measured", measured.len());
}

/// R2: a time on which a step lands is below the free `output`, changes the state and is named.
#[test]
fn r2_a_landing_time_is_named() {
    let d = Dir::new();
    let c = case(&cavity(&format!("{PIMPLE}max_courant = 0.5\n"), ""));
    let f = d.file("r");
    saved(&c, 3, &f);
    let key = "output.write_time_interval";
    let mut other = go_on(&with(&c, &[(key, json!(0.015))]), &f);
    assert_eq!(keys(&said(&other).unwrap()), [key]);
    let mut same = go_on(&c, &f);
    steps(&mut other, 3);
    steps(&mut same, 3);
    assert!(bits(&other) != bits(&same), "R2: the landing changed nothing");
}

#[test]
fn o1_a_file_of_an_older_program_says_that_it_does_not_tell() {
    let mut files = vec![(
        f1317::small_rotating(),
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/f1317/old_rotating.rcfd"),
    )];
    for (name, t) in f1353::all() {
        files.extend(f1353::SYSTEMS.iter().map(|s| (t.clone(), f1353::file(name, s))));
    }
    for (t, file) in files {
        let words = said(&go_on(&case(&t), &file)).unwrap_or_else(|| panic!("O1 {}: nothing said", file.display()));
        assert!(
            words.contains("the file does not say with which settings it was written"),
            "{words}"
        );
    }
}

/// O2: files of programs with more keys and with fewer.
#[test]
fn o2_keys_that_one_program_does_not_know() {
    let d = Dir::new();
    let (c, f, g) = (case(&cavity(&simplec(), "")), d.file("r"), d.file("other"));
    saved(&c, 3, &f);
    with_meta(&f, &g, |m| {
        let solver = m["settings"]["solver"].as_object_mut().unwrap();
        solver.insert("key_of_another_version".into(), json!(7));
        // one that the case leaves at its default, and one that it gives
        assert!(solver.remove("alpha_u").is_some() && solver.remove("convection").is_some());
        m["settings"]["section_of_another_version"] = json!({"on": true});
    });
    let words = said(&go_on(&c, &g)).unwrap();
    println!("O2: {words}");
    let mut named = keys(&words);
    named.sort();
    assert_eq!(
        named,
        [
            "section_of_another_version",
            "solver.convection",
            "solver.key_of_another_version"
        ]
    );
    assert!(
        words.contains("solver.key_of_another_version: then 7, now not known here"),
        "{words}"
    );
    assert!(
        words.contains("solver.convection: then not in the file, now \"upwind\""),
        "{words}"
    );
}

/// O3: what is free is not in the file.
#[test]
fn o3_equal_cases_give_equal_entries() {
    let d = Dir::new();
    let (c, f, g) = (case(&cavity(&simplec(), "")), d.file("r"), d.file("other"));
    saved(&c, 1, &f);
    let other = [
        ("output.directory", json!("elsewhere")),
        ("solver.max_iterations", json!(7)),
        ("restart.from", json!("some/file.rcfd")),
    ];
    saved(&with(&c, &other), 1, &g);
    assert!(meta(&f)["settings"]["solver"]["convection"] == "upwind");
    assert!(
        std::fs::read(&f).unwrap() == std::fs::read(&g).unwrap(),
        "O3: the files differ"
    );
}

/// B1: the words do not touch the run.
#[test]
fn b1_the_same_bits_with_and_without_the_words() {
    let d = Dir::new();
    for (id, t, key, value, _) in five() {
        let (c, f, old) = (case(&t), d.file(id), d.file(&format!("{id}_old")));
        saved(&c, 3, &f);
        with_meta(&f, &old, |m| {
            assert!(m.as_object_mut().unwrap().remove("settings").is_some());
        });
        let other = with(&c, &[(key, value)]);
        let mut runs = [&f, &old].map(|file| go_on(&other, file));
        assert!(said(&runs[0]) != said(&runs[1]), "{id}");
        for k in 0..6 {
            runs.iter_mut().for_each(|s| steps(s, 1));
            assert!(bits(&runs[0]) == bits(&runs[1]), "B1 {id}: step {k}");
        }
    }
}

#[test]
fn w1_what_was_refused_is_refused_with_the_words_of_before() {
    let d = Dir::new();
    let (c, f) = (case(&cavity(&simplec(), "")), d.file("r"));
    saved(&c, 3, &f);
    let other = [
        (
            with(&c, &[("mesh.nx", json!(13))]),
            "checkpoint was written for a different mesh",
        ),
        (
            case(&sst(&simplec())),
            "the file holds no turbulence state and the case uses the turbulence model k_omega_sst",
        ),
    ];
    for (c, words) in other {
        let mut s = sim(&c);
        let e = s.load_restart(&f).expect_err(words).to_string();
        assert!(e.contains(words), "{e}");
        assert_eq!(said(&s), None);
    }
}

/// P1, the half of the service; that of the program is in the tests of `rcfd-cli`.
#[test]
fn p1_run_headless_says_it() {
    let d = Dir::new();
    let svc = Service::new(ServiceConfig {
        root: Some(d.0.clone()),
        ..ServiceConfig::default()
    });
    let t = cavity(&simplec(), "");
    let run = |t: &str, more: Value| {
        let s = svc.call("session.create", &json!({"toml": t})).unwrap();
        let mut p = json!({"session": s["session"], "max_steps": 3, "status_path": "status.jsonl"});
        p.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        svc.call("run.headless", &p).unwrap();
        let text = std::fs::read_to_string(d.file("status.jsonl")).unwrap();
        let events = text.lines().map(|l| serde_json::from_str::<Value>(l).unwrap());
        events
            .filter(|e| e["event"] == "warning" && e["rule"] == "SV340")
            .count()
    };
    assert_eq!(run(&t, json!({"checkpoint": "r.rcfd"})), 0);
    assert_eq!(run(&t, json!({"continue_from": "r.rcfd"})), 0);
    let other = t.replace("convection = \"upwind\"", "convection = \"central\"");
    assert_eq!(run(&other, json!({"continue_from": "r.rcfd"})), 1);
}
