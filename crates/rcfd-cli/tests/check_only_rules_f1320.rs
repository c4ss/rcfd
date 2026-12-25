//! ADR 1390 (F-1320): the plain output of `rcfd run --check-only` shows the rule diagnostics as `rcfd check` does. P1 and P2 (all
//! shipped cases and one case per code family), P3 (`--quiet`, `--json`, `--status-json`), P4 (`rcfd restart --check-only`).

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn rcfd(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rcfd")).args(args).output().unwrap()
}

fn out(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rcfd_f1320_{}_{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// A channel with the lines `ymax` of its upper patch, `solver` of its solver table and `tail` at the end.
fn channel(ymax: &str, solver: &str, tail: &str) -> String {
    format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 20\nny = 10\nlx = 2.0\nly = 1.0\n[physics]\nnu = 0.01\n\
         [initial]\nvelocity = [1.0, 0.0, 0.0]\n\
         [boundaries.xmin]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n\
         [boundaries.xmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n\
         [boundaries.ymin]\nvelocity = \"fixed\"\n[boundaries.ymax]\n{ymax}\n[solver]\n{solver}\n{tail}"
    )
}

const WALL: &str = "velocity = \"fixed\"";
const STEADY: &str = "algorithm = \"simplec\"\nmax_iterations = 3";

/// The SV105 case.
fn loose() -> String {
    channel(WALL, &format!("{STEADY}\ntolerance_u = 0.1"), "")
}

/// The SV305 case; the key is written out, so that the case does not hang on the default.
fn symmetry() -> String {
    channel(
        "velocity = \"symmetry\"",
        &format!("{STEADY}\ncomponent_diagonal = \"averaged\""),
        "",
    )
}

/// A channel of 16 x 20 cells sheared by 86 degrees, read from a polyMesh in `d`.
fn sheared(d: &Path) -> String {
    use rcfd_mesh::gen::{channel, warp, Grading};
    let m = channel([16, 20, 1], [2.0, 1.0, 1.0], [Grading::Uniform; 3], true).unwrap();
    let t = 86f64.to_radians().tan();
    let m = warp(&m, |p| [p[0] + t * p[1], p[1], p[2]]).unwrap();
    rcfd_io::openfoam::write_dir(&m, d.join("mesh")).unwrap();
    let file = d.join("mesh").display().to_string().replace('\\', "/");
    format!(
        "[mesh]\nsource = \"file\"\nfile = \"{file}\"\n[physics]\nnu = 0.01\n\
         [boundaries.inlet]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n\
         [boundaries.outlet]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n\
         [boundaries.walls]\nvelocity = \"fixed\"\n[solver]\n{STEADY}\n"
    )
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The case files under `dir`, sorted.
fn shipped(dir: &Path, all: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            shipped(&p, all);
        } else if p.extension().is_some_and(|e| e == "toml") {
            all.push(p);
        }
    }
}

/// The ids of the rule lines `<label>: <id> [<severity>/<category>] ...`.
fn ids(plain: &str, label: &str) -> Vec<String> {
    plain
        .lines()
        .filter_map(|l| l.strip_prefix(label)?.strip_prefix(": "))
        .filter_map(|l| l.split_once(" ["))
        .map(|(id, _)| id.to_string())
        .collect()
}

/// P1 of one case with the extra options: the ids shown.
fn compare(case: &str, extra: &[&str]) -> Vec<String> {
    let run = |head: &[&str], tail: &[&str]| rcfd(&[head, &[case], extra, tail].concat());
    let check = run(&["check"], &[]);
    let plain = run(&["run"], &["--check-only"]);
    let json = run(&["run"], &["--check-only", "--json"]);
    assert_eq!(out(&plain), out(&check), "P1 {case}");
    let codes = [&check, &plain, &json].map(|o| o.status.code());
    assert!(
        codes.iter().all(|c| *c == codes[0] && c.is_some()),
        "P1 {case}: {codes:?}"
    );
    let shown = ids(&out(&plain), case);
    let event: Value = out(&json)
        .lines()
        .next()
        .and_then(|l| serde_json::from_str(l).ok())
        .unwrap_or(Value::Null);
    let rules = event["rules"].as_array().cloned().unwrap_or_default();
    let want: Vec<&str> = rules.iter().map(|r| r["id"].as_str().unwrap()).collect();
    assert_eq!(shown, want, "P1 {case}");
    println!("P1 {case}: exit {:?}, {shown:?}", codes[0].unwrap());
    shown
}

#[test]
fn p1_every_shipped_case_shows_what_rcfd_check_shows() {
    let mut cases = Vec::new();
    shipped(&root().join("cases"), &mut cases);
    for e in std::fs::read_dir(root().join("example-projects")).unwrap() {
        let d = e.unwrap().path().join("cases");
        if d.is_dir() {
            shipped(&d, &mut cases);
        }
    }
    println!("P1: {} shipped cases", cases.len());
    assert!(cases.len() >= 24);
    let with = cases
        .iter()
        .filter(|c| !compare(c.to_str().unwrap(), &[]).is_empty())
        .count();
    println!("P1: {with} of them show a rule");
    assert!(with >= 1);
}

#[test]
fn p2_one_case_per_code_family() {
    let d = tmp("families");
    let mean = "[reports.mean]\ntype = \"volume_average\"\nfield = \"ux\"\nconductivity = 1.0\n";
    let rows = [
        ("SV011", sheared(&d)),
        ("SV105", loose()),
        ("SV203", channel(WALL, STEADY, mean)),
        ("SV305", symmetry()),
        (
            "MT101",
            channel(WALL, STEADY, "[mesh.transform]\nrotate_z_deg = 5.0\n[reports.spot]\ntype = \"probe\"\nfield = \"ux\"\npoint = [1.0, 0.5, 0.0]\n"),
        ),
    ];
    for (id, text) in &rows {
        let f = d.join(format!("{id}.toml"));
        std::fs::write(&f, text).unwrap();
        assert!(compare(f.to_str().unwrap(), &[]).iter().any(|x| x == id), "P2 {id}");
    }
    let cylinder = root().join("example-projects/wind-tunnel/cases/cylinder-re100.toml");
    let fine = [
        "--set",
        "mesh.nx=64",
        "--set",
        "mesh.ny=256",
        "--set",
        "solver.dt=0.015625",
    ];
    assert!(
        compare(cylinder.to_str().unwrap(), &fine).iter().any(|x| x == "SV301"),
        "P2 SV301"
    );
    // refused before the rules: no rule line on either side
    let f = d.join("refused.toml");
    std::fs::write(&f, channel(WALL, STEADY, "").replace("nu = 0.01", "nu = -1.0")).unwrap();
    assert!(compare(f.to_str().unwrap(), &[]).is_empty());
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn p3_p4_quiet_json_and_restart() {
    let d = tmp("options");
    let f = d.join("case.toml");
    std::fs::write(&f, loose()).unwrap();
    let case = f.to_str().unwrap();
    let verdict = format!("{case}: ok, 200 cells\n");
    let run = |tail: &[&str]| out(&rcfd(&[&["run", case, "--check-only"], tail].concat()));
    assert_eq!(run(&["--quiet"]), verdict, "P3 --quiet");
    let json = run(&["--json"]);
    let (event, rest) = json.split_once('\n').unwrap();
    assert_eq!(rest, verdict, "P3 --json");
    let event: Value = serde_json::from_str(event).unwrap();
    assert_eq!(event["rules"][0]["id"], "SV105");
    let status = run(&["--status-json"]);
    assert_eq!(status.lines().count(), 1, "P3 --status-json");
    assert_eq!(serde_json::from_str::<Value>(&status).unwrap(), event);
    // P4: a restart file of the case itself
    let results = d.join("out");
    rcfd(&["run", case, "--out", results.to_str().unwrap(), "--quiet"]);
    let from = results.join("restart.rcfd");
    assert!(from.is_file());
    let o = rcfd(&["restart", case, "--from", from.to_str().unwrap(), "--check-only"]);
    assert_eq!(o.status.code(), Some(0));
    assert_eq!(out(&o), out(&rcfd(&["check", case])), "P4");
    assert_eq!(ids(&out(&o), case), ["SV105"]);
    let _ = std::fs::remove_dir_all(&d);
}
