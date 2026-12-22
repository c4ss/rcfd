//! F-1074 (ADR 1300): `[transient.speed_history]` of a solid case that names the motion history of a flow run, as a project
//! run with a motion or as a file. The histories are written by real flow runs (ADR 1260's cases on the sector) through
//! `write_results`; the solid case is the rod of ADR 1121, turning about z through the origin.

use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::motion_history::MotionHistory;
use rcfd_api::runctl::write_results;
use rcfd_api::sim::Simulation;
use rcfd_api::solid_case::{
    dynamic_vtu_string, run_dynamic, run_solid_case_any, CaseRun, DynamicOutcome, DynamicRun, SolidCase, SpeedHistory,
};
use rcfd_api::validate_case::{validate, Input};
use rcfd_project::project::Project;
use rcfd_project::records::{hash_bytes, RunState, RunStatus};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// The flow runs: 60 steps of 0.005 s.
const STEPS: usize = 60;

const CASE: &str = r#"[mesh]
generator = "annulus_3d_sector_cylindrical_interface"
nx = 24
nx_right = 20
sector_angle = 60.0
ny = 16
nz = 1
ny_right = 8
nz_right = 1
r_in = 1.0
r_interface = 1.5
r_out = 2.0
lz = 0.1

[mesh.sliding]
motion = "rotor"
rotor_walls = "rotating"

[physics]
nu = 1.0

[boundaries.inner]
velocity = "fixed"

[boundaries.outer]
velocity = "fixed"

[boundaries.zmin]
velocity = "symmetry"

[boundaries.zmax]
velocity = "symmetry"

[solver]
algorithm = "piso"
convection = "central"
component_diagonal = "corrected"
non_orthogonal_correctors = 6
momentum_rel_tol = 1e-13
pressure_rel_tol = 1e-13
pressure_abs_tol = 1e-16
momentum_max_iter = 5000
pressure_max_iter = 5000
dt = 0.005
end_time = 100.0
"#;

/// A motor on a shaft drives the rotor: two solved motions.
const SOLVED: &str = r#"
[motions.rotor]
region = "rotor"
kind = "solved"
axis = [0.0, 0.0, 2.0]
inertia = 1.0

[motions.motor]
kind = "solved"
axis = [0.0, 0.0, 1.0]
inertia = 0.5

[connectors.shaft]
type = "spring"
a = "motor.rotation"
b = "rotor.rotation"
stiffness = 50.0

[connectors.drive]
type = "constant"
a = "motor.rotation"
value = 200.0
"#;

/// A prescribed ramp, 200 rad/s^2.
const PRESCRIBED: &str = r#"
[motions.rotor]
region = "rotor"
kind = "prescribed"
axis = [0.0, 0.0, 1.0]
angle_expression = "100 [1/s^2] * t^2"
"#;

/// A flow run: its case, its histories and the files `write_results` left, by name.
struct Flow {
    text: String,
    histories: Vec<MotionHistory>,
    files: BTreeMap<PathBuf, Vec<u8>>,
}

impl Flow {
    fn write(&self, dir: &Path) {
        for (name, bytes) in &self.files {
            let p = dir.join(name);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, bytes).unwrap();
        }
    }
}

fn flow(tag: &str, tables: &str) -> Flow {
    let text = format!("{CASE}{tables}");
    let c = Case::parse_toml(&text).unwrap_or_else(|d| panic!("{d:?}"));
    let mut sim = Simulation::new(&c).unwrap_or_else(|e| panic!("{e:?}"));
    for n in 0..STEPS {
        sim.step();
        assert!(sim.failure().is_none(), "step {n}: {:?}", sim.failure());
    }
    let dir = folder(tag);
    write_results(&sim, &dir).unwrap();
    let files = snapshot(&dir).into_iter();
    Flow {
        text,
        histories: sim.motion_histories().to_vec(),
        files: files
            .map(|(p, b)| (p.strip_prefix(&dir).unwrap().to_path_buf(), b))
            .collect(),
    }
}

/// The two flow runs, made once: solved and prescribed.
fn flows() -> &'static [Flow; 2] {
    static F: OnceLock<[Flow; 2]> = OnceLock::new();
    F.get_or_init(|| [flow("solved", SOLVED), flow("prescribed", PRESCRIBED)])
}

