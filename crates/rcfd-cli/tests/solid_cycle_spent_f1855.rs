//! F-1855 (ADR 1911): where the time of each pass of a load cycle with friction and condensed bodies goes. C1 to C3: the
//! counts of a small ring against its log and its report. A1, A2, M1, M2: shares and memory of a large one, hosted. E1 to
//! E7: `dense_steps = "enough"`, its time in the large ring, and its results. Every value is printed.

#[path = "../../rcfd-api/tests/curved_ring/corners.rs"]
mod corners;
#[path = "../../rcfd-api/tests/curved_ring/mod.rs"]
mod curved_ring;

use corners::corners;
use curved_ring::{rings, Ring};
use rcfd_io::vtk::read_point_array;
use serde_json::Value;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// The ring of the ADR in a folder of its own; `cells`: of each ring through the wall, round the quarter and along the axis.
fn case(tag: &str, cells: [usize; 3], keys: &str) -> PathBuf {
    pressed(tag, cells, [0.1, 3.0e7], keys)
}

/// The same with another coefficient of friction and another pressure.
fn pressed(tag: &str, cells: [usize; 3], [friction, pressure]: [f64; 2], keys: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1855").join(tag);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let ring = |name, radii| Ring {
        name,
        radii,
        high: 0.02,
        cells,
    };
    let text = rings(&[ring("i", [0.025, 0.04]), ring("o", [0.04, 0.055])], true);
    std::fs::write(dir.join("m.msh"), corners(&text)).unwrap();
    let part = |name: &str, young: f64| {
        let held: String = [("y0", "y"), ("x0", "x"), ("low", "z")]
            .map(|(s, c)| format!("[constraints.{name}_{s}]\nset = \"{name}_{s}\"\ncomponents = [\"{c}\"]\n"))
            .concat();
        format!("[materials.{name}]\nelement_set = \"{name}\"\nyoungs_modulus = {young:?}\npoisson_ratio = 0.3\n{held}")
    };
    let text = format!(
        "[mesh]\nsource = \"file\"\nfile = \"m.msh\"\nelement_order = \"file\"\n{}{}[contacts.fit]\n\
         surfaces = [\"o_bore\", \"i_rim\"]\ninterference = 1.5e-4\ndrawn_distance = \"ignore\"\nfriction = {friction:?}\n\
         [loads.top]\nkind = \"pressure\"\nset = \"i_high\"\npressure = {pressure:?}\n\
         [contact_solver]\nsliding = \"small\"\nsteps = 1\ncondense = \"on\"\nstate_path = \"cycle\"\n\
         cycle = [\"pressed\", \"rest\"]\n{keys}\
         [fatigue]\nfrequency = 1.0\nfatigue_strength = 9.0e8\nfatigue_exponent = -0.09\nultimate_strength = 1.2e9\n\
         [fatigue.states]\npressed = [\"top\"]\nrest = []\n[output]\nreport = \"r.json\"\nvtu = \"r.vtu\"\n",
        part("i", 2.0e11),
        part("o", 7.0e10),
    );
    let file = dir.join("case.toml");
    std::fs::write(&file, text).unwrap();
    file
}

/// The most memory of the process `id` so far and what it holds now, GB; `None` where the system does not tell it.
fn memory(id: u32) -> Option<[f64; 2]> {
    let text = std::fs::read_to_string(format!("/proc/{id}/status")).ok()?;
    let of = |key: &str| {
        let line = text.lines().find(|l| l.starts_with(key))?;
        Some(line.split_whitespace().nth(1)?.parse::<f64>().ok()? * 1024e-9)
    };
    Some([of("VmHWM:")?, of("VmRSS:")?])
}

/// The reply of `rcfd solid --json` and the log of the run. At each step of its work the memory is printed.
fn run(file: &Path) -> (Value, Vec<String>) {
    run_to(file, 0, &[])
}

/// The same with the code of its end and `more` arguments.
fn run_to(file: &Path, code: i32, more: &[&str]) -> (Value, Vec<String>) {
    let dir = file.parent().unwrap();
    let mut run = Command::new(env!("CARGO_BIN_EXE_rcfd"))
        .arg("solid")
        .arg(file)
        .args(["--json", "--checkpoint"])
        .arg(dir.join("state"))
        .args(more)
        .stdout(std::fs::File::create(dir.join("reply.json")).unwrap())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut log = Vec::new();
    for line in BufReader::new(run.stderr.take().unwrap()).lines().map_while(Result::ok) {
        let steps = [
            "condens",
            "cycle: ",
            "their factor",
            "checkpoint of",
            "expected:",
            "took:",
        ];
        if steps.iter().any(|s| line.contains(s)) {
            println!("  {:?} GB at: {line}", memory(run.id()));
        }
        log.push(line);
    }
    let ended = run.wait().unwrap().code();
    let reply = std::fs::read(dir.join("reply.json")).unwrap();
    let reply: Value = serde_json::from_slice(&reply).unwrap_or_else(|e| panic!("{e}, {ended:?}: {log:#?}"));
    assert_eq!(ended, Some(code), "{reply:#}");
    (reply, log)
}

