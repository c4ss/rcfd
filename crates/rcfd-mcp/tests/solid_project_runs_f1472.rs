//! ADR 1605 (F-1472): `start_run` through `rcfd-mcp` with the real runner. P1: one small case of every analysis that
//! `rcfd solid` runs finishes, with its records and the files `rcfd solid` writes; C3: `cancel_run` ends a run during its
//! solve. Needs `rcfd`, `rcfd-runner` and `rcfd-solid-run` next to `rcfd-mcp`.

mod common;

use common::{binaries, scratch, Mcp};
use rcfd_project::Project;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

const HEAD: &str = "[mesh]\nelement = \"hex8\"\nlengths = [2.0, 0.5, 0.5]\ndivisions = [DIV]\n\n[materials.steel]\n\
    youngs_modulus = 2.0e9\npoisson_ratio = 0.3\ndensity = 7850.0\n\n";
/// The spinning bar of ADR 1002 D5 (`solid_nl_transient_f1144.rs`), 3 steps.
const SPIN: &str = "[mesh]\nelement = \"hex8\"\norigin = [0.0, -0.01, -0.01]\nlengths = [1.0, 0.02, 0.02]\n\
    divisions = [10, 2, 2]\n\n[materials.steel]\nyoungs_modulus = 2.0e9\npoisson_ratio = 0.3\ndensity = 7850.0\n\n\
    [nonlinear]\nstudy = \"transient\"\nstep = \"energy_momentum\"\nsteps = 3\ntime_step = 0.01\n\
    residual_tolerance = 1e-7\ninitial = \"steady_spin\"\nspin_speed = 6.283185307179586\n\
    spin_origin = [0.5, 0.0, 0.0]\ninitial_velocity = [0.5, 0.25, 0.1]\n";
const CLAMP: &str = "[constraints.clamp]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n";
const TIP: &str = "[loads.tip]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [0.0, 0.0, -1.0e5]\n\n";

fn block(n: usize, rest: &[&str]) -> String {
    HEAD.replace("DIV", &format!("{}, {n}, {n}", 4 * n)) + CLAMP + &rest.concat()
}

fn file(name: &str) -> String {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../rcfd-api/tests/solid_cases_si/{name}.toml"));
    std::fs::read_to_string(p).unwrap()
}

/// One case for each analysis of ADR 1605 P1. The part of `superelement` is what `reduction` writes.
fn cases() -> Vec<(&'static str, String)> {
    let push = "[loads.end]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [-1.0e6, 0.0, 0.0]\n\n";
    let rotating = "[rotating]\naxis = [0.0, 0.0, 1.0]\nspeeds = [0.0, 50.0]\nmodes = 2\n";
    let random = "[random_vibration]\nmodes = 3\ndamping_ratio = 0.02\nexcitation = \"force\"\n\
                  spectrum_frequencies = [0.0, 5000.0]\nspectrum_values = [1.0, 1.0]\nset = \"xmax\"\ncomponents = [\"z\"]\n";
    let mode_stress =
        "[analysis]\ntype = \"modal\"\nmodes = 2\n\n[mode_stress]\nmode = 1\ndisplacement = \"1 mm\"\nset = \"xmax\"\n";
    let host = block(2, &[TIP, "[superelements.root]\nfile = \"part.cms\"\nset = \"xmin\"\n"]);
    let host = host
        .replace(CLAMP, "")
        .replace("divisions", "origin = [2.0, 0.0, 0.0]\ndivisions");
    vec![
        ("buckling", block(1, &[push, "[buckling]\nfactors = 1\n"])),
        ("prestressed", block(1, &[push, "[prestressed_modal]\nmodes = 2\n"])),
        ("rotating", block(1, &[rotating])),
        ("coriolis", block(1, &[rotating, "coriolis = true\n"])),
        ("cyclic", file("cyclic_ring")),
        (
            "harmonic",
            block(
                1,
                &[
                    TIP,
                    "[harmonic]\nmodes = 4\ndamping_ratio = 0.01\nfrequencies = [10.0, 100.0]\n",
                ],
            ),
        ),
        (
            "transient",
            block(1, &[TIP, "[transient]\ntime_step = 1e-4\nsteps = 5\n"]),
        ),
        (
            "direct_harmonic",
            block(
                1,
                &[
                    TIP,
                    "[direct_harmonic]\nfrequencies = [10.0, 100.0]\nloss_factor = 0.02\n",
                ],
            ),
        ),
        ("nonlinear", block(1, &[TIP, "[nonlinear]\nsteps = 2\n"])),
        ("nonlinear_transient", SPIN.to_string()),
        ("creep", file("creep_arrhenius_cube")),
        ("viscoelastic", file("visco_relaxation_cube")),
        ("fatigue", file("fatigue_cantilever")),
        ("random", block(1, &[TIP, random])),
        (
            "reduction",
            block(
                2,
                &["[reduction]\ninterface = \"xmax\"\nmodes = 5\nfile = \"part.cms\"\n"],
            ),
        ),
        ("superelement", host),
        ("mode_stress", block(1, &[mode_stress])),
        (
            "mass_properties",
            block(1, &[TIP, "[mass_properties]\nsets = [\"all\"]\n"]),
        ),
    ]
}

