//! ADR 1605 (F-1472): the solid driver on every analysis. T1: every solid case file of the repository against
//! `run_solid_case_any`; T2: every variant of `CaseRun` in the source is reached; C1, C2: a cancel by the stop file; X1: a
//! name that leads out of the output folder; the file of `[mass_properties]` of a static case.

use rcfd_api::solid_case::{run_solid_case_any, CaseRun, SolidCase};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

type Files = BTreeMap<String, Vec<u8>>;

const HEAD: &str = "[mesh]\nelement = \"hex8\"\nlengths = [2.0, 0.5, 0.5]\ndivisions = [DIV]\n\n[materials.steel]\n\
    youngs_modulus = 2.0e9\npoisson_ratio = 0.3\ndensity = 7850.0\n\n";
const CLAMP: &str = "[constraints.clamp]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n";
const TIP: &str = "[loads.tip]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [0.0, 0.0, -1.0e5]\n\n";
const PART: &str = "[reduction]\ninterface = \"xmax\"\nmodes = 5\nfile = \"part.cms\"\n\n";
/// The spinning bar of ADR 1002 D5 (`solid_nl_transient_f1144.rs`), 3 steps.
const SPIN: &str = "[mesh]\nelement = \"hex8\"\norigin = [0.0, -0.01, -0.01]\nlengths = [1.0, 0.02, 0.02]\n\
    divisions = [10, 2, 2]\n\n[materials.steel]\nyoungs_modulus = 2.0e9\npoisson_ratio = 0.3\ndensity = 7850.0\n\n\
    [nonlinear]\nstudy = \"transient\"\nstep = \"energy_momentum\"\nsteps = 3\ntime_step = 0.01\n\
    residual_tolerance = 1e-7\ninitial = \"steady_spin\"\nspin_speed = 6.283185307179586\n\
    spin_origin = [0.5, 0.0, 0.0]\ninitial_velocity = [0.5, 0.25, 0.1]\n";
/// The case files that the library itself ends with an error: an eigen or a linear solve that does not converge.
const ENDS_WITH_ERROR: [&str; 4] = [
    "solid_cases-cantilever_tet10_amg",
    "mode_wall_f1051-coriolis_whirl",
    "mode_wall_f1051-tet10",
    "mode_wall_f1051-tet10_flat",
];
const ROTATING: &str = "[rotating]\naxis = [0.0, 0.0, 1.0]\nspeeds = [0.0, 50.0]\nmodes = 2\n";

/// The box `4 n` by `n` by `n` elements with `rest`.
fn block(n: usize, rest: &[&str]) -> String {
    HEAD.replace("DIV", &format!("{}, {n}, {n}", 4 * n)) + &rest.concat()
}

/// The checks measure times: one at a time.
fn alone() -> MutexGuard<'static, ()> {
    static ONE: Mutex<()> = Mutex::new(());
    ONE.lock().unwrap_or_else(|e| e.into_inner())
}

fn scratch(tag: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("f1472-{tag}-{}", std::process::id()));
    if d.exists() {
        std::fs::remove_dir_all(&d).unwrap();
    }
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn launch(dir: &Path, case_dir: &Path, text: &str) -> Child {
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(dir.join("case.snapshot"), text).unwrap();
    let mut c = Command::new(env!("CARGO_BIN_EXE_rcfd-solid-run"));
    c.arg("run").arg(dir.join("case.snapshot"));
    c.arg("--case-dir").arg(case_dir).arg("--out").arg(dir.join("output"));
    c.arg("--status-file").arg(dir.join("status.jsonl"));
    c.arg("--stop-file").arg(dir.join("cancel"));
    c.arg("--store-dir").arg(dir.join("fields"));
    c.stderr(Stdio::null()).spawn().unwrap()
}

/// The exit code and the finish event of a driver that has ended.
fn end(mut c: Child, dir: &Path) -> (i32, Value) {
    let code = c.wait().unwrap().code().unwrap();
    let text = std::fs::read_to_string(dir.join("status.jsonl")).unwrap();
    (code, serde_json::from_str(text.lines().last().unwrap()).unwrap())
}

/// The files of `dir` by their names, in every text the path of `dir` replaced by a sign.
fn files(dir: &Path) -> Files {
    let mut out = Files::new();
    let Ok(list) = std::fs::read_dir(dir) else { return out };
    let own = serde_json::to_string(&dir.to_string_lossy()).unwrap();
    let own = own.trim_matches('"');
    for e in list {
        let e = e.unwrap();
        let bytes = std::fs::read(e.path()).unwrap();
        let name = e.file_name().to_string_lossy().into_owned();
        let bytes = match String::from_utf8(bytes) {
            Ok(t) => t.replace(own, "<out>").into_bytes(),
            Err(e) => e.into_bytes(),
        };
        out.insert(name, bytes);
    }
    out
}

/// Takes the text of a value up to its first bracket: a run holds all its fields.
struct Head(String);

impl std::fmt::Write for Head {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        self.0 += s;
        if s.contains('(') {
            Err(std::fmt::Error)
        } else {
            Ok(())
        }
    }
}