fn passes(reply: &Value) -> &Vec<Value> {
    reply["cost"]["took"]["passes"].as_array().expect("the passes")
}

fn number(v: &Value, key: &str) -> f64 {
    v[key].as_f64().unwrap_or_else(|| panic!("no {key} in {v}"))
}

/// A line of an iteration: its solve, its place in it, the residual, and whether no contact point changed.
fn iteration(line: &str) -> Option<(String, usize, f64, bool)> {
    let (solve, rest) = line.split_once(", iteration ")?;
    let (at, rest) = rest.split_once(": relative residual ")?;
    let (residual, changes) = rest.split_once("; points changed: ")?;
    let words = changes.replace([',', ';'], " ");
    let still = words
        .split_whitespace()
        .filter_map(|w| w.parse::<usize>().ok())
        .all(|n| n == 0);
    Some((solve.into(), at.parse().ok()?, residual.parse().ok()?, still))
}

#[test]
fn c1_to_c3_the_counts_of_a_small_cycle() {
    let (reply, log) = run(&case("small", [2, 8, 4], ""));
    let passes = passes(&reply);
    println!("{passes:#?}");
    assert!(passes.len() >= 2);
    for (k, p) in passes.iter().enumerate() {
        let name = format!("pass {}, state ", k + 1);
        let of: Vec<_> = (log.iter().filter(|l| l.contains(&name)))
            .filter_map(|l| iteration(l))
            .collect();
        // an iteration made a correction when another one of the same solve follows
        let solved: Vec<_> = (of.windows(2))
            .filter(|w| w[0].0 == w[1].0 && w[1].1 == w[0].1 + 1)
            .map(|w| &w[0])
            .collect();
        let below = solved.iter().filter(|i| i.2 <= 1e-10 && i.3).count();
        println!(
            "C1 pass {}: {} linear solves in the log, {below} begun below the limit",
            k + 1,
            solved.len()
        );
        assert_eq!(number(p, "linear_solves") as usize, solved.len());
        assert_eq!(number(p, "begun_below_limit") as usize, below);
        assert_eq!(number(p, "pass") as usize, k + 1);
        let parts = ["dense", "bodies", "search", "condensing", "writing"].map(|s| number(p, &format!("{s}_seconds")));
        let (sum, all) = (parts.iter().sum::<f64>(), number(p, "seconds"));
        println!("C3 pass {}: {parts:?} s, together {sum:.4} of {all:.4} s", k + 1);
        assert!(sum <= all);
        assert!(number(p, "beyond_enough_seconds") <= parts[0]);
        // ADR 1911 D2: a short pass has no seconds in its line
        let line = log
            .iter()
            .find(|l| l.contains(&format!("cycle: pass {} made ", k + 1)))
            .unwrap();
        assert!(line.trim_end().ends_with("dense factors"), "{line}");
    }
    assert!(
        passes.iter().any(|p| number(p, "begun_below_limit") > 0.0),
        "nothing to count"
    );
    let states = reply["report"]["states"].as_array().unwrap();
    for (ours, theirs) in [("dense_steps", "steps_between"), ("dense_factors", "dense_factors")] {
        let of = |s: &Value| number(&s["contact_condensation"], theirs);
        let sum: f64 = states.iter().map(of).sum();
        let last = number(passes.last().unwrap(), ours);
        println!("C2 {ours} of the last pass: {last}, in the report {sum}");
        assert_eq!(last, sum);
    }
    assert!(!reply["report"].to_string().contains("dense_seconds"));
}

/// The shares of ADR 1911 from the passes after the first: of A and of B.
fn savings(passes: &[Value]) -> [f64; 2] {
    let sum = |key: &str| passes[1..].iter().map(|p| number(p, key)).sum::<f64>();
    let (all, beyond) = (sum("seconds"), sum("beyond_enough_seconds"));
    [
        (beyond - 0.2 * (all - beyond)) / all,
        sum("begun_below_limit_seconds") / all,
    ]
}

