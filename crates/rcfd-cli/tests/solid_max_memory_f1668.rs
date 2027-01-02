//! F-1668 (ADR 1750): `rcfd solid --max-memory`. B: a run whose estimate is above the limit does not start; B2: with a limit
//! above its need it gives the same files; C: a run that needs more than its limit and does not say so before ends itself
//! below it, and C3 shows that it would have gone above.

use rcfd_api::solid_case::cost::Cost;
use rcfd_api::solid_case::SolidCase;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};

const EXE: &str = env!("CARGO_BIN_EXE_rcfd");
const FILES: [&str; 2] = ["block.vtu", "block.json"];
const MB: u64 = 1_000_000;

/// A block of Tet10 with a conduction, solved as `solver` says; its folder and file.
fn block(name: &str, divisions: [usize; 3], solver: &str) -> (PathBuf, PathBuf) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1668").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let lengths = divisions.map(|n| 0.01 * n as f64);
    let text = format!(
        "[mesh]\nelement = \"tet10\"\nlengths = {lengths:?}\ndivisions = {divisions:?}\n\n\
         [materials.m]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\nexpansion = 1.2e-5\n\n\
         [constraints.root]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n\
         [temperature]\nreference = 300.0\n\n[temperature.materials.m]\nconductivity = [20.0]\n\n\
         [temperature.boundaries.gas]\nsurface = \"xmax\"\nfilm_coefficient = 700.0\ngas_temperature = 900.0\n\n\
         [temperature.boundaries.wall]\nsurface = \"xmin\"\ntemperature = 320.0\n\n\
         [solver]\n{solver}\n\n[output]\nvtu = \"{}\"\nreport = \"{}\"\n",
        FILES[0], FILES[1]
    );
    let file = dir.join("case.toml");
    std::fs::write(&file, text).unwrap();
    (dir, file)
}

fn estimate(file: &Path) -> u64 {
    let setup = SolidCase::load(file).and_then(|c| c.build()).unwrap();
    Cost::of(&setup).unwrap().memory_bytes
}

fn solid(file: &Path, more: &[&str]) -> Command {
    let mut c = Command::new(EXE);
    c.arg("solid").arg(file).args(more);
    c
}

fn text(o: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}

fn none_written(dir: &Path) {
    for f in FILES {
        assert!(!dir.join(f).exists(), "{f} is there");
    }
}

/// The highest memory that the system recorded for `child`, bytes, asked until it ends.
fn highest(child: &Child) -> u64 {
    let id = child.id();
    if cfg!(windows) {
        let ask = format!(
            "$p=[Diagnostics.Process]::GetProcessById({id}); $m=[long]0; while(!$p.HasExited){{$p.Refresh(); \
             $m=[Math]::Max($m,$p.PeakWorkingSet64); [Threading.Thread]::Sleep(5)}}; $m"
        );
        let args = ["-NoProfile", "-NonInteractive", "-Command", &ask];
        let o = Command::new("powershell").args(args).output().unwrap();
        return text(&o).trim().parse().unwrap_or_else(|_| panic!("{}", text(&o)));
    }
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
}

#[test]
fn b_an_estimate_above_the_limit() {
    let (dir, file) = block("b", [20, 15, 15], "method = \"direct\"");
    let need = estimate(&file);
    assert!(need > 1000 * MB, "{need}");
    let both = [format!("{:.1} GB", need as f64 / 1e9), "0.9 GB".to_string()];
    for more in [&[][..], &["--check"], &["--json"], &["--check", "--json"]] {
        let o = solid(&file, &[&["--max-memory", "900MB"], more].concat())
            .output()
            .unwrap();
        let t = text(&o);
        println!("B {more:?}: {:?} {t}", o.status.code());
        assert_eq!(o.status.code(), Some(9), "{t}");
        assert!(both.iter().all(|n| t.contains(n)), "{both:?}: {t}");
        assert!(t.contains("does not start"), "{t}");
        if more.contains(&"--json") {
            let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
            assert_eq!((v["ok"].as_bool(), v["exit_code"].as_i64()), (Some(false), Some(9)));
        }
        none_written(&dir);
    }
    // a size without a unit is a usage error
    let o = solid(&file, &["--max-memory", "900"]).output().unwrap();
    assert_eq!(o.status.code(), Some(2), "{}", text(&o));
}

#[test]
fn b2_a_limit_above_the_need_changes_nothing() {
    let (dir, file) = block("b2", [6, 4, 4], "method = \"cg\"");
    let read = |more: &[&str]| {
        let o = solid(&file, more).output().unwrap();
        assert_eq!(o.status.code(), Some(0), "{}", text(&o));
        let files = FILES.map(|f| std::fs::read(dir.join(f)).unwrap());
        (text(&o), files)
    };
    let without = read(&[]);
    let with = read(&["--max-memory", "4 GB"]);
    assert_eq!(without, with);
}

#[test]
fn c_a_run_that_needs_more_than_it_says_ends_itself() {
    let (dir, file) = block("c", [30, 22, 22], "method = \"cg\"\npreconditioner = \"amg\"");
    let limit = 1400 * MB;
    let said = estimate(&file);
    assert!(said < limit, "the levels of amg are not counted: {said}");
    let go = |more: &[&str]| {
        let mut c = solid(&file, more);
        let child = c.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        let most = highest(&child);
        (most, child.wait_with_output().unwrap())
    };
    let (most, o) = go(&["--max-memory", "1.4 GB"]);
    let t = text(&o);
    println!(
        "C, C2: {:?}, highest {most} of {limit}, estimate {said}\n{t}",
        o.status.code()
    );
    assert_eq!(o.status.code(), Some(9), "{t}");
    // ADR 1779 amendment 1: near the limit while the case is still counted, it says that the run does not start
    let ended = t.contains("it has ended itself") || t.contains("the run does not start");
    assert!(ended && t.contains("limit of 1.4 GB"), "{t}");
    none_written(&dir);
    assert!(most > 0 && most <= limit, "{most}");
    let (free, o) = go(&[]);
    println!("C3: {:?}, highest {free}", o.status.code());
    assert_eq!(o.status.code(), Some(0), "{}", text(&o));
    assert!(free as f64 > 1.2 * limit as f64, "{free}");
}