fn variant(r: &CaseRun) -> String {
    use std::fmt::Write;
    let mut head = Head(String::new());
    let _ = write!(head, "{r:?}");
    head.0.split('(').next().unwrap().to_string()
}

/// T1, T2.
#[test]
fn t1_every_solid_case_file_as_the_library_runs_it() {
    let _one = alone();
    let api = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rcfd-api");
    let top = scratch("t1");
    let mut cases: Vec<(String, PathBuf)> = Vec::new();
    for folder in ["solid_cases", "solid_cases_si", "mode_wall_f1051"] {
        let mut list: Vec<PathBuf> = std::fs::read_dir(api.join("tests").join(folder))
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.extension().is_some_and(|x| x == "toml"))
            .collect();
        list.sort();
        for p in list {
            let name = format!("{folder}-{}", p.file_stem().unwrap().to_string_lossy());
            cases.push((name, p));
        }
    }
    // three analyses that no file of the repository has
    let host = block(2, &[TIP, "[superelements.root]\nfile = \"part.cms\"\nset = \"xmin\"\n"]);
    let host = host.replace("divisions", "origin = [2.0, 0.0, 0.0]\ndivisions");
    let own = [
        ("reduction", block(2, &[CLAMP, PART])),
        ("superelement", host),
        ("nl-transient", SPIN.to_string()),
    ];
    let shared = top.join("shared");
    std::fs::create_dir_all(&shared).unwrap();
    for (name, text) in own {
        std::fs::write(shared.join(format!("{name}.toml")), text).unwrap();
        cases.push((name.into(), shared.join(format!("{name}.toml"))));
    }
    let (mut seen, mut names, mut bad, mut run) = (BTreeSet::new(), BTreeSet::new(), Vec::new(), 0);
    for (name, path) in cases {
        let (case_dir, text) = (path.parent().unwrap(), std::fs::read_to_string(&path).unwrap());
        // a flow case of mode_wall_f1051 is not one of the driver
        if SolidCase::parse_toml_in(&text, case_dir).is_err() {
            println!("T1 {name}: not a solid case");
            continue;
        }
        let dir = top.join(&name);
        std::fs::create_dir_all(dir.join("own")).unwrap();
        let want = run_solid_case_any(&path, Some(&dir.join("own")));
        let (code, fin) = end(launch(&dir, case_dir, &text), &dir);
        let want = match want {
            Ok(r) => r,
            Err(d) => {
                // a case that the library ends with an error ends as failed with the same words
                let same = d
                    .first()
                    .is_some_and(|d| fin["reason"].as_str().unwrap().contains(&d.message));
                println!("T1 {name}: the library ends with an error; exit {code}, {fin}, the same words {same}");
                if !ENDS_WITH_ERROR.contains(&name.as_str())
                    || code != 1
                    || !same
                    || !files(&dir.join("output")).is_empty()
                {
                    bad.push(format!("{name}: exit {code}, {fin}, the library: {d:?}"));
                }
                continue;
            }
        };
        let (a, b) = (files(&dir.join("own")), files(&dir.join("output")));
        let ok = code == 0 && fin["state"] == "finished" && a == b && !b.is_empty();
        let list: Vec<&String> = b.keys().collect();
        println!(
            "T1 {name}: {} {list:?}, {} ({})",
            variant(&want),
            fin["reason"],
            if ok { "equal" } else { "DIFFERENT" }
        );
        if !ok {
            let other: Vec<&String> = a.keys().chain(b.keys()).filter(|k| a.get(*k) != b.get(*k)).collect();
            bad.push(format!("{name}: exit {code}, {fin}, files {other:?}"));
        }
        seen.insert(variant(&want));
        names.insert(want.analysis().0);
        run += 1;
        if let Some(part) = b.get("part.cms") {
            std::fs::write(shared.join("part.cms"), part).unwrap();
        }
    }
    println!("T1: {run} cases, analyses {names:?}");
    assert!(bad.is_empty() && run > 40, "T1: {bad:#?}");
    // T2: the variants as the source of the library has them
    let source = std::fs::read_to_string(api.join("src/solid_case.rs")).unwrap();
    let body = source
        .split("pub enum CaseRun {")
        .nth(1)
        .unwrap()
        .split("\n}")
        .next()
        .unwrap();
    let all: BTreeSet<String> = body
        .lines()
        .map(str::trim)
        .filter(|l| !l.starts_with("//") && !l.is_empty())
        .map(|l| l.split('(').next().unwrap().to_string())
        .collect();
    println!("T2: {} variants in the source {all:?}", all.len());
    assert_eq!(all, seen, "T2: an analysis of the library that no case here runs");
}

