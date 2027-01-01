//! F-1632 (ADR 1713), check H: `rcfd solid --check` says what a case above the limits costs, and nothing of a small one.
//! C and D (ignored: two runs of about a minute each, alone on a Linux machine) hold the estimate against the run.

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const STATIC: &str = "[loads.tip]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [0.0, 0.0, -1.0e5]\n";

fn case(tag: &str, element: &str, divisions: [usize; 3], tail: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("f1632-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let [a, b, c] = divisions;
    let text = format!(
        "[mesh]\nelement = \"{element}\"\nlengths = [{a}.0, {b}.0, {c}.0]\ndivisions = [{a}, {b}, {c}]\n\n\
         [materials.steel]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\ndensity = 7850.0\n\n\
         [constraints.root]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n{tail}"
    );
    let path = dir.join("case.toml");
    std::fs::write(&path, text).unwrap();
    path
}

fn rcfd(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rcfd")).args(args).output().unwrap()
}

fn check(case: &Path) -> Value {
    let o = rcfd(&["solid", case.to_str().unwrap(), "--check", "--json"]);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    serde_json::from_slice(&o.stdout).unwrap()
}

#[test]
fn h_a_small_case_is_as_before() {
    let path = case("small", "hex8", [4, 2, 2], STATIC);
    let v = check(&path);
    let keys: Vec<&String> = v.as_object().unwrap().keys().collect();
    assert!(!keys.iter().any(|k| *k == "estimate"), "{v}");
    let o = rcfd(&["solid", path.to_str().unwrap(), "--check"]);
    assert_eq!(String::from_utf8_lossy(&o.stdout).lines().count(), 1);
    assert!(o.stderr.is_empty());
}

#[test]
fn h_a_large_case_says_its_cost() {
    let path = case("large", "hex8", [30, 30, 30], STATIC);
    let v = check(&path);
    let e = &v["estimate"];
    println!("{e}");
    assert!(e["memory_bytes"].as_u64().unwrap() >= 1_000_000_000);
    for k in ["free_memory_bytes", "seconds", "factorisations", "warning"] {
        assert!(e.get(k).is_some(), "{k}: {e}");
    }
    assert!(e["seconds"].as_f64().unwrap() > 0.0);
    assert_eq!(e["factorisations"].as_array().unwrap().len(), 1);
    let o = rcfd(&["solid", path.to_str().unwrap(), "--check"]);
    let text = String::from_utf8_lossy(&o.stdout).into_owned();
    println!("{text}");
    assert_eq!(text.lines().count(), 2);
    assert!(text.lines().nth(1).unwrap().contains("GB of memory"));
}

/// The largest resident size of the process `pid` so far, bytes.
#[cfg(target_os = "linux")]
fn peak(pid: u32) -> Option<u64> {
    let text = std::fs::read_to_string(format!("/proc/{pid}/status")).ok()?;
    let line = text.lines().find(|l| l.starts_with("VmHWM:"))?;
    Some(line.split_whitespace().nth(1)?.parse::<u64>().ok()? * 1024)
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "two runs of about a minute each, alone on the machine"]
fn c_d_the_run_takes_what_the_estimate_says() {
    let fatigue = "[loads.mean]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [0.0, 0.0, -1.0e3]\n\n\
        [loads.alternating]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [0.0, 0.0, -1.0e3]\n\n\
        [fatigue]\nmean_loads = [\"mean\"]\nalternating_loads = [\"alternating\"]\nfrequency = 0.01\n\
        fatigue_strength = 9.0e8\nfatigue_exponent = -0.09\nmean_stress = \"goodman\"\nultimate_strength = 6.0e8\n\
        equivalent = \"von_mises\"\n";
    let mut failed = Vec::new();
    for (tag, tail) in [("static", STATIC), ("fatigue", fatigue)] {
        let path = case(tag, "tet10", [30, 9, 9], tail);
        let e = check(&path)["estimate"].clone();
        let t0 = std::time::Instant::now();
        let mut run = Command::new(env!("CARGO_BIN_EXE_rcfd"))
            .args(["solid", path.to_str().unwrap()])
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let mut most = 0;
        let status = loop {
            most = most.max(peak(run.id()).unwrap_or(0));
            if let Some(s) = run.try_wait().unwrap() {
                break s;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        };
        let took = t0.elapsed().as_secs_f64();
        assert!(status.success(), "{tag}");
        let (bytes, seconds) = (e["memory_bytes"].as_f64().unwrap(), e["seconds"].as_f64().unwrap());
        let (c, d) = (most as f64 / bytes, took / seconds);
        println!(
            "{tag}: {most} bytes, {c:.3} of the estimate; {took:.1} s, {d:.3} of the estimate {seconds:.1} s; {e}"
        );
        assert!(
            e["factorisations"][0]["bytes"].as_u64().unwrap() >= 1_000_000_000,
            "{tag}"
        );
        if !(0.5..=1.5).contains(&c) {
            failed.push(format!("C {tag}: {c}"));
        }
        if !(0.5..=2.0).contains(&d) {
            failed.push(format!("D {tag}: {d}"));
        }
    }
    assert!(failed.is_empty(), "{failed:?}");
}