#[test]
#[ignore = "an hour; the rows of ADR 1911"]
fn a1_a2_m1_m2_a_large_cycle() {
    let cells = [14, 36, 22];
    let mut seconds = Vec::new();
    for (tag, key) in [
        ("memory", ""),
        ("file", "condensed_factor = \"file\"\n"),
        ("memory again", ""),
    ] {
        println!("== {tag}");
        let (reply, _) = run(&case(tag, cells, key));
        let passes = passes(&reply);
        for p in passes {
            println!("{p}");
        }
        let condensed = &reply["report"]["states"][0]["contact_condensation"];
        println!("{} unknowns; {condensed}", reply["report"]["unknowns"]);
        println!(
            "took {} s, {} bytes",
            reply["cost"]["took"]["seconds"], reply["cost"]["took"]["memory_bytes"]
        );
        let [a, b] = savings(passes);
        println!("A1 {tag}: saving of A {a:.3} (built from 0.15 on)");
        println!("A2 {tag}: saving of B {b:.3} (built from 0.15 on)");
        let of: Vec<f64> = passes[1..].iter().map(|p| number(p, "seconds")).collect();
        seconds.push(of.iter().sum::<f64>() / of.len() as f64);
    }
    println!(
        "M2 a pass with the file over one in memory: {:.3}",
        seconds[1] / seconds[0].min(seconds[2])
    );
}

const ENOUGH: &str = "dense_steps = \"enough\"\n";

fn vtu(file: &Path) -> String {
    std::fs::read_to_string(file.parent().unwrap().join("r.vtu")).unwrap()
}

/// The numbers under `key` of the contact in each state.
fn of_contact(reply: &Value, key: &str) -> Vec<f64> {
    let states = reply["report"]["states"].as_array().unwrap();
    let mut out = Vec::new();
    for s in states {
        match &s["contacts"]["fit"][key] {
            Value::Array(v) => out.extend(v.iter().map(|x| x.as_f64().unwrap())),
            v => out.push(v.as_f64().unwrap_or_else(|| panic!("no {key} in {s:#}"))),
        }
    }
    out
}

/// Row E2: the largest difference of each result of `a` from that of `b`, over the largest value of `b`.
fn apart(name: &str, a: (&Value, &str), b: (&Value, &str)) -> Vec<String> {
    let mut missed = Vec::new();
    let mut hold = |what: &str, x: &[f64], y: &[f64]| {
        assert_eq!(x.len(), y.len(), "{what}");
        let largest = y.iter().fold(0.0f64, |m, v| m.max(v.abs()));
        let off = x.iter().zip(y).map(|(p, q)| (p - q).abs());
        // also when one is not a number
        let off = off.fold(0.0f64, |m, d| if d.is_nan() { f64::NAN } else { m.max(d) }) / largest;
        println!("{name} {what}: off by {off:.2e} of {largest:.4e} (limit 1e-6)");
        if largest == 0.0 || off.is_nan() || off > 1e-6 {
            missed.push(format!("{name} {what}: {off:e}"));
        }
    };
    for key in ["normal_force", "friction_force", "largest_pressure"] {
        hold(key, &of_contact(a.0, key), &of_contact(b.0, key));
    }
    let points =
        b.1.split_once("<PointData")
            .unwrap()
            .1
            .split_once("</PointData")
            .unwrap()
            .0;
    let names = points.split("Name=\"").skip(1).map(|s| s.split_once('"').unwrap().0);
    let mut fields = Vec::new();
    for field in names.filter(|n| !["life", "damage", "status"].iter().any(|w| n.contains(w))) {
        // refused: an array with a place without a number
        let [x, y] = match [a.1, b.1].map(|t| read_point_array(t, field)) {
            [Ok(x), Ok(y)] => [x.1, y.1],
            other => {
                println!("{name} {field}: not compared, {:?}", other.map(|r| r.err()));
                continue;
            }
        };
        if x.iter().chain(&y).all(|v| *v == 0.0) {
            println!("{name} {field}: nothing in it");
            continue;
        }
        hold(field, &x, &y);
        fields.push(field);
    }
    println!("{name}: {} fields compared", fields.len());
    let both = fields.iter().filter(|f| f.starts_with("contact_pressure")).count();
    assert!(both == 2 && fields.len() > 2, "{fields:?}");
    missed
}

/// Of the passes after the first.
fn later(reply: &Value, key: &str) -> f64 {
    passes(reply)[1..].iter().map(|p| number(p, key)).sum()
}