/// ADR 1605 D2: the file of `[mass_properties]` of a static and of a reduction case.
#[test]
fn m1_the_mass_properties_are_written() {
    let _one = alone();
    let mass = "[mass_properties]\nsets = [\"all\"]\nfile = \"mass.json\"\n";
    for (name, text) in [
        ("static", block(1, &[CLAMP, TIP, mass])),
        ("reduction", block(1, &[CLAMP, PART, mass])),
    ] {
        let dir = scratch(&format!("m1-{name}"));
        std::fs::write(dir.join("own.toml"), &text).unwrap();
        run_solid_case_any(dir.join("own.toml"), Some(&dir.join("."))).unwrap();
        let want = std::fs::read(dir.join("mass.json")).unwrap();
        let (code, _) = end(launch(&dir, &dir, &text), &dir);
        let got = std::fs::read(dir.join("output/mass.json")).unwrap_or_default();
        println!("M1 {name}: exit {code}, {} bytes of {}", got.len(), want.len());
        assert!(code == 0 && got == want, "M1 {name}");
    }
}

/// C1: a cancel before the first write.
#[test]
fn c1_a_cancel_ends_the_solve_with_nothing_written() {
    let _one = alone();
    let mut bad = Vec::new();
    for (name, text) in [
        ("static", block(14, &[CLAMP, TIP])),
        ("nonlinear", block(8, &[CLAMP, TIP, "[nonlinear]\nsteps = 4\n"])),
        ("reduction", block(8, &[CLAMP, PART])),
    ] {
        let dir = scratch(&format!("c1-{name}"));
        let t0 = Instant::now();
        let (code, _) = end(launch(&dir, &dir, &text), &dir);
        let mut whole = t0.elapsed().as_secs_f64();
        assert_eq!(code, 0, "C1 {name}");
        for part in [0.25, 0.75] {
            for retake in 0..=3 {
                let dir = scratch(&format!("c1-{name}-stop"));
                let t0 = Instant::now();
                let mut c = launch(&dir, &dir, &text);
                while t0.elapsed().as_secs_f64() < part * whole {
                    std::thread::sleep(Duration::from_millis(1));
                }
                if c.try_wait().unwrap().is_some() || dir.join("output").exists() {
                    // the machine has become faster: its new time counts
                    whole = whole.min(t0.elapsed().as_secs_f64());
                    c.wait().unwrap();
                    println!("C1 {name} at {part}: ended before; retake {retake} with {whole:.2} s");
                    assert!(retake < 3, "C1 {name}: no cancel met the solve");
                    continue;
                }
                std::fs::write(dir.join("cancel"), "").unwrap();
                let asked = Instant::now();
                let (code, fin) = end(c, &dir);
                let ms = asked.elapsed().as_millis();
                let left = dir.join("output").exists() || dir.join("fields").exists();
                let ok = code == 7 && fin["state"] == "interrupted" && !left && ms <= 1500;
                println!(
                    "C1 {name} at {part} of {whole:.2} s: exit {code}, {}, {ms} ms, files {left}",
                    fin["state"]
                );
                if !ok {
                    bad.push(format!("{name} at {part}: exit {code}, {fin}, {ms} ms, files {left}"));
                }
                break;
            }
        }
    }
    assert!(bad.is_empty(), "C1: {bad:#?}");
}

/// C2: a cancel while the files are written leaves them whole.
#[test]
fn c2_a_cancel_after_the_first_write_leaves_whole_files() {
    let _one = alone();
    let text = block(10, &[CLAMP, TIP, "[transient]\ntime_step = 1e-4\nsteps = 5\n"]);
    let dir = scratch("c2");
    let (code, _) = end(launch(&dir, &dir, &text), &dir);
    let want = files(&dir.join("output"));
    assert!(code == 0 && want.len() == 2, "C2: exit {code}, {:?}", want.keys());
    for k in 0..4 {
        let dir = scratch(&format!("c2-{k}"));
        let mut c = launch(&dir, &dir, &text);
        while !dir.join("output").exists() && c.try_wait().unwrap().is_none() {
            std::thread::sleep(Duration::from_millis(1));
        }
        std::fs::write(dir.join("cancel"), "").unwrap();
        let (code, fin) = end(c, &dir);
        let got = files(&dir.join("output"));
        println!(
            "C2 {k}: exit {code}, {}, files {:?}, equal {}",
            fin["state"],
            got.keys(),
            got == want
        );
        assert!(got == want, "C2 {k}");
        assert!(
            (code == 7 && fin["state"] == "interrupted") || (code == 0 && fin["state"] == "finished"),
            "C2 {k}"
        );
    }
}

/// X1: a name that leads out of the output folder.
#[test]
fn x1_a_file_stays_in_the_output_folder() {
    let _one = alone();
    let dir = scratch("x1");
    let absolute = dir.join("absolute.csv").to_string_lossy().replace('\\', "/");
    for name in ["../outside.csv", absolute.as_str()] {
        let run = dir.join("run");
        let text = block(1, &[CLAMP, ROTATING, &format!("table = \"{name}\"\n")]);
        let (code, fin) = end(launch(&run, &run, &text), &run);
        let out = run.join("outside.csv").exists() || dir.join("absolute.csv").exists();
        println!("X1 {name}: exit {code}, {fin}, outside {out}");
        let named = fin["reason"].as_str().unwrap().contains("rotating.table");
        assert!(code == 1 && fin["state"] == "failed" && named && !out, "X1 {name}");
        std::fs::remove_dir_all(&run).unwrap();
    }
}
