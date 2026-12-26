//! F-1460 (ADR 1597): cases that run but are wrong, each beside its right counterpart (`wrong_setups_f1460/<part>/<name>/`): what
//! `validate_case`, the start of the run and its end say of the wrong one and not of the right one, and whether that names the
//! mistake (`expected.json`). The findings are printed with `--nocapture`.

use rcfd_api::case::Case;
use rcfd_api::rules::setup_diagnostics;
use rcfd_api::rules::SimFacts;
use rcfd_api::runctl::{drive, RunOptions};
use rcfd_api::sim::Simulation;
use rcfd_api::solid_case::{self, SolidCase, SolidOutcome};
use rcfd_api::validate_case::{validate, Input};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// One sentence of the engine.
#[derive(Debug, Clone)]
struct Finding {
    /// `validate`, `start` or `end`.
    place: &'static str,
    severity: String,
    code: String,
    path: String,
    message: String,
}

impl Finding {
    /// Said of both files of a pair: the same code and path and the same words, numbers apart.
    fn same(&self, other: &Finding) -> bool {
        let words = |f: &Finding| -> String {
            (f.message.chars())
                .filter(|c| !c.is_ascii_digit() && !"+-.e".contains(*c))
                .collect()
        };
        (&self.code, &self.path) == (&other.code, &other.path) && (!self.code.is_empty() || words(self) == words(other))
    }
}

/// What the engine says of a file, and the numbers it gives.
#[derive(Debug, Default)]
struct Said {
    findings: Vec<Finding>,
    numbers: String,
}

struct Pair {
    name: String,
    solid: bool,
    /// Words, in lower case, of which one must be in the path or the message of a finding that names the mistake.
    named: Vec<String>,
    folder: PathBuf,
}

fn pairs(part: &str) -> Vec<Pair> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/wrong_setups_f1460");
    let list: Vec<Value> = serde_json::from_str(&std::fs::read_to_string(root.join("expected.json")).unwrap()).unwrap();
    (list.iter())
        .filter(|v| v["part"] == part)
        .map(|v| {
            let name = v["name"].as_str().unwrap().to_string();
            Pair {
                solid: v["solid"] == true,
                named: serde_json::from_value(v["named"].clone()).unwrap(),
                folder: root.join(part).join(&name),
                name,
            }
        })
        .collect()
}

fn flow(text: &str, folder: &Path) -> Said {
    let mut said = Said::default();
    let mut refused = |place, d: Vec<rcfd_api::case::Diagnostic>| {
        (d.into_iter()).for_each(|d| said.findings.push(finding(place, "error", "", &d.path, &d.message)))
    };
    let case = match Case::parse_toml_in(text, folder) {
        Ok(c) => c,
        Err(e) => {
            refused("start", e);
            return said;
        }
    };
    let sim = match Simulation::new(&case) {
        Ok(s) => s,
        Err(e) => {
            refused("start", e);
            return said;
        }
    };
    let quality = rcfd_mesh::quality::check_mesh(&sim.geom.mesh);
    for d in setup_diagnostics(&case, &SimFacts::of(&sim), &sim.geom.mesh, &quality) {
        (said.findings).push(finding("start", d.severity.name(), &d.id, &d.path, &d.message));
    }
    let sim = Mutex::new(sim);
    let mut events = Vec::new();
    let end = drive(&sim, &RunOptions::default(), &|| false, &mut |e| {
        if e["event"] == "warning" {
            events.push(e.clone());
        }
    });
    for e in events {
        let of = |k: &str| e[k].as_str().unwrap_or_default().to_string();
        (said.findings).push(finding("end", "warning", &of("rule"), &of("path"), &of("message")));
    }
    if let Some(r) = &end.turbulence_runaway {
        (said.findings).push(finding("end", "warning", "runaway", "", &r.to_json().to_string()));
    }
    if !matches!(end.state, "converged" | "finished") {
        let severity = if matches!(end.state, "diverged" | "failed") {
            "error"
        } else {
            "warning"
        };
        (said.findings).push(finding("end", severity, end.state, "", &end.reason));
    }
    let sim = sim.into_inner().unwrap_or_else(|e| e.into_inner());
    let range = |f: &str| {
        let v = sim.field(f).unwrap_or_default();
        let (low, high) = v
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), x| (a.min(*x), b.max(*x)));
        format!("{f} {low:.4e} to {high:.4e}")
    };
    said.numbers = format!(
        "{} after {}: {}, {}",
        end.state,
        end.iterations,
        range("ux"),
        range("p")
    );
    said
}

