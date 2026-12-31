//! F-1680 (ADR 1764): `rcfd solid --check` says the memory of a case with contacts and a preload. A: the peak of a run against
//! it; B: how often the bodies are condensed against the log of the run; C: small cases with and without a joint; E: the
//! memory limit just below and just above it. Every number is printed.

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const EXE: &str = env!("CARGO_BIN_EXE_rcfd");
const CONDENSE: &str = "[contact_solver]\ncondense = \"on\"\n\n";
const CONTACT: &str = "[contacts.c]\nsurfaces = [\"low.ymax\", \"up.ymin\"]\ninterference = 1.0e-6\n\n";
const SCREW: &str = "[preloads.p]\nelement_set = \"low.all\"\norigin = [0.2, 0.0, 0.0]\nnormal = [1.0, 0.0, 0.0]\n\
                     force = 2.0e4\n\n[constraints.end]\nset = \"low.xmax\"\ncomponents = [\"x\"]\n\n";
const PUSH: &str = "[loads.push]\nkind = \"traction\"\nset = \"low.xmax\"\ntraction = [3.0e6, 0.0, 0.0]\n\n";
const STATES: &str = "[fatigue]\nfrequency = 1.0\nfatigue_strength = 9.0e8\nfatigue_exponent = -0.09\n\
                      ultimate_strength = 1.2e9\ndesign_life = 1.0e6\n\n[fatigue.states]\nhot = [\"push\", \"temperature\"]\n\
                      rest = []\n\n";
const FLAT: &str = "expansion = [1.2e-5]\n";
const EXPANSION: &str = "temperatures = [290.0, 400.0]\nexpansion = [1.2e-5, 1.5e-5]\n";
const STIFFNESS: &str =
    "temperatures = [290.0, 400.0]\nyoungs_modulus = [2.0e11, 1.4e11]\nexpansion = [1.2e-5, 1.5e-5]\n";

/// Two boxes one on the other, the upper one a cell coarser along the joint, held at three planes and at the top.
fn boxes(element: &str, divisions: [usize; 3]) -> String {
    let [i, j, k] = divisions;
    let body = |name: &str, y: f64, divisions: [usize; 3]| {
        format!(
            "[bodies.{name}]\nelement = \"{element}\"\norigin = [0.0, {y:?}, 0.0]\nlengths = [0.4, 0.05, 0.1]\n\
             divisions = {divisions:?}\n\n[materials.{name}]\nelement_set = \"{name}.all\"\nyoungs_modulus = 2.0e11\n\
             poisson_ratio = 0.3\n\n"
        )
    };
    let plane = |name: &str, axis: usize, at: f64| {
        let (mut low, mut high) = ([-9.0; 3], [9.0; 3]);
        (low[axis], high[axis]) = (at - 1e-5, at + 1e-5);
        let c = ["x", "y", "z"][axis];
        format!(
            "[node_sets.{name}]\nbox_min = {low:?}\nbox_max = {high:?}\n\n[constraints.{name}]\nset = \"{name}\"\n\
             components = [\"{c}\"]\n\n"
        )
    };
    body("low", 0.0, divisions)
        + &body("up", 0.05, [i - 1, j, k - 1])
        + &plane("left", 0, 0.0)
        + &plane("bottom", 1, 0.0)
        + &plane("side", 2, 0.0)
        + &plane("top", 1, 0.1)
}

/// A heat solution across the joint, both materials with `columns`.
fn heat(columns: &str) -> String {
    let conductivity = if columns == FLAT { "[40.0]" } else { "[40.0, 30.0]" };
    let of = |m| format!("[temperature.materials.{m}]\n{columns}conductivity = {conductivity}\n\n");
    let end = |name, surface, t: f64| {
        format!("[temperature.boundaries.{name}]\nsurface = \"{surface}\"\ntemperature = {t:?}\n\n")
    };
    "[temperature]\nreference = 300.0\n\n".to_string()
        + &of("low")
        + &of("up")
        + &end("a", "low.xmin", 350.0)
        + &end("b", "up.xmax", 380.0)
        + "[temperature.contacts.j]\nsurfaces = [\"low.ymax\", \"up.ymin\"]\nresistance = 1.0e-4\n\n"
}

fn file(tag: &str, text: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1680").join(tag);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("case.toml");
    std::fs::write(&file, format!("{text}[output]\nreport = \"r.json\"\n")).unwrap();
    file
}

