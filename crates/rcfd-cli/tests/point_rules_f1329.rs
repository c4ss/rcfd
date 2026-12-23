//! ADR 1400 (F-1329): `rcfd study`, `rcfd map` and `rcfd workflow run` show the rule diagnostics of `rcfd check` for the cases they
//! run, each once (S1 to S6, M1, M2, W1, W2, Q1), and `rcfd validate` names `rcfd check` for the computed ones (V1).

use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn rcfd(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rcfd")).args(args).output().unwrap()
}

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rcfd_f1329_{}_{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

const STEADY: &str = "algorithm = \"simplec\"\nmax_iterations = 3";
const LOOSE: &str = "algorithm = \"simplec\"\nmax_iterations = 3\ntolerance_u = 0.1";

/// A channel with the lines `solver` of its solver table and `tail` at the end.
fn channel(solver: &str, tail: &str) -> String {
    format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 20\nny = 10\nlx = 2.0\nly = 1.0\n[physics]\nnu = 0.01\n\
         [initial]\nvelocity = [1.0, 0.0, 0.0]\n\
         [boundaries.xmin]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n\
         [boundaries.xmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n\
         [boundaries.ymin]\nvelocity = \"fixed\"\n[boundaries.ymax]\nvelocity = \"fixed\"\n[solver]\n{solver}\n{tail}"
    )
}

/// The cylinder of the wind-tunnel project on a finer mesh, two steps long: SV301, a computed rule.
fn cylinder() -> String {
    let f = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../example-projects/wind-tunnel/cases/cylinder-re100.toml");
    let mut t = std::fs::read_to_string(f).unwrap().replace("\r\n", "\n");
    for (from, to) in [
        ("nx = 64\nny = 48", "nx = 64\nny = 256"),
        ("dt = 0.0625 ", "dt = 0.015625 "),
        ("end_time = 80.0", "end_time = 0.03125"),
    ] {
        assert_eq!(t.matches(from).count(), 1, "{from}");
        t = t.replace(from, to);
    }
    t
}

/// The family cases: a static warning, a static information, the rotated mesh, a computed warning.
fn families() -> [(&'static str, String); 4] {
    let mean = "[reports.mean]\ntype = \"volume_average\"\nfield = \"ux\"\nconductivity = 1.0\n";
    let turned = "[mesh.transform]\nrotate_z_deg = 5.0\n[reports.spot]\ntype = \"probe\"\nfield = \"ux\"\npoint = [1.0, 0.5, 0.0]\n";
    [
        ("SV105", channel(LOOSE, "")),
        ("SV203", channel(STEADY, mean)),
        ("MT101", channel(STEADY, turned)),
        ("SV301", cylinder()),
    ]
}

fn write(d: &Path, name: &str, t: &str) -> String {
    let f = d.join(name);
    std::fs::write(&f, t).unwrap();
    f.to_str().unwrap().to_string()
}

/// The ids `rcfd check` shows for the case with the settings `set`, in order.
fn checked(case: &str, set: &[String]) -> Vec<String> {
    let mut a = vec!["check", case, "--json"];
    for s in set {
        a.extend(["--set", s]);
    }
    let o = rcfd(&a);
    let v: Value = text(&o.stdout)
        .lines()
        .find_map(|l| serde_json::from_str(l).ok())
        .or_else(|| serde_json::from_slice(&o.stdout).ok())
        .unwrap_or_else(|| panic!("{}", text(&o.stdout)));
    let rules = v["rules"].as_array().unwrap_or_else(|| panic!("{v}"));
    rules.iter().map(|r| r["id"].as_str().unwrap().to_string()).collect()
}

/// The ids of `rules` that apply to `who`; an entry without `key` applies to all.
fn applying(rules: &Value, key: &str, who: &Value) -> Vec<String> {
    let rules = rules.as_array().expect("the field rules");
    let on = |r: &&Value| r.get(key).is_none_or(|p| p.as_array().unwrap().contains(who));
    rules
        .iter()
        .filter(on)
        .map(|r| r["id"].as_str().unwrap().to_string())
        .collect()
}

/// Every (id, path) of `rules` stands once.
fn once(rules: &Value) {
    let rules = rules.as_array().unwrap();
    for (i, r) in rules.iter().enumerate() {
        let twice = rules[..i].iter().any(|x| x["id"] == r["id"] && x["path"] == r["path"]);
        assert!(!twice, "listed twice: {r}");
    }
}

/// The rule lines of a plain output against the field `rules`: the same ids in the same order, with the points.
fn plain_like(stderr: &str, case: &str, rules: &Value, key: &str) {
    let lines: Vec<&str> = stderr
        .lines()
        .filter_map(|l| l.strip_prefix(case)?.strip_prefix(": "))
        .filter(|l| l.starts_with("SV") || l.starts_with("MT"))
        .collect();
    let rules = rules.as_array().unwrap();
    assert_eq!(lines.len(), rules.len(), "{stderr}");
    for (l, r) in lines.iter().zip(rules) {
        let head = format!(
            "{} [{}/{}] {}: {}",
            r["id"].as_str().unwrap(),
            r["severity"].as_str().unwrap(),
            r["category"].as_str().unwrap(),
            r["path"].as_str().unwrap(),
            r["message"].as_str().unwrap()
        );
        let tail = l.strip_prefix(&head).unwrap_or_else(|| panic!("{l}\n{head}"));
        match r[key].as_array() {
            Some(p) => {
                let names: Vec<String> = p
                    .iter()
                    .map(|v| v.as_str().map_or(v.to_string(), String::from))
                    .collect();
                assert!(tail.starts_with(&format!(" ({key} {}", names.join(", "))), "{l}");
            }
            None => assert!(!tail.contains(key), "{l}"),
        }
    }
}

/// `rcfd study` or `rcfd map` on `case`: the JSON reply and the standard error of the plain run.
fn both(head: &[&str], case: &str, d: &Path) -> (Value, String) {
    let go = |tail: &[&str], out: &str| {
        let out = d.join(out);
        let mut a = vec![head[0], case];
        a.extend(&head[1..]);
        a.extend(["--out", out.to_str().unwrap()]);
        a.extend(tail);
        rcfd(&a)
    };
    let j = go(&["--json"], "json");
    let p = go(&[], "plain");
    let q = go(&["--quiet"], "quiet");
    assert_eq!([p.status.code(), q.status.code()], [j.status.code(); 2]);
    let err = text(&q.stderr);
    assert!(!err.contains("SV") && !err.contains("MT"), "Q1 {err}");
    let v = serde_json::from_slice(&j.stdout).unwrap_or_else(|e| panic!("{e}: {}", text(&j.stderr)));
    (v, text(&p.stderr))
}

const NU: [&str; 3] = ["0.01", "0.011", "0.012"];
const TOL: [&str; 3] = ["1e-7", "0.05", "0.05"];

fn sweep(path: &str, values: [&str; 3]) -> String {
    format!(
        "\n[study]\nwrite_results = false\n[study.parameters.p]\npath = \"{path}\"\nvalues = [{}]\n",
        values.join(", ")
    )
}

/// S1 (M1): for every point the ids that apply to it are those of `rcfd check` with the point's setting.
fn as_check(rules: &Value, case: &str, path: &str, values: [&str; 3]) {
    once(rules);
    for (i, v) in values.iter().enumerate() {
        let want = checked(case, &[format!("{path}={v}")]);
        assert_eq!(applying(rules, "points", &json!(i)), want, "{case} point {i}: {rules}");
    }
}

#[test]
fn s1_s3_study_shows_the_rules_of_check() {
    let d = tmp("study");
    for (id, t) in families() {
        let case = write(&d, &format!("{id}.toml"), &(t + &sweep("physics.nu", NU)));
        let (v, err) = both(&["study"], &case, &d);
        println!("S1 {id}: {}", v["rules"]);
        assert_eq!(v["run"], 3);
        as_check(&v["rules"], &case, "physics.nu", NU);
        assert!(applying(&v["rules"], "points", &json!(0)).iter().any(|x| x == id));
        plain_like(&err, &case, &v["rules"], "points");
    }
    // N1: a clean case
    let case = write(&d, "clean.toml", &(channel(STEADY, "") + &sweep("physics.nu", NU)));
    let (v, err) = both(&["study"], &case, &d);
    assert_eq!(v["rules"], json!([]));
    plain_like(&err, &case, &v["rules"], "points");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn s2_s4_s6_points_parallel_and_resume() {
    let d = tmp("differ");
    let mean = "[reports.mean]\ntype = \"volume_average\"\nfield = \"ux\"\nconductivity = 1.0\n";
    // steady and quick to converge, so that --resume finds complete rows
    let steady = "algorithm = \"simplec\"\nmax_iterations = 2000";
    let tol = ["1e-3", "0.05", "0.05"];
    let case = write(
        &d,
        "case.toml",
        &(channel(steady, mean) + &sweep("solver.tolerance_u", tol)),
    );
    let (v, err) = both(&["study"], &case, &d);
    let rules = &v["rules"];
    println!("S2 {rules}\n{err}");
    as_check(rules, &case, "solver.tolerance_u", tol);
    let find = |id: &str| rules.as_array().unwrap().iter().find(|r| r["id"] == id).unwrap();
    assert_eq!(find("SV105")["points"], json!([1, 2]));
    assert!(find("SV203").get("points").is_none());
    plain_like(&err, &case, rules, "points");
    assert!(err.contains(" (points 1, 2)"), "S3 {err}");
    // S4
    for n in ["1", "3"] {
        let out = d.join(format!("p{n}"));
        let o = rcfd(&[
            "study",
            &case,
            "--json",
            "--parallel",
            n,
            "--out",
            out.to_str().unwrap(),
        ]);
        let w: Value = serde_json::from_slice(&o.stdout).unwrap();
        assert_eq!(w["rules"].to_string(), rules.to_string(), "S4 {n}");
    }
    // S6
    let out = d.join("p1");
    let again =
        |tail: &[&str]| rcfd(&[&["study", &case, "--resume", "--out", out.to_str().unwrap()][..], tail].concat());
    let w: Value = serde_json::from_slice(&again(&["--json"]).stdout).unwrap();
    assert_eq!((&w["skipped"], &w["rules"]), (&json!(3), &json!([])), "S6 {w}");
    let err = text(&again(&[]).stderr);
    assert!(err.contains("the rules of 3 points taken from the table"), "S6 {err}");
    let _ = std::fs::remove_dir_all(&d);
}

/// S5: a point refused by a rule error beside a clean one.
#[test]
fn s5_the_error_of_a_refused_point() {
    use rcfd_mesh::gen::{channel as flat, warp, Grading};
    let d = tmp("refused");
    let mut names = Vec::new();
    for (name, deg) in [("straight", 0f64), ("sheared", 86f64)] {
        let m = flat([16, 20, 1], [2.0, 1.0, 1.0], [Grading::Uniform; 3], true).unwrap();
        let t = deg.to_radians().tan();
        let m = warp(&m, |p| [p[0] + t * p[1], p[1], p[2]]).unwrap();
        rcfd_io::openfoam::write_dir(&m, d.join(name)).unwrap();
        names.push(d.join(name).display().to_string().replace('\\', "/"));
    }
    let t = format!(
        "[mesh]\nsource = \"file\"\nfile = \"{0}\"\n[physics]\nnu = 0.01\n\
         [boundaries.inlet]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n\
         [boundaries.outlet]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n\
         [boundaries.walls]\nvelocity = \"fixed\"\n[solver]\n{STEADY}\n\
         [study.parameters.m]\npath = \"mesh.file\"\nstrings = [\"{0}\", \"{1}\"]\n",
        names[0], names[1]
    );
    let case = write(&d, "case.toml", &t);
    let (v, err) = both(&["study"], &case, &d);
    println!("S5 {}", v["rules"]);
    let r = &v["rules"][0];
    assert_eq!(
        (&r["id"], &r["severity"], &r["points"]),
        (&json!("SV011"), &json!("error"), &json!([1]))
    );
    plain_like(&err, &case, &v["rules"], "points");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn m1_m2_map_shows_the_rules_of_check() {
    let d = tmp("map");
    for (id, t) in families() {
        let case = write(&d, &format!("{id}.toml"), &t);
        let axis = format!("physics.nu={}", NU.join(","));
        let (v, err) = both(&["map", "--axis", &axis], &case, &d);
        println!("M1 {id}: {}", v["rules"]);
        as_check(&v["rules"], &case, "physics.nu", NU);
        assert!(applying(&v["rules"], "points", &json!(0)).iter().any(|x| x == id));
        plain_like(&err, &case, &v["rules"], "points");
    }
    let case = write(&d, "differ.toml", &channel(STEADY, ""));
    let axis = format!("solver.tolerance_u={}", TOL.join(","));
    let (v, err) = both(&["map", "--axis", &axis], &case, &d);
    as_check(&v["rules"], &case, "solver.tolerance_u", TOL);
    assert_eq!(v["rules"][0]["points"], json!([1, 2]));
    assert!(err.contains(" (points 1, 2)"), "M1 {err}");
    // M2: the first point converges, the second fails warm (a tolerance it cannot reach) and is repeated cold
    let steady = "algorithm = \"simplec\"\nmax_iterations = 60\ntolerance_u = 0.02";
    let case = write(&d, "again.toml", &channel(steady, ""));
    for mode in ["flow", "extended"] {
        let head = ["map", "--axis", "solver.tolerance_p=0.5,1e-15", "--warm-start", mode];
        let (v, _) = both(&head, &case, &d);
        println!(
            "M2 {mode}: {} {} {}",
            v["points"][0]["status"], v["points"][1]["restart"], v["rules"]
        );
        assert_eq!(v["points"][1]["restart"], "cold_retry", "M2 {}", v["points"]);
        once(&v["rules"]);
        assert_eq!(applying(&v["rules"], "points", &json!(1)), checked(&case, &[]), "M2");
        assert!(v["rules"][0].get("points").is_none());
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn w1_w2_workflow_shows_the_rules_of_check() {
    let d = tmp("workflow");
    for (id, t) in families() {
        let case = write(&d, &format!("{id}.toml"), &t);
        let j = rcfd(&["workflow", "run", &case, "--json"]);
        let v: Value = serde_json::from_slice(&j.stdout).unwrap();
        println!("W1 {id}: {}", v["rules"]);
        once(&v["rules"]);
        let want = checked(&case, &[]);
        assert!(want.iter().any(|x| x == id));
        assert_eq!(applying(&v["rules"], "tasks", &json!("solve")), want, "W1 {id}");
        let p = rcfd(&["workflow", "run", &case]);
        assert_eq!(p.status.code(), j.status.code());
        plain_like(&text(&p.stderr), &case, &v["rules"], "tasks");
    }
    // W2
    let steady = "algorithm = \"simplec\"\nmax_iterations = 2000\ntolerance_u = 1e-3";
    let case = write(&d, "two.toml", &channel(steady, ""));
    let doc = json!({"format": "rcfd-workflow", "version": 1, "name": "two", "tasks": [
        {"id": "first", "kind": "solve"},
        {"id": "loosen", "kind": "set", "deps": ["first"], "params": {"path": "solver.tolerance_u", "value": 0.05}},
        {"id": "second", "kind": "solve", "deps": ["loosen"]},
    ]});
    let wf = write(&d, "two.json", &doc.to_string());
    let o = rcfd(&[
        "workflow",
        "run",
        &case,
        "--workflow",
        &wf,
        "--no-prerequisites",
        "--json",
    ]);
    let v: Value = serde_json::from_slice(&o.stdout).unwrap();
    println!("W2 {} {}", v["ok"], v["rules"]);
    assert_eq!(v["ran"].as_array().unwrap().len(), 3, "W2 {v}");
    once(&v["rules"]);
    assert_eq!(v["rules"].as_array().unwrap().len(), 1, "W2");
    assert_eq!(
        (&v["rules"][0]["id"], &v["rules"][0]["tasks"]),
        (&json!("SV105"), &json!(["second"]))
    );
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn v1_validate_names_check() {
    let d = tmp("validate");
    for (name, t) in [("clean", channel(STEADY, "")), ("SV301", cylinder())] {
        let case = write(&d, &format!("{name}.toml"), &t);
        let o = rcfd(&["validate", &case]);
        assert_eq!(o.status.code(), Some(0));
        assert_eq!(text(&o.stdout), format!("{case}: ok\n"));
        let err = text(&o.stderr);
        assert!(err.contains("`rcfd check` shows them"), "V1 {err}");
    }
    let _ = std::fs::remove_dir_all(&d);
}