#[test]
fn e3_e4_e6_the_steps_of_a_small_cycle_end_when_they_do() {
    let small = [2, 8, 4];
    let one = |tag: &str, keys: &str| {
        let file = case(tag, small, keys);
        let (mut reply, _) = run(&file);
        // the paths of the files written name the folder of each case
        reply["report"].as_object_mut().unwrap().remove("outputs");
        (reply, vtu(&file))
    };
    let (none, exact) = (one("none", ""), one("exact", "dense_steps = \"exact\"\n"));
    assert_eq!(none.0["report"], exact.0["report"]);
    assert!(none.1 == exact.1, "other bytes");
    // without the key the steps go on beyond the share that would do
    let beyond = later(&none.0, "beyond_enough_seconds") / later(&none.0, "dense_seconds");
    println!("E3 {beyond:.3} of the dense part lies beyond the share that would do");
    assert!(beyond > 0.1);

    let enough = one("enough", ENOUGH);
    for key in ["linear_solves", "dense_steps", "dense_factors"] {
        println!(
            "E4 {key}: {} with the key, {} without",
            later(&enough.0, key),
            later(&none.0, key)
        );
    }
    assert!(later(&enough.0, "dense_steps") < later(&none.0, "dense_steps"));
    assert_eq!(passes(&enough.0).len(), passes(&none.0).len());
    let missed = apart("E4", (&enough.0, &enough.1), (&none.0, &none.1));
    assert!(missed.is_empty(), "{missed:#?}");

    let file = one("enough, file", &format!("{ENOUGH}condensed_factor = \"file\"\n"));
    assert!(file.1 == enough.1, "E6: other bytes with the factor in a file");
    // two passes, then on from their file
    let first = case("enough, two", small, &format!("{ENOUGH}max_passes = 2\n"));
    run_to(&first, 5, &[]);
    let state = first.parent().unwrap().join("state");
    let more = case("enough, on", small, ENOUGH);
    run_to(&more, 0, &["--continue-from", state.to_str().unwrap()]);
    assert!(vtu(&more) == enough.1, "E6: other bytes after a break");
}

#[test]
fn e5_where_there_is_little_to_gain() {
    let one = |tag: &str, keys: &str| run(&pressed(tag, [2, 8, 4], [1.0, 1.0e5], keys)).0;
    let (none, enough) = (one("still", ""), one("still, enough", ENOUGH));
    for key in ["linear_solves", "dense_steps"] {
        let (a, b) = (later(&enough, key), later(&none, key));
        println!("E5 {key}: {a} with the key, {b} without, limit 1.1 times");
        assert!(a <= 1.1 * b);
    }
}

#[test]
fn e7_the_key_is_refused_without_condense() {
    let file = case("refused", [1, 2, 1], ENOUGH);
    let text = std::fs::read_to_string(&file).unwrap();
    std::fs::write(&file, text.replace("condense = \"on\"", "condense = \"off\"")).unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_rcfd"))
        .arg("solid")
        .arg(&file)
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&o.stderr).into_owned() + &String::from_utf8_lossy(&o.stdout);
    println!("E7 {said}");
    assert!(!o.status.success() && said.contains("contact_solver.dense_steps"));
}

#[test]
#[ignore = "an hour; rows E1 and E2 of ADR 1911"]
fn e1_e2_a_large_cycle_takes_less_time() {
    let cells = [14, 36, 22];
    let one = |tag: &str, keys: &str| {
        let file = case(tag, cells, keys);
        let (reply, _) = run(&file);
        println!("== {tag}: {} s in all", reply["cost"]["took"]["seconds"]);
        for p in passes(&reply) {
            println!("{p}");
        }
        (reply, vtu(&file))
    };
    let (first, enough, second) = (one("exact", ""), one("enough", ENOUGH), one("exact again", ""));
    let mut missed = apart("E2", (&enough.0, &enough.1), (&first.0, &first.1));
    let [a, b] = [&enough.0, &first.0].map(|r| passes(r).len());
    println!("E2 passes: {a} with the key, {b} without");
    if a != b {
        missed.push(format!("E2: {a} passes for {b}"));
    }
    let without = later(&first.0, "seconds").min(later(&second.0, "seconds"));
    let share = later(&enough.0, "seconds") / without;
    println!("E1 time of the passes after the first, with the key over without: {share:.3} (limit 0.85)");
    if share > 0.85 {
        missed.push(format!("E1: {share:.3}"));
    }
    assert!(missed.is_empty(), "missed: {missed:#?}");
}