fn solid(file: &Path, more: &[&str]) -> Output {
    Command::new(EXE).arg("solid").arg(file).args(more).output().unwrap()
}

fn said(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn check(file: &Path) -> Value {
    let o = solid(file, &["--check", "--json"]);
    serde_json::from_slice(&o.stdout).unwrap_or_else(|e| panic!("{e}: {}{}", said(&o.stdout), said(&o.stderr)))
}

/// The largest memory of a run of `file`, bytes, as the system says it, and what the run wrote on its error stream.
fn peak(file: &Path) -> (u64, String) {
    let errors = file.with_file_name("err.txt");
    let mut run = Command::new(EXE)
        .arg("solid")
        .arg(file)
        .stdout(Stdio::null())
        .stderr(std::fs::File::create(&errors).unwrap())
        .spawn()
        .unwrap();
    let id = run.id();
    let most = if cfg!(windows) {
        let ask = format!(
            "$p=[Diagnostics.Process]::GetProcessById({id}); $m=[long]0; while(!$p.HasExited){{$p.Refresh(); \
             $m=[Math]::Max($m,$p.PeakWorkingSet64); [Threading.Thread]::Sleep(5)}}; $m"
        );
        let args = ["-NoProfile", "-NonInteractive", "-Command", &ask];
        let o = Command::new("powershell").args(args).output().unwrap();
        said(&o.stdout)
            .trim()
            .parse()
            .unwrap_or_else(|_| panic!("{}", said(&o.stderr)))
    } else {
        let mut most = 0;
        while let Ok(s) = std::fs::read_to_string(format!("/proc/{id}/status")) {
            let line = s.lines().find_map(|l| l.strip_prefix("VmHWM:"));
            // a process that has ended keeps its entry without this line
            let Some(kb) = line.and_then(|l| l.trim().strip_suffix("kB")?.trim().parse::<u64>().ok()) else {
                break;
            };
            most = most.max(1024 * kb);
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        most
    };
    let ended = run.wait().unwrap();
    let log = std::fs::read_to_string(&errors).unwrap();
    assert!(ended.success(), "{log}");
    (most, log)
}

#[test]
fn a_the_peak_of_a_joint_against_the_estimate() {
    let mut missed = Vec::new();
    for (name, more) in [("plain", ""), ("condensed", CONDENSE)] {
        let text = boxes("tet10", [12, 5, 7]) + CONTACT + PUSH + SCREW + &heat(STIFFNESS) + more;
        let file = file(&format!("a-{name}"), &text);
        let told = &check(&file)["estimate"];
        let estimate = told["memory_bytes"].as_u64().unwrap();
        let [least, highest] = [0, 1].map(|k| told["memory_range_bytes"][k].as_u64().unwrap());
        let most = peak(&file).0;
        let ratio = most as f64 / estimate as f64;
        println!("A {name}: {most} bytes for {estimate}, {ratio:.3} (0.5 to 1.5), told {least} to {highest}");
        assert!(most >= 300_000_000, "{name}: too small to judge");
        // the second: check G of ADR 1764
        if !(0.5..=1.5).contains(&ratio) || !(least..=highest).contains(&most) {
            missed.push(name);
        }
    }
    assert!(missed.is_empty(), "{missed:?}");
}

#[test]
fn b_the_condensations_are_those_of_the_run() {
    let start = || boxes("tet4", [6, 3, 4]) + CONTACT + PUSH + CONDENSE;
    let mut missed = Vec::new();
    for (name, text, want) in [
        ("plain", start(), 1),
        ("screw", start() + SCREW, 1),
        ("screw_constant", start() + SCREW + &heat(FLAT), 1),
        ("screw_expansion", start() + SCREW + &heat(EXPANSION), 1),
        ("screw_stiffness", start() + SCREW + &heat(STIFFNESS), 2),
        ("stiffness", start() + &heat(STIFFNESS), 1),
        ("states", start() + &heat(STIFFNESS) + STATES, 2),
        ("states_expansion", start() + &heat(EXPANSION) + STATES, 1),
        ("states_screw", start() + SCREW + &heat(STIFFNESS) + STATES, 3),
    ] {
        let file = file(&format!("b-{name}"), &text);
        let v = check(&file);
        let told = &v["estimate"]["condensations"];
        let log = said(&solid(&file, &[]).stderr);
        let made = log.lines().filter(|l| l.contains("bodies condensed in")).count();
        println!("B {name}: {told} said, {made} made, {want} expected");
        let why = v["estimate"]["condensed_again"].is_string();
        let line = log.contains("the bodies are condensed more than once");
        if *told != made || made != want || why != (want > 1) || line != (want > 1) {
            missed.push(name);
        }
    }
    assert!(missed.is_empty(), "{missed:?}");
}

#[test]
fn c_small_cases() {
    let start = || boxes("tet4", [6, 3, 4]) + PUSH;
    for (name, text) in [
        ("contact", start() + CONTACT),
        ("screw", start() + SCREW),
        ("both", start() + CONTACT + SCREW),
    ] {
        let file = file(&format!("c-{name}"), &text);
        let v = check(&file);
        println!("C {name}: {}", v["estimate"]);
        assert!(v["estimate"]["memory_bytes"].as_u64().unwrap() > 0, "{name}");
        assert!(
            v["estimate"]["seconds"].is_null() && v["estimate"]["why"].is_string(),
            "{name}"
        );
        let o = said(&solid(&file, &["--check"]).stdout);
        assert!(o.lines().count() == 2 && o.contains("GB of memory"), "{name}: {o}");
        // no run with preloads alone was measured
        assert_eq!(o.contains("measured runs of this kind"), name != "screw", "{name}: {o}");
    }
    let file = file("c-none", &start());
    assert!(check(&file).get("estimate").is_none());
    let o = said(&solid(&file, &["--check"]).stdout);
    assert_eq!(o.lines().count(), 1, "{o}");
}

#[test]
fn e_the_limit_beside_the_estimate() {
    let file = file(
        "e",
        &(boxes("tet4", [6, 3, 4]) + CONTACT + PUSH + SCREW + &heat(STIFFNESS) + CONDENSE),
    );
    let estimate = check(&file)["estimate"]["memory_bytes"].as_u64().unwrap();
    // the low end of the measured range with `condense`, ADR 1764 D5 and D6
    let least = estimate * 6 / 10;
    let [refused, close, above] =
        [least / 1_000_000 - 1, estimate / 1_000_000, estimate / 1_000_000 + 1].map(|n| format!("{n}MB"));
    for args in [
        vec!["--max-memory", &refused],
        vec!["--check", "--max-memory", &refused],
    ] {
        let o = solid(&file, &args);
        println!("E {args:?}: {}", said(&o.stderr));
        assert_eq!(o.status.code(), Some(9), "{args:?}");
        assert!(said(&o.stderr).contains("does not start"), "{args:?}");
        assert!(!said(&o.stderr).contains("condensed in"), "it has started");
    }
    let o = solid(&file, &["--check", "--json", "--max-memory", &close]);
    println!("E close: {}", said(&o.stderr));
    assert_eq!(o.status.code(), Some(0), "{}{}", said(&o.stdout), said(&o.stderr));
    assert!(said(&o.stderr).contains("it may fit") && said(&o.stdout).contains("it may fit"));
    // the watch keeps some room below the limit and may end so small a run (ADR 1750 D3)
    let o = solid(&file, &["--max-memory", &close]);
    let log = said(&o.stderr);
    println!("E close, run: {:?} {log}", o.status.code());
    assert!(matches!(o.status.code(), Some(0 | 9)), "{log}");
    assert!(log.contains("it may fit") && !log.contains("does not start"), "{log}");
    let o = solid(&file, &["--check", "--max-memory", &above]);
    assert_eq!(o.status.code(), Some(0), "{}{}", said(&o.stdout), said(&o.stderr));
    assert!(!said(&o.stderr).contains("it may fit"));
}

/// Check I of ADR 1764: the refusal names the range and a limit, and with that limit the case may start.
#[test]
fn i_the_refusal_names_a_limit_that_is_enough() {
    let file = file("i", &(boxes("tet10", [8, 4, 5]) + CONTACT + PUSH + CONDENSE));
    let told = check(&file)["estimate"].clone();
    let least = told["memory_range_bytes"][0].as_u64().unwrap();
    let below = format!("{}MB", least / 1_000_000 - 1);
    let o = solid(&file, &["--check", "--max-memory", &below]);
    let m = said(&o.stderr);
    println!("I {below}: {m}");
    assert_eq!(o.status.code(), Some(9), "{m}");
    assert!(m.contains("measured runs of this kind"), "{m}");
    let (_, after) = m.split_once("a memory limit of ").unwrap();
    let limit = after.split(" or more").next().unwrap().replace(' ', "");
    let o = solid(&file, &["--check", "--max-memory", &limit]);
    println!("I {limit}: {}", said(&o.stderr));
    assert_eq!(o.status.code(), Some(0), "{limit}: {}", said(&o.stderr));
}

/// Check J of ADR 1764: the told range over the estimate, by the cells and `condense`.
#[test]
fn j_the_range_by_the_kind_of_cell() {
    let mut missed = Vec::new();
    for (cells, condense, want) in [
        ("tet4", "", [1.0, 1.5]),
        ("tet4", CONDENSE, [0.6, 1.0]),
        ("hex8", CONDENSE, [0.6, 1.0]),
        ("tet10", "", [1.0, 1.5]),
        ("tet10", CONDENSE, [0.5, 1.0]),
    ] {
        let file = file("j", &(boxes(cells, [4, 2, 3]) + CONTACT + PUSH + condense));
        let told = check(&file)["estimate"].clone();
        let estimate = told["memory_bytes"].as_u64().unwrap() as f64;
        let range = [0, 1].map(|k| told["memory_range_bytes"][k].as_u64().unwrap() as f64 / estimate);
        println!("J {cells} {condense:?}: {range:?}, {want:?} expected");
        // whole bytes
        if (0..2).any(|k| (range[k] - want[k]).abs() > 1e-5) {
            missed.push((cells, condense));
        }
    }
    assert!(missed.is_empty(), "{missed:?}");
}

/// Diagnosis only, not for main: checks H and H2 of ADR 1764, five shapes not looked at before.
#[test]
fn h_new_shapes_of_ten_node_cells() {
    let mut out = Vec::new();
    for (lengths, size) in [
        ([0.2, 0.12, 0.2], [9, 6, 9]),
        ([0.8, 0.04, 0.06], [30, 3, 5]),
        ([0.3, 0.03, 0.3], [12, 2, 12]),
        ([0.3, 0.15, 0.25], [12, 7, 10]),
        ([0.3, 0.15, 0.25], [16, 9, 13]),
    ] {
        let [l, h, _] = lengths;
        let body = boxes("tet10", size)
            .replace("lengths = [0.4, 0.05, 0.1]", &format!("lengths = {lengths:?}"))
            .replace("origin = [0.0, 0.05, 0.0]", &format!("origin = [0.0, {h:?}, 0.0]"))
            .replace(
                &format!(
                    "box_min = [-9.0, {:?}, -9.0]\nbox_max = [9.0, {:?}, 9.0]",
                    0.1 - 1e-5,
                    0.1 + 1e-5
                ),
                &format!(
                    "box_min = [-9.0, {:?}, -9.0]\nbox_max = [9.0, {:?}, 9.0]",
                    2.0 * h - 1e-5,
                    2.0 * h + 1e-5
                ),
            );
        let screw = SCREW.replace("origin = [0.2,", &format!("origin = [{:?},", l / 2.0));
        assert!(body.contains(&format!("{:?}", 2.0 * h + 1e-5)) && screw.contains(&format!("[{:?},", l / 2.0)));
        let mut kinds = vec![("contact", String::new()), ("all", screw + &heat(STIFFNESS))];
        kinds.push(("states", heat(STIFFNESS) + STATES));
        for (kind, more) in kinds {
            let name = format!("{size:?} {kind}");
            let file = file("h", &(body.clone() + CONTACT + PUSH + &more + CONDENSE));
            let v = check(&file);
            let told = &v["estimate"];
            let Some(estimate) = told["memory_bytes"].as_u64() else {
                println!("H {name}: no estimate, {v}");
                out.push((name, 0.0));
                continue;
            };
            let most = std::panic::catch_unwind(|| peak(&file).0).unwrap_or(0);
            let ratio = most as f64 / estimate as f64;
            println!(
                "H {name}: {} unknowns, estimate {} MB, peak {} MB, {ratio:.3}, told {}",
                told["factorisations"][0]["unknowns"],
                estimate / 1_000_000,
                most / 1_000_000,
                told["memory_range_bytes"]
            );
            out.push((name, ratio));
        }
    }
    panic!("only the output is wanted: {out:.3?}");
}