fn of<'a>(f: &'a Flow, name: &str) -> &'a MotionHistory {
    f.histories.iter().find(|h| h.name == name).expect(name)
}

/// A temporary folder of its own.
fn folder(tag: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("f1074_{}_{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A project under `dir` whose runs are the two flow runs, finished: its root and the run ids.
fn project(dir: &Path) -> (Project, [String; 2]) {
    let p = Project::create(&dir.join("project"), "f1074", "test").unwrap();
    let ids = [("solved", 0), ("prescribed", 1)].map(|(name, k)| {
        let f = &flows()[k];
        std::fs::write(p.root().join(format!("cases/{name}.toml")), &f.text).unwrap();
        let id = p
            .create_run(&format!("cases/{name}.toml"), None, "test", json!({"set": []}))
            .unwrap()
            .id;
        f.write(&p.run_dir(&id).unwrap().join("output"));
        state(&p, &id, RunState::Finished);
        id
    });
    (p, ids)
}

fn state(p: &Project, id: &str, s: RunState) {
    p.write_status(id, &RunStatus::new(s)).unwrap();
}

/// The rod of ADR 1121 with `steps` steps of `dt` and the lines of `[transient.speed_history]`.
fn rod(dt: f64, steps: u64, history: &str) -> String {
    format!(
        "title = \"F-1074 rod\"\n\n[mesh]\nelement = \"hex8\"\norigin = [0.5, -0.05, -0.05]\nlengths = [1.0, 0.1, 0.1]\n\
         divisions = [20, 1, 1]\n\n[materials.steel]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.0\ndensity = 7850.0\n\n\
         [constraints.hub]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n[transient]\ntime_step = {dt:?}\n\
         steps = {steps}\nmethod = \"generalised_alpha\"\nrho_inf = 0.5\n\n[transient.speed_history]\n{history}"
    )
}

/// The largest distance of a point of the rod from its axis.
fn radius() -> f64 {
    1.5f64.hypot(0.05)
}

/// The written-out table of a history, about z through the origin.
fn table(h: &MotionHistory) -> String {
    format!(
        "times = {:?}\nspeeds = {:?}\naxis = [0.0, 0.0, 1.0]\norigin = [0.0, 0.0, 0.0]\n",
        h.time, h.speed
    )
}

fn build(text: &str, base: &Path) -> Result<rcfd_api::solid_case::SolidSetup, Vec<Diagnostic>> {
    SolidCase::parse_toml_in(text, base)?.build()
}

fn run(text: &str, base: &Path) -> DynamicRun {
    let setup = build(text, base).unwrap_or_else(|d| panic!("{d:?}\n{text}"));
    run_dynamic(setup).unwrap_or_else(|d| panic!("{d:?}\n{text}"))
}

/// Every number of a run: the state, the energies and the times as bits, the `.vtu`, and the report without `source`.
fn everything(r: &DynamicRun) -> (Vec<u64>, String, String) {
    let DynamicOutcome::Transient(h) = &r.outcome else {
        panic!("not a transient run")
    };
    let bits = [&h.time, &h.kinetic, &h.strain, &h.displacement, &h.velocity];
    let mut report = r.report.clone();
    let m = report.as_object_mut().unwrap();
    m.remove("speed_history");
    m.remove("outputs");
    (
        bits.into_iter().flatten().map(|x| x.to_bits()).collect(),
        dynamic_vtu_string(r).unwrap().unwrap(),
        report.to_string(),
    )
}

/// The line of the last key `key` of a case.
fn line_of(text: &str, key: &str) -> usize {
    let lines: Vec<&str> = text.lines().collect();
    let at = lines.iter().rposition(|l| l.starts_with(&format!("{key} =")));
    at.unwrap() + 1
}

fn snapshot(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut out = BTreeMap::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(d).unwrap().flatten() {
            match e.path().is_dir() {
                true => stack.push(e.path()),
                false => {
                    out.insert(e.path(), std::fs::read(e.path()).unwrap());
                }
            }
        }
    }
    out
}

const EVERY_TERM: &str = "coriolis = true\nspin_softening = true\nprestress = true\n";

/// S0: the set-ups themselves, without the item's keys: the flow runs, the project, and the rod under each written-out table.
#[test]
fn s0_the_set_ups_build_and_run() {
    let dir = folder("s0");
    let (p, ids) = project(&dir);
    for (k, name) in [(0, "rotor"), (0, "motor"), (1, "rotor")] {
        let h = of(&flows()[k], name);
        assert!(p
            .run_dir(&ids[k])
            .unwrap()
            .join(format!("output/motions/{name}.csv"))
            .is_file());
        assert_eq!(h.time.len(), STEPS + 1);
        let max = h.speed.iter().fold(0.0f64, |m, w| m.max(w.abs()));
        println!(
            "S0 {name} of run {k}: speeds to {max:.4} rad/s, last time {:?}",
            h.time[STEPS]
        );
        assert!(max > 1.0);
        for keys in ["", EVERY_TERM] {
            let r = run(&rod(0.01, 29, &format!("{}{keys}", table(h))), p.root());
            assert!(everything(&r).0.iter().any(|b| *b != 0));
        }
    }
}

// ------------------------------------------------------------------------------------------------ the history and the result

fn read(text: &str, base: &Path) -> SpeedHistory {
    let setup = build(text, base).unwrap_or_else(|d| panic!("{d:?}\n{text}"));
    setup.speed_history.expect("a speed history")
}

#[test]
fn h1_the_history_used_is_the_files() {
    let dir = folder("h1");
    let (p, ids) = project(&dir);
    let base = p.root().join("cases");
    for (k, name) in [(0, "rotor"), (0, "motor"), (1, "rotor")] {
        let h = of(&flows()[k], name);
        let got = read(
            &rod(0.01, 29, &format!("run = \"{}\"\nmotion = \"{name}\"\n", ids[k])),
            &base,
        );
        let bits = |x: &[f64]| x.iter().map(|v| v.to_bits()).collect::<Vec<_>>();
        let max = h.speed.iter().fold(0.0f64, |m, w| m.max(w.abs()));
        let omega = got.omega_table().unwrap();
        let worst = h
            .time
            .iter()
            .zip(&h.speed)
            .fold(0.0f64, |m, (t, w)| m.max((omega.value(*t).unwrap() - w).abs()));
        println!(
            "H1 {name} of run {k}: {} rows, worst {:.3e} of the largest speed (limit 1e-12)",
            got.times.len(),
            worst / max
        );
        assert!(
            bits(&got.times) == bits(&h.time) && bits(&got.speeds) == bits(&h.speed),
            "H1 bits"
        );
        assert!(worst <= 1e-12 * max, "H1");
        assert_eq!(
            (got.axis.map(|x| x > 0.0), got.origin),
            ([false, false, true], [0.0; 3])
        );
    }
}

#[test]
fn e1_the_result_is_the_written_out_tables() {
    let dir = folder("e1");
    let (p, ids) = project(&dir);
    let base = p.root().join("cases");
    let away = dir.join("away");
    std::fs::create_dir_all(&away).unwrap();
    let mut equal = 0;
    for (k, name) in [(0, "rotor"), (0, "motor"), (1, "rotor")] {
        let h = of(&flows()[k], name);
        std::fs::write(away.join("flow.toml"), &flows()[k].text).unwrap();
        std::fs::write(away.join("renamed.csv"), h.to_csv()).unwrap();
        for keys in ["", EVERY_TERM] {
            let want = everything(&run(&rod(0.01, 29, &format!("{}{keys}", table(h))), &base));
            let id = &ids[k];
            for (form, dir, lines) in [
                ("run", &base, format!("run = \"{id}\"\nmotion = \"{name}\"\n")),
                (
                    "file of a run",
                    &base,
                    format!("file = \"../runs/{id}/output/motions/{name}.csv\"\n"),
                ),
                (
                    "file elsewhere",
                    &away,
                    format!("file = \"renamed.csv\"\nmotion = \"{name}\"\nflow_case = \"flow.toml\"\n"),
                ),
            ] {
                // the axis given: the table's own; the motion's axis [0, 0, 2] is the same line
                let given = "axis = [0.0, 0.0, 1.0]\norigin = [0.0, 0.0, 0.0]\n";
                let got = everything(&run(&rod(0.01, 29, &format!("{lines}{given}{keys}")), dir));
                let same = got == want;
                println!(
                    "E1 {name} of run {k}, {form}, every term {}: equal {same}",
                    !keys.is_empty()
                );
                equal += usize::from(same);
            }
        }
    }
    println!("E1: {equal} of 18 equal bit for bit");
    assert_eq!(equal, 18, "E1");
}

#[test]
fn r1_the_report_names_what_was_read() {
    let dir = folder("r1");
    let (p, ids) = project(&dir);
    let text = rod(0.01, 29, &format!("run = \"{}\"\nmotion = \"rotor\"\n", ids[0]))
        .replace("[transient]\n", "[output]\nreport = \"solid.json\"\n\n[transient]\n");
    let case = p.root().join("cases/solid.toml");
    std::fs::write(&case, &text).unwrap();
    std::fs::create_dir_all(dir.join("out")).unwrap();
    // through the entry of `rcfd solid`, which knows of no project
    let CaseRun::Dynamic(r) = run_solid_case_any(&case, Some(&dir.join("out"))).unwrap_or_else(|d| panic!("{d:?}"))
    else {
        panic!("not a dynamic run")
    };
    let rel = format!("runs/{}/output/motions/rotor.csv", ids[0]);
    let bytes = std::fs::read(p.root().join(&rel)).unwrap();
    let h = of(&flows()[0], "rotor");
    let want = json!({"run": ids[0], "motion": "rotor", "file": rel, "hash": hash_bytes(&bytes), "rows": STEPS + 1,
        "time": {"start": h.time[0], "end": h.time[STEPS]}, "motion_axis": [0.0, 0.0, 2.0], "motion_origin": [0.0, 0.0, 0.0]});
    println!("R1: {}", r.report["speed_history"]);
    assert_eq!(r.report["speed_history"], want, "R1");
    let written: Value = serde_json::from_slice(&std::fs::read(dir.join("out/solid.json")).unwrap()).unwrap();
    assert_eq!(written["speed_history"], want, "R1 file");
    let table = run(&rod(0.01, 29, &table(h)), p.root());
    assert!(table.report.get("speed_history").is_none(), "R1 a table has no source");
}

// ------------------------------------------------------------------------------------------------------- axis and origin

/// The outcome of a build: `ok`, or the path and the message of its one diagnostic.
fn outcome(text: &str, base: &Path) -> Result<(), (String, String, Option<usize>)> {
    match build(text, base) {
        Ok(_) => Ok(()),
        Err(d) => {
            assert_eq!(d.len(), 1, "{d:?}");
            Err((d[0].path.clone(), d[0].message.clone(), d[0].line))
        }
    }
}

#[test]
fn a1_a_differing_axis_or_origin_is_cp007() {
    let dir = folder("a1");
    let (p, ids) = project(&dir);
    let base = p.root().join("cases");
    let r = radius();
    let (axis, origin) = ("transient.speed_history.axis", "transient.speed_history.origin");
    let mut held = 0;
    type Row = (&'static str, [f64; 3], [f64; 3], Option<&'static str>);
    let rows: [Row; 10] = [
        ("the same", [0.0, 0.0, 1.0], [0.0; 3], None),
        ("another length", [0.0, 0.0, 1e-3], [0.0; 3], None),
        ("tilted 0.5e-6", [0.5e-6, 0.0, 1.0], [0.0; 3], None),
        ("tilted 2e-6", [2e-6, 0.0, 1.0], [0.0; 3], Some(axis)),
        ("the other way", [0.0, 0.0, -1.0], [0.0; 3], Some(axis)),
        ("across", [1.0, 0.0, 0.0], [0.0; 3], Some(axis)),
        ("along the axis", [0.0, 0.0, 1.0], [0.0, 0.0, 7.0], None),
        ("0.5e-6 radii off", [0.0, 0.0, 1.0], [0.0, 0.5e-6 * r, 0.0], None),
        ("2e-6 radii off", [0.0, 0.0, 1.0], [0.0, 2e-6 * r, 0.0], Some(origin)),
        ("0.2 m off", [0.0, 0.0, 1.0], [0.2, 0.0, 0.0], Some(origin)),
    ];
    let n = rows.len();
    for (name, a, o, want) in rows {
        let lines = format!(
            "run = \"{}\"\nmotion = \"rotor\"\naxis = {a:?}\norigin = {o:?}\n",
            ids[0]
        );
        let text = rod(0.01, 29, &lines);
        let got = outcome(&text, &base);
        let ok = match (&got, want) {
            (Ok(()), None) => true,
            (Err((path, m, line)), Some(key)) => {
                let last = key.rsplit('.').next().unwrap();
                let at = line_of(&text, last);
                path == key && m.starts_with("CP007: ") && *line == Some(at)
            }
            _ => false,
        };
        println!("A1 {name}: {got:?} -> {ok}");
        held += usize::from(ok);
    }
    // inside the tolerance the solid case's own axis is used, as a written-out table's is
    let lines = format!("run = \"{}\"\nmotion = \"rotor\"\naxis = [0.5e-6, 0.0, 1.0]\n", ids[0]);
    assert_eq!(read(&rod(0.01, 29, &lines), &base).axis, [0.5e-6, 0.0, 1.0]);
    println!("A1: {held} of {n}");
    assert_eq!(held, n, "A1");
}

#[test]
fn a2_the_axis_is_the_one_the_run_had() {
    let dir = folder("a2");
    let (p, _) = project(&dir);
    let set = json!({"set": ["motions.rotor.axis=[1.0, 0.0, 0.0]", "motions.rotor.origin=[0.0, 0.0, 0.25]"]});
    let id = p.create_run("cases/solved.toml", None, "test", set).unwrap().id;
    flows()[0].write(&p.run_dir(&id).unwrap().join("output"));
    state(&p, &id, RunState::Finished);
    // the case file changes after the run; the snapshot does not
    std::fs::write(p.root().join("cases/solved.toml"), "not a case").unwrap();
    let lines = format!("run = \"{id}\"\nmotion = \"rotor\"\n");
    let got = read(&rod(0.01, 29, &lines), &p.root().join("cases"));
    println!("A2: axis {:?}, origin {:?}", got.axis, got.origin);
    assert_eq!((got.axis, got.origin), ([1.0, 0.0, 0.0], [0.0, 0.0, 0.25]), "A2");
}

// ------------------------------------------------------------------------------------------------------------ the refusals

#[test]
fn n1_each_refusal_is_at_its_key() {
    let dir = folder("n1");
    let (p, ids) = project(&dir);
    let base = p.root().join("cases");
    let id = &ids[0];
    let csv = of(&flows()[0], "rotor").to_csv();
    let edit = |name: &str, f: &dyn Fn(Vec<String>) -> Vec<String>| {
        let rows = f(csv.lines().map(String::from).collect());
        std::fs::write(base.join(name), rows.join("\n") + "\n").unwrap();
        format!("file = \"{name}\"\nmotion = \"rotor\"\nflow_case = \"solved.toml\"\n")
    };
    let repeated = edit("repeated.csv", &|mut r| {
        r[10] = r[9].clone();
        r
    });
    let word = edit("word.csv", &|mut r| {
        r[5] = r[5].replacen(|c: char| c.is_ascii_digit(), "x", 1);
        r
    });
    let no_speed = edit("no_speed.csv", &|mut r| {
        r[0] = r[0].replace("speed_rad_s", "speed_rpm");
        r
    });
    let late = edit("late.csv", &|mut r| {
        r.drain(1..4);
        r
    });
    let one_row = edit("one_row.csv", &|mut r| {
        r.truncate(2);
        r
    });
    edit("plain.csv", &|r| r);
    let missing = "r-20200101T000000-0000";
    let rows: Vec<(&str, String, &str, Vec<&str>)> = vec![
        (
            "no such run",
            format!("run = \"{missing}\"\nmotion = \"rotor\"\n"),
            "run",
            vec![missing, id, &ids[1]],
        ),
        (
            "not a run id",
            "run = \"../cases\"\nmotion = \"rotor\"\n".into(),
            "run",
            vec!["run id"],
        ),
        (
            "no such motion",
            format!("run = \"{id}\"\nmotion = \"fan\"\n"),
            "motion",
            vec!["'fan'", "motor, rotor"],
        ),
        ("no motion", format!("run = \"{id}\"\n"), "motion", vec!["motor, rotor"]),
        (
            "run and file",
            format!("run = \"{id}\"\nmotion = \"rotor\"\nfile = \"plain.csv\"\n"),
            "file",
            vec!["run"],
        ),
        (
            "run and times",
            format!("run = \"{id}\"\nmotion = \"rotor\"\ntimes = [0.0, 1.0]\n"),
            "times",
            vec!["run"],
        ),
        (
            "flow_case with run",
            format!("run = \"{id}\"\nmotion = \"rotor\"\nflow_case = \"solved.toml\"\n"),
            "flow_case",
            vec!["run"],
        ),
        (
            "motion with a table",
            "motion = \"rotor\"\ntimes = [0.0, 1.0]\nspeeds = [0.0, 1.0]\naxis = [0.0, 0.0, 1.0]\n".into(),
            "motion",
            vec!["run", "file"],
        ),
        (
            "no such file",
            "file = \"none.csv\"\nflow_case = \"solved.toml\"\n".into(),
            "file",
            vec!["none.csv"],
        ),
        (
            "no flow case",
            "file = \"plain.csv\"\nmotion = \"rotor\"\n".into(),
            "file",
            vec!["flow_case"],
        ),
        (
            "motion not in the flow case",
            "file = \"plain.csv\"\nflow_case = \"solved.toml\"\n".into(),
            "motion",
            vec!["'plain'", "motor, rotor"],
        ),
        ("a repeated time", repeated, "file", vec!["line 11", "increase"]),
        ("not a number", word, "file", vec!["line 6"]),
        ("no speed column", no_speed, "file", vec!["speed_rad_s"]),
        ("starts after 0", late, "file", vec!["0.015", "cover"]),
        ("one row", one_row, "file", vec!["2"]),
    ];
    let n = rows.len();
    let mut held = 0;
    for (name, lines, key, words) in rows {
        let got = outcome(&rod(0.01, 29, &lines), &base);
        let ok = got.as_ref().is_err_and(|(path, m, line)| {
            *path == format!("transient.speed_history.{key}") && line.is_some() && words.iter().all(|w| m.contains(w))
        });
        println!("N1 {name}: {got:?} -> {ok}");
        held += usize::from(ok);
    }
    // outside a project a run cannot be named
    let lines = format!("run = \"{id}\"\nmotion = \"rotor\"\n");
    let got = outcome(&rod(0.01, 29, &lines), &std::env::temp_dir());
    let ok = got
        .as_ref()
        .is_err_and(|(path, m, _)| path == "transient.speed_history.run" && m.contains("project"));
    println!("N1 outside a project: {got:?} -> {ok}");
    held += usize::from(ok);
    println!("N1: {held} of {}", n + 1);
    assert_eq!(held, n + 1, "N1");
}

/// N3 (ADR 1300 amendment 1): with a complete table the reference is the key that is refused.
#[test]
fn n3_a_complete_table_and_a_reference() {
    let table = "times = [0.0, 1.0]\nspeeds = [0.0, 1.0]\naxis = [0.0, 0.0, 1.0]\n";
    let mut held = 0;
    for (key, lines) in [
        ("run", "run = \"r-20200101T000000-0000\"\nmotion = \"rotor\"\n"),
        ("file", "file = \"speed.csv\"\n"),
    ] {
        let text = rod(0.01, 29, &format!("{table}{lines}"));
        let got = outcome(&text, &std::env::temp_dir());
        let want = (format!("transient.speed_history.{key}"), Some(line_of(&text, key)));
        let ok = got.as_ref().is_err_and(|(path, _, line)| (path.clone(), *line) == want);
        println!("N3 {key}: {got:?} -> {ok}");
        held += usize::from(ok);
    }
    assert_eq!(held, 2, "N3");
}

#[test]
fn n2_only_a_run_that_has_ended_without_an_error() {
    let dir = folder("n2");
    let (p, ids) = project(&dir);
    let base = p.root().join("cases");
    let id = &ids[0];
    let mut held = 0;
    for (s, word) in [
        (RunState::Queued, Some("queued")),
        (RunState::Running, Some("running")),
        (RunState::Paused, Some("paused")),
        (RunState::Failed, Some("failed")),
        (RunState::Cancelled, None),
        (RunState::Finished, None),
    ] {
        state(&p, id, s);
        for (key, lines) in [
            ("run", format!("run = \"{id}\"\nmotion = \"rotor\"\n")),
            ("file", format!("file = \"../runs/{id}/output/motions/rotor.csv\"\n")),
        ] {
            let got = outcome(&rod(0.01, 29, &lines), &base);
            let ok = match (&got, word) {
                (Ok(()), None) => true,
                (Err((path, m, _)), Some(w)) => *path == format!("transient.speed_history.{key}") && m.contains(w),
                _ => false,
            };
            println!("N2 {s:?} by {key}: {got:?} -> {ok}");
            held += usize::from(ok);
        }
    }
    println!("N2: {held} of 12");
    assert_eq!(held, 12, "N2");
}

#[test]
fn t1_the_run_lies_inside_the_history() {
    let dir = folder("t1");
    let (p, ids) = project(&dir);
    let base = p.root().join("cases");
    let last = of(&flows()[0], "rotor").time[STEPS];
    let mut held = 0;
    for (name, dt, steps, want) in [
        ("shorter than the history", 0.01, 29, true),
        ("to its end but for 1e-10 of it", last * (1.0 + 1e-10) / 30.0, 30, true),
        ("1e-6 longer", last * (1.0 + 1e-6) / 30.0, 30, false),
        ("one step longer", 0.01, 31, false),
    ] {
        let text = rod(dt, steps, &format!("run = \"{}\"\nmotion = \"rotor\"\n", ids[0]));
        let got = outcome(&text, &base);
        let ok = match &got {
            Ok(()) => {
                want && matches!(run(&text, &base).outcome, DynamicOutcome::Transient(h) if h.time.len() == steps as usize + 1)
            }
            Err((path, m, _)) => !want && path == "transient.speed_history.run" && m.contains("cover"),
        };
        println!("T1 {name}: {got:?} -> {ok}");
        held += usize::from(ok);
    }
    println!("T1: {held} of 4");
    assert_eq!(held, 4, "T1");
}

// ---------------------------------------------------------------------------------------------------------- validate_case

#[test]
fn v1_validate_case_finds_them_without_a_run() {
    let dir = folder("v1");
    let (p, ids) = project(&dir);
    let base = p.root().join("cases");
    std::fs::write(dir.join("outside.csv"), of(&flows()[0], "rotor").to_csv()).unwrap();
    let id = &ids[0];
    let good = format!("run = \"{id}\"\nmotion = \"rotor\"\n");
    let rows = [
        ("good", good.clone(), None),
        (
            "another axis",
            format!("{good}axis = [1.0, 0.0, 0.0]\n"),
            Some(("CP007", "axis")),
        ),
        (
            "another origin",
            format!("{good}origin = [0.2, 0.0, 0.0]\n"),
            Some(("CP007", "origin")),
        ),
        (
            "no such motion",
            format!("run = \"{id}\"\nmotion = \"fan\"\n"),
            Some(("VS110", "motion")),
        ),
        (
            "run and file",
            format!("{good}file = \"a.csv\"\n"),
            Some(("VS100", "file")),
        ),
        (
            "a file outside",
            "file = \"../../outside.csv\"\nmotion = \"rotor\"\nflow_case = \"solved.toml\"\n".into(),
            Some(("VS110", "file")),
        ),
        (
            "a flow case outside",
            "file = \"in.csv\"\nmotion = \"rotor\"\nflow_case = \"../../flow.toml\"\n".into(),
            Some(("VS110", "flow_case")),
        ),
    ];
    let n = rows.len();
    let before = snapshot(&dir);
    let mut held = 0;
    for (name, lines, want) in rows {
        let text = rod(0.01, 29, &lines);
        let r = validate(&Input {
            text: &text,
            is_json: false,
            solid: true,
            base_dir: &base,
            root: p.root(),
            // the project's rule in short: two folders up from cases/ is outside
            confine: &|key, file| match file.starts_with("../../") {
                true => Err(format!("{key}: outside the project folder")),
                false => Ok(()),
            },
        });
        let errors: Vec<&Value> = r.diagnostics.iter().filter(|d| d["severity"] == "error").collect();
        let ok = match want {
            None => errors.is_empty(),
            Some((code, key)) => {
                let line = line_of(&text, key);
                errors.len() == 1
                    && errors[0]["code"] == code
                    && errors[0]["path"] == format!("transient.speed_history.{key}")
                    && errors[0]["line"] == line
                    && !errors[0]["message"].as_str().unwrap().contains("CP007")
                    && (!name.contains("outside") || errors[0]["message"].as_str().unwrap().contains("outside"))
            }
        };
        println!("V1 {name}: {errors:?} -> {ok}");
        held += usize::from(ok);
    }
    let same = snapshot(&dir) == before;
    println!("V1: {held} of {n}, files unchanged {same}");
    assert!(held == n && same, "V1");
}
