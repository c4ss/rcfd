//! F-1771 (ADR 1827, amendment 4): the memory that `rcfd solid` tells for bodies that are condensed, and its lines before and
//! after every run. M1 to M3: the peak of a run against what it told; M5: `condense = "auto"` and its estimate take the same
//! way; M6: the two lines and `cost`; M8: two short runs say the same. Every number is printed.

use rcfd_api::solid_case::cost::say_took;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const EXE: &str = env!("CARGO_BIN_EXE_rcfd");
const CONTACT: &str = "[contacts.c]\nsurfaces = [\"low.ymax\", \"up.ymin\"]\ninterference = 1.0e-6\n\n";
const PUSH: &str = "[loads.push]\nkind = \"traction\"\nset = \"low.xmax\"\ntraction = [3.0e6, 0.0, 0.0]\n\n";

/// Two boxes one on the other, the upper one a cell coarser along the joint, held at three planes and at the top; `way`: of
/// `condense`.
fn boxes(element: &str, divisions: [usize; 3], way: &str) -> String {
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
        + CONTACT
        + PUSH
        + &format!("[contact_solver]\ncondense = \"{way}\"\n\n")
}

fn file(tag: &str, text: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1771").join(tag);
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

fn reply(file: &Path, more: &[&str]) -> (Value, String) {
    let o = solid(file, more);
    let v = serde_json::from_slice(&o.stdout);
    let v = v.unwrap_or_else(|e| panic!("{e}: {}{}", said(&o.stdout), said(&o.stderr)));
    (v, said(&o.stderr))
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

/// The peak of a run of two boxes with condensed bodies, in the range that its check told and within `limits` of it.
fn judged(row: &str, element: &str, divisions: [usize; 3], unknowns: [u64; 2], limits: [f64; 2]) {
    let file = file(row, &boxes(element, divisions, "on"));
    let told = &reply(&file, &["--check", "--json"]).0["estimate"];
    let estimate = told["memory_bytes"].as_u64().unwrap();
    let range = [0, 1].map(|k| told["memory_range_bytes"][k].as_u64().unwrap());
    let of = &told["factorisations"][0];
    let (most, log) = peak(&file);
    let condensing = log.lines().find(|l| l.contains("condensing the bodies")).unwrap();
    let ratio = most as f64 / estimate as f64;
    println!("{row}: {condensing}; {of}");
    println!("{row}: {most} bytes for {estimate}, {ratio:.3} (limits {limits:?}), told {range:?}");
    log.lines()
        .filter(|l| l.starts_with("expected: ") || l.starts_with("took: "))
        .for_each(|l| println!("  {l}"));
    let all: u64 = condensing
        .split(" of ")
        .nth(1)
        .unwrap()
        .split(' ')
        .next()
        .unwrap()
        .parse()
        .unwrap();
    assert!(
        (unknowns[0]..=unknowns[1]).contains(&all),
        "{row}: {all} unknowns are not the size of the row"
    );
    assert!((limits[0]..=limits[1]).contains(&ratio), "{row}: {ratio}");
    assert!((range[0]..=range[1]).contains(&most), "{row}: {most} of {range:?}");
}

#[test]
#[ignore = "some GB and some minutes; the row of ADR 1827"]
fn m1_a_large_model_of_4_node_cells() {
    judged("M1", "tet4", [84, 18, 26], [200_000, 280_000], [0.6, 1.0]);
}

#[test]
#[ignore = "some GB and some minutes; the row of ADR 1827"]
fn m2_a_large_model_of_10_node_cells() {
    judged("M2", "tet10", [28, 8, 12], [120_000, 180_000], [0.5, 1.0]);
}

#[test]
#[ignore = "a GB and a minute; the row of ADR 1827"]
fn m3_a_model_of_100_000_unknowns() {
    judged("M3", "tet4", [56, 14, 18], [80_000, 120_000], [0.6, 1.0]);
}

#[test]
fn m5_the_estimate_takes_the_way_of_the_run() {
    // flat bodies have most of their unknowns at the contact, deep ones few
    for (name, divisions, condensed) in [("deep", [10, 10, 4], true), ("flat", [12, 1, 8], false)] {
        let [on, auto, off] = ["on", "auto", "off"].map(|way| {
            let file = file(&format!("m5-{name}-{way}"), &boxes("tet4", divisions, way));
            let told = reply(&file, &["--check", "--json"]).0["estimate"].clone();
            (file, told)
        });
        let made = said(&solid(&auto.0, &[]).stderr).contains("bodies condensed in");
        let (memory, factor) = (
            |v: &Value| v["memory_bytes"].as_u64(),
            |v: &Value| v["factorisations"][0]["bytes"].as_u64(),
        );
        println!(
            "M5 {name}: condensed {made}; memory on {:?}, auto {:?}, off {:?}; factor {:?}, {:?}, {:?}",
            memory(&on.1),
            memory(&auto.1),
            memory(&off.1),
            factor(&on.1),
            factor(&auto.1),
            factor(&off.1)
        );
        assert_eq!(made, condensed, "M5 {name}: not the case of the row");
        let same = if condensed { &on.1 } else { &off.1 };
        assert_eq!(memory(&auto.1), memory(same), "M5 {name}");
        assert_eq!(factor(&auto.1), factor(same), "M5 {name}");
        assert_ne!(factor(&on.1), factor(&off.1), "M5 {name}: one count for two ways");
    }
}

#[test]
fn m6_every_run_says_what_it_expects_and_what_it_took() {
    let file = file("m6", &boxes("tet4", [4, 2, 3], "on"));
    let (v, log) = reply(&file, &["--json"]);
    println!("M6 {}\n{log}", v["cost"]);
    let place = |start: &str| log.lines().position(|l| l.starts_with(start));
    let solve = log.lines().position(|l| l.contains("bodies condensed in")).unwrap();
    assert!(
        place("expected: ").is_some_and(|k| k < solve) && place("took: ").is_some_and(|k| k > solve),
        "M6: {log}"
    );
    assert!(v["cost"]["expected"]["memory_bytes"].as_u64() > Some(0), "M6");
    let took = &v["cost"]["took"];
    assert!(took["seconds"].as_f64() > Some(0.0), "M6: {took}");
    let asked = cfg!(target_os = "linux");
    assert_eq!(took["memory_bytes"].as_u64() > Some(1_000_000), asked, "M6: {took}");
    assert_eq!(took["why"].is_string(), !asked, "M6: {took}");
    let (v, log) = reply(&file, &["--check", "--json"]);
    assert!(
        v["cost"].is_null() && !log.contains("expected: ") && !log.contains("took: "),
        "M6: {log}"
    );
}

#[test]
fn m8_two_short_runs_say_the_same_and_a_long_one_its_numbers() {
    let line = |seconds: f64, held: u64| {
        let took = json!({"seconds": seconds, "memory_bytes": held});
        say_took(&json!({"expected": {"memory_bytes": 200_000_000_u64}, "took": took}))
    };
    let [one, other, long] = [
        line(1.24, 140_000_000),
        line(1.26, 160_000_000),
        line(12.3, 160_000_000),
    ];
    println!("M8 {one}\nM8 {other}\nM8 {long}");
    assert_eq!(one, other, "M8");
    assert!(
        long.contains("12.3 s") && long.contains("0.2 GB of memory at most"),
        "M8: {long}"
    );
}