fn solid(text: &str, folder: &Path) -> Said {
    let mut said = Said::default();
    let run = SolidCase::parse_toml_in(text, folder)
        .and_then(|c| c.build())
        .map_err(|e| ("start", e))
        .and_then(|s| solid_case::run(s).map_err(|e| ("end", e)));
    match run {
        Err((place, list)) => {
            for d in list {
                said.findings.push(finding(place, "error", "", &d.path, &d.message));
            }
        }
        Ok(r) => {
            said.numbers = match &r.outcome {
                SolidOutcome::Static { .. } => format!("{} {}", r.report["displacement"], r.report["stress"]),
                SolidOutcome::Modal(_) => r.report["frequencies"].to_string(),
            };
            for w in r.report["warnings"].as_array().into_iter().flatten() {
                (said.findings).push(finding("end", "warning", "", "", &w.to_string()));
            }
        }
    }
    said
}

fn finding(place: &'static str, severity: &str, code: &str, path: &str, message: &str) -> Finding {
    Finding {
        place,
        severity: severity.into(),
        code: code.into(),
        path: path.into(),
        message: message.into(),
    }
}

/// All that the engine says of a file. A code that `validate_case` gave counts there, not again at the start.
fn said(pair: &Pair, which: &str) -> Said {
    let text = std::fs::read_to_string(pair.folder.join(format!("{which}.toml"))).unwrap();
    let report = validate(&Input {
        text: &text,
        is_json: false,
        solid: pair.solid,
        base_dir: &pair.folder,
        root: &pair.folder,
        confine: &|_, _| Ok(()),
    });
    let of = |d: &Value, k: &str| d[k].as_str().unwrap_or_default().to_string();
    let mut all: Vec<Finding> = (report.diagnostics.iter())
        .map(|d| {
            finding(
                "validate",
                &of(d, "severity"),
                &of(d, "code"),
                &of(d, "path"),
                &of(d, "message"),
            )
        })
        .collect();
    let ran = if pair.solid {
        solid(&text, &pair.folder)
    } else {
        flow(&text, &pair.folder)
    };
    all.extend(ran.findings);
    let mut findings: Vec<Finding> = Vec::new();
    for f in all {
        if !findings.iter().any(|g| g.same(&f) || g.message == f.message) {
            findings.push(f);
        }
    }
    Said {
        findings,
        numbers: ran.numbers,
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Class {
    Named,
    Noticed,
    Silent,
}

/// Prints a pair and gives its class and the errors of the right file.
fn judge(pair: &Pair) -> (Class, Vec<Finding>) {
    let [right, wrong] = ["right", "wrong"].map(|w| said(pair, w));
    println!(
        "== {}\n   right: {}\n   wrong: {}",
        pair.name, right.numbers, wrong.numbers
    );
    for f in &right.findings {
        println!(
            "   right says [{} {} {}] {}: {}",
            f.place, f.severity, f.code, f.path, f.message
        );
    }
    let mut class = Class::Silent;
    // information is not a warning of a mistake
    let speaks = |f: &&Finding| f.severity != "info" && !right.findings.iter().any(|r| r.same(f));
    for f in wrong.findings.iter().filter(speaks) {
        let all = format!("{} {}", f.path, f.message).to_lowercase();
        let named = pair.named.iter().any(|w| all.contains(w.as_str()));
        if named {
            class = Class::Named;
        } else if class == Class::Silent {
            class = Class::Noticed;
        }
        let mark = if named { "NAMES" } else { "says" };
        println!(
            "   wrong {mark} [{} {} {}] {}: {}",
            f.place, f.severity, f.code, f.path, f.message
        );
    }
    println!("   -> {class:?}");
    (
        class,
        right.findings.into_iter().filter(|f| f.severity == "error").collect(),
    )
}

fn part(name: &str) -> Vec<(String, Class)> {
    let mut errors = Vec::new();
    let mut classes = Vec::new();
    for pair in pairs(name) {
        let (class, wrong) = judge(&pair);
        errors.extend(
            wrong
                .into_iter()
                .map(|e| format!("{}: {}: {}", pair.name, e.path, e.message)),
        );
        classes.push((pair.name, class));
    }
    let count = |c: Class| classes.iter().filter(|x| x.1 == c).count();
    println!(
        "{name}: {} named, {} noticed, {} silent of {}",
        count(Class::Named),
        count(Class::Noticed),
        count(Class::Silent),
        classes.len()
    );
    assert!(errors.is_empty(), "right files with an error: {errors:#?}");
    classes
}

#[test]
fn r_the_part_to_work_on() {
    let classes = part("work");
    assert_eq!(classes.len(), 13);
    // the rules of ADR 1597: SV315, SV316, SV317, SD103
    for name in [
        "wall_for_outlet",
        "oblique_symmetry",
        "fan_turns_backwards",
        "solid_density_in_g_per_cm3",
    ] {
        assert!(classes.contains(&(name.into(), Class::Named)), "{name}: {classes:?}");
    }
}

/// The new rules say nothing of the shipped cases.
#[test]
fn w_quiet_on_the_shipped_cases() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let folder = |p: &Path| -> Vec<PathBuf> {
        let entries = std::fs::read_dir(p).unwrap().map(|e| e.unwrap().path());
        entries.collect()
    };
    let places = folder(&root.join("cases")).into_iter().chain(
        folder(&root.join("example-projects"))
            .into_iter()
            .map(|p| p.join("cases")),
    );
    let mut read = 0;
    for file in places.filter(|p| p.is_dir()).flat_map(|p| folder(&p)) {
        if file.extension().is_none_or(|e| e != "toml") {
            continue;
        }
        let text = std::fs::read_to_string(&file).unwrap();
        let built = Case::parse_toml_in(&text, file.parent().unwrap()).and_then(|c| Simulation::new(&c));
        let Ok(sim) = built else {
            println!("not built (its mesh is not here): {}", file.display());
            continue;
        };
        read += 1;
        assert!(
            sim.setup_slips().is_empty(),
            "{}: {:?}",
            file.display(),
            sim.setup_slips()
        );
    }
    println!("{read} shipped cases read");
    assert!(read >= 15, "{read}");
}

/// Before the held-back part is run for its share: every right file is accepted, and what refuses a wrong one for its form.
#[test]
#[ignore = "run once, before the held-back part: prints refusals only (ADR 1597)"]
fn form_of_the_held_back_files() {
    for pair in pairs("held") {
        for which in ["right", "wrong"] {
            let text = std::fs::read_to_string(pair.folder.join(format!("{which}.toml"))).unwrap();
            let refused = if pair.solid {
                (SolidCase::parse_toml_in(&text, &pair.folder).and_then(|c| c.build())).err()
            } else {
                (Case::parse_toml_in(&text, &pair.folder).and_then(|c| Simulation::new(&c))).err()
            };
            println!("{} {which}: {refused:?}", pair.name);
            assert!(which == "wrong" || refused.is_none(), "{}: {refused:?}", pair.name);
        }
    }
}

#[test]
#[ignore = "run once, after the repairs (ADR 1597)"]
fn h_the_part_held_back() {
    assert_eq!(part("held").len(), 9);
}