/// The files of `dir` by name; in the text of each the folder that the report's own path names is replaced by a sign.
fn files(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut all: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for e in std::fs::read_dir(dir).into_iter().flatten() {
        let e = e.unwrap();
        all.insert(
            e.file_name().to_string_lossy().into_owned(),
            std::fs::read(e.path()).unwrap(),
        );
    }
    for (name, bytes) in &mut all {
        let Ok(v) = serde_json::from_slice::<Value>(bytes) else {
            continue;
        };
        let Some(own) = v["outputs"]["report"].as_str() else {
            continue;
        };
        let folder = own.strip_suffix(name.as_str()).unwrap();
        let sign = serde_json::to_string(folder).unwrap();
        let text = String::from_utf8(bytes.clone()).unwrap();
        *bytes = text.replace(sign.trim_matches('"'), "<out>").into_bytes();
    }
    all
}

/// A project with a server on it; its runner is ended on drop.
struct Place {
    dir: PathBuf,
    c: Mcp,
}

impl Place {
    fn new(name: &str) -> Place {
        let dir = scratch(name).join("proj");
        Project::create(&dir, name, "test").unwrap();
        std::fs::create_dir_all(dir.join("cases")).unwrap();
        let d = dir.to_string_lossy().to_string();
        let c = Mcp::start(&["--project", &d, "--root", &d]);
        Place { dir, c }
    }

    fn start(&mut self, name: &str, text: &str) -> PathBuf {
        let case = format!("cases/{name}.toml");
        std::fs::write(self.dir.join(&case), text).unwrap();
        let r = self.c.call("start_run", json!({"case": case, "reason": "ADR 1605"}));
        assert_eq!(r["isError"], false, "{name}: {r}");
        let id = r["structuredContent"]["run"].as_str().unwrap();
        self.dir.join("runs").join(id)
    }

    fn wait(&mut self, run: &Path) -> String {
        let id = run.file_name().unwrap().to_string_lossy().into_owned();
        let t0 = Instant::now();
        while t0.elapsed() < Duration::from_secs(180) {
            let w = self.c.call("wait_run", json!({"run": id, "timeout_s": 10}));
            let w = &w["structuredContent"];
            if w["terminal"] == true {
                return w["state"].as_str().unwrap().to_string();
            }
        }
        "no end".into()
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let exe = binaries().with_file_name(format!("rcfd-runner{}", std::env::consts::EXE_SUFFIX));
        let _ = rcfd_runner::client::Client::new(&self.dir, &exe).shutdown(Duration::from_secs(10));
    }
}

#[test]
fn p1_a_project_run_of_every_analysis() {
    let mut p = Place::new("f1472");
    let rcfd = binaries().with_file_name(format!("rcfd{}", std::env::consts::EXE_SUFFIX));
    let (mut bad, mut n) = (Vec::new(), 0);
    for (name, text) in cases() {
        let run = p.start(name, &text);
        let state = p.wait(&run);
        let records = run.join("run.json").is_file() && run.join("case.snapshot").is_file();
        let own = p.dir.join(format!("own-{name}"));
        let case = p.dir.join(format!("cases/{name}.toml"));
        let o = Command::new(&rcfd)
            .arg("solid")
            .arg(&case)
            .arg("--out")
            .arg(&own)
            .output()
            .unwrap();
        if !o.status.success() {
            bad.push(format!("{name}: rcfd solid: {}", String::from_utf8_lossy(&o.stderr)));
        }
        let (want, got) = (files(&own), files(&run.join("output")));
        let ok = o.status.success() && state == "finished" && records && want == got && !got.is_empty();
        println!(
            "P1 {name}: {state}, records {records}, files {:?}, equal {}",
            got.keys(),
            want == got
        );
        if !ok && o.status.success() {
            let log = std::fs::read_to_string(run.join("status.json")).unwrap_or_default();
            bad.push(format!(
                "{name}: {state}, {:?} for {:?}: {log}",
                got.keys(),
                want.keys()
            ));
        }
        if let Some(part) = got.get("part.cms") {
            std::fs::write(p.dir.join("cases/part.cms"), part).unwrap();
        }
        n += 1;
    }
    println!("P1: {} of {n}", n - bad.len());
    assert!(bad.is_empty(), "P1: {bad:#?}");
}

#[test]
fn c3_cancel_run_ends_a_solve() {
    let mut p = Place::new("f1472-cancel");
    // some seconds of Newton steps
    let run = p.start("long", &block(12, &[TIP, "[nonlinear]\nsteps = 20\n"]));
    let t0 = Instant::now();
    while !run.join("solver-status.jsonl").exists() && t0.elapsed() < Duration::from_secs(60) {
        std::thread::sleep(Duration::from_millis(10));
    }
    std::thread::sleep(Duration::from_millis(500));
    let id = run.file_name().unwrap().to_string_lossy().into_owned();
    let r = p.c.call("cancel_run", json!({"run": id}));
    let asked = Instant::now();
    let state = p.wait(&run);
    let left = files(&run.join("output"));
    println!(
        "C3: {}, {state} after {} ms, files {:?}",
        r["isError"],
        asked.elapsed().as_millis(),
        left.keys()
    );
    println!(
        "C3: {}",
        std::fs::read_to_string(run.join("status.json")).unwrap_or_default()
    );
    assert!(state == "cancelled" && left.is_empty(), "C3");
}
